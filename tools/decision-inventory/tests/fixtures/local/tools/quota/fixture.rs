// In-process controller transcript. A simulated device supplies actual failed
// commits. Only the OS diagnostics are scripted. Never issue a native receipt.
#[cfg(all(test, unix))]
mod p {
    use std::{
        cell::RefCell,
        ffi::OsString,
        fs, io,
        path::{Path, PathBuf},
    };
    use weekend_db::{
        Database, Error, Limits, Transaction,
        storage::{
            Crash, Fault, IoKind, NativeIoCategory, NativeIoDiagnostic, NativeIoOperation,
            SimulatedDisk, StorageFailure,
        },
    };
    pub const ID: &str = "0123456789abcdef0123456789abcdef01234567";
    thread_local! {
        static DENY_GATE:std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
        static NTFS:std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
        static ARGS: RefCell<Vec<OsString>> = const {RefCell::new(Vec::new())};
        static OUTPUT: RefCell<Vec<String>> = const {RefCell::new(Vec::new())};
        static DISK: RefCell<Option<SimulatedDisk>> = const { RefCell::new(None) };
        static GATES: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    }
    macro_rules! out {
        ($($args:tt)*) => { crate::p::record(format!($($args)*)) };
    }
    pub(super) use out;
    pub fn record(message: String) {
        OUTPUT.with_borrow_mut(|v| v.push(message));
    }
    pub fn args() -> std::vec::IntoIter<OsString> {
        ARGS.with_borrow(Clone::clone).into_iter()
    }
    pub fn ntfs() -> bool {
        NTFS.get()
    }
    pub fn calibration() -> Option<String> {
        ntfs().then(|| "112".to_owned())
    }

    pub fn metadata(gate: &Path) -> io::Result<fs::Metadata> {
        assert_eq!(gate, Path::new(&args().nth(3).unwrap()));
        GATES.with_borrow_mut(|v| {
            v.push(gate.to_owned());
            if DENY_GATE.take() {
                return Err(io::Error::other("access refused"));
            }
            match v.len() {
                1 => Err(io::ErrorKind::NotFound.into()),
                2 => fs::symlink_metadata(gate),
                _ => panic!("unexpected poll"),
            }
        })
    }

    // Locate barriers on a separate copy, without assuming the number or
    // packing of writes that precede each sync.
    fn fail_at(image: &[u8], mode: &str) -> (usize, Fault) {
        let disk = SimulatedDisk::from_image(image).unwrap();
        let db = Database::open_on(disk.clone(), Limits::default()).unwrap();
        let mut tx = db.begin();
        let c = db.collection_id(1);
        tx.put(c, b"row", &db.integer(18).unwrap()).unwrap();
        let payload: Vec<_> = (0..65536).map(|i| ((i * 17 + 23) % 251) as u8).collect();
        tx.put(c, b"payload", &db.bytes(&payload).unwrap()).unwrap();
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(tx.commit(), Ok(4));
        let events = disk.trace().unwrap();
        let syncs: Vec<_> = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| (e.kind == IoKind::Sync).then_some(i))
            .collect();
        assert_eq!(syncs.len(), 3);
        let step = match mode {
            "fail" => {
                return (
                    events.iter().position(|e| e.kind == IoKind::Write).unwrap(),
                    Fault::Error,
                );
            }
            "fail-sync" => 0,
            "fail-slot-sync" => 1,
            "fail-witness-sync" => 2,
            _ => unreachable!(),
        };
        (syncs[step], Fault::SyncError(Crash::DropAll))
    }
    pub fn open(path: &Path, limits: Limits) -> weekend_db::Result<Database> {
        assert!(path.is_file());
        let mode = args().nth(1).unwrap();
        let mode = mode.to_str().unwrap();
        if !mode.starts_with("fail") {
            return Database::open_file(path, limits);
        }
        let image = fs::read(path).unwrap();
        let disk = SimulatedDisk::from_image(&image)?;
        let db = Database::open_on(disk.clone(), limits)?;
        let (step, fault) = fail_at(&image, mode);
        disk.arm(step, fault);
        DISK.set(Some(disk));
        Ok(db)
    }
    pub fn fault(tx: &mut Transaction<'_>, mode: &str) -> Result<u64, StorageFailure> {
        let disk = DISK.take().unwrap();
        let mut failure = tx.commit_with_diagnostics().unwrap_err();
        assert!(failure.native.is_none());
        let (kind, operation, category, code) = if ntfs() {
            (
                IoKind::Write,
                NativeIoOperation::Write,
                NativeIoCategory::DiskFull,
                112,
            )
        } else if mode == "fail" {
            (
                IoKind::Write,
                NativeIoOperation::Write,
                NativeIoCategory::Quota,
                122,
            )
        } else {
            (
                IoKind::Sync,
                NativeIoOperation::Sync,
                NativeIoCategory::Other,
                5,
            )
        };
        assert_eq!(disk.trace().unwrap().last().unwrap().kind, kind);
        failure.native = Some(NativeIoDiagnostic {
            operation,
            category,
            raw_os_error: Some(code),
        });
        Err(failure)
    }
    mod tests_local {
        use super::*;
        struct Scratch(PathBuf);
        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        fn rows(updated: bool) -> String {
            use std::fmt::Write;
            let (n, a, b, value) = if updated {
                (65536, 17, 23, 18)
            } else {
                (512, 13, 7, 17)
            };
            let mut hex = String::new();
            for i in 0..n {
                write!(&mut hex, "{:02x}", (i * a + b) % 251).unwrap();
            }
            format!(
                r#"[{{"key_hex":"7061796c6f6164","kind":"bytes","bytes_hex":"{hex}"}},{{"key_hex":"726f77","kind":"integer","integer":{value}}}]"#
            )
        }
        impl Scratch {
            fn new(label: &str) -> Self {
                let path =
                    std::env::temp_dir().join(format!("quota-{}-{label}", std::process::id()));
                fs::create_dir(&path).unwrap();
                let dir = Self(path);
                dir.run("seed", 3);
                dir
            }
            fn run(&self, mode: &str, revision: u64) {
                let path = self.0.join("test.wdb");
                let mut args = vec![
                    OsString::from("controller"),
                    mode.into(),
                    path.clone().into(),
                ];
                let sync = mode.ends_with("-sync");
                if sync {
                    args.push(self.0.clone().into());
                }
                if mode == "inspect" {
                    args.push(revision.to_string().into());
                }
                ARGS.set(args);
                crate::native::run();
                let pid = std::process::id();
                let mut messages = OUTPUT.take().into_iter();
                if sync {
                    assert_eq!(messages.next(), Some(format!("ready {mode} {pid}")));
                    assert_eq!(GATES.take(), [self.0.as_path(), self.0.as_path()]);
                } else {
                    assert!(GATES.take().is_empty());
                }
                let message = messages.next().unwrap();
                assert!(messages.next().is_none());
                let header =
                    format!(r#"{{"stage":"{mode}","source":"{ID}","features":0,"pid":{pid}"#);
                if mode == "media" {
                    let n = fs::metadata(path).unwrap().len();
                    assert_eq!(
                        message,
                        format!(
                            r#"{header},"revision":{revision},"witnessed":true,"retained_revision":2,"committed_bytes":{n},"physical_bytes":{n}}}"#
                        )
                    );
                    return;
                }
                let failed = mode.starts_with("fail");
                let (err, cat, raw, op) = match mode {
                    "fail" if ntfs() => (Error::Io as i32, "DiskFull", "112", "Write"),
                    "fail" => (Error::Io as i32, "Quota", "122", "Write"),
                    "fail-sync" => (Error::Io as i32, "Other", "5", "Sync"),
                    "fail-slot-sync" | "fail-witness-sync" => {
                        (Error::OutcomeUnknown as i32, "Other", "5", "Sync")
                    }
                    _ => (0, "None", "null", "None"),
                };
                let (terminal, blocked) = if failed {
                    (Error::Closed as i32, Error::RecoveryRequired as i32)
                } else {
                    (0, 0)
                };
                let current = rows(revision == 4);
                let retained = rows(false);
                let expected = format!(
                    r#"{header},"current_revision":{revision},"retained_id":1,"retained_revision":2,"commit_error":{err},"native_category":"{cat}","native_raw_code":{raw},"native_operation":"{op}","terminal_error":{terminal},"recovery_required":{failed},"blocked_write_error":{blocked},"current_rows":{current},"retained_rows":{retained}}}"#
                );
                assert_eq!(message.len(), expected.len());
                assert!(message == expected, "controller output diverged for {mode}");
            }
        }
        #[test]
        fn ntfs_refusal_after_a_failed_append_reports_the_calibrated_code() {
            let dir = Scratch::new("ntfs");
            NTFS.set(true);
            dir.run("fail", 3);
            NTFS.set(false);
            dir.run("media", 3);
        }

        #[test]
        fn terminal_gate_error_stops_before_a_retry_or_any_commit() {
            let dir = Scratch::new("denied");
            let path = dir.0.join("test.wdb");
            let before = fs::read(&path).unwrap();
            DENY_GATE.set(true);
            let stopped = std::panic::catch_unwind(|| dir.run("fail-sync", 3));
            let err = stopped
                .err()
                .and_then(|value| value.downcast::<String>().ok());
            assert_eq!(
                err.as_deref().map(String::as_str),
                Some("writeback gate: access refused")
            );
            assert_eq!(GATES.take(), [dir.0.as_path()]);
            assert_eq!(
                OUTPUT.take(),
                [format!("ready fail-sync {}", std::process::id())]
            );
            assert!(DISK.take().unwrap().trace().unwrap().is_empty());
            assert_eq!(fs::read(path).unwrap(), before);
        }

        #[test]
        fn access_error_does_not_announce_a_successful_writeback_gate() {
            let dir = Scratch::new("denied-gate");
            ARGS.set(vec![
                "controller".into(),
                "fail-sync".into(),
                dir.0.join("test.wdb").into(),
                dir.0.clone().into(),
            ]);
            DENY_GATE.set(true);
            let failure = std::panic::catch_unwind(|| {
                crate::native::await_writeback_fault("fail-sync", &dir.0)
            });
            let message = failure.err().and_then(|err| err.downcast::<String>().ok());
            assert_eq!(
                message.as_deref().map(String::as_str),
                Some("writeback gate: access refused")
            );
            assert_eq!(GATES.take(), [dir.0.as_path()]);
        }

        #[test]
        fn writeback_needs_a_directory_after_the_first_missing_gate() {
            let dir = Scratch::new("wrong-gate");
            let path = dir.0.join("test.wdb");
            let before = fs::read(&path).unwrap();
            ARGS.set(vec![
                "controller".into(),
                "fail-sync".into(),
                path.clone().into(),
                path.clone().into(),
            ]);
            let failure = std::panic::catch_unwind(|| {
                crate::native::await_writeback_fault("fail-sync", &path)
            });
            let message = failure.err().and_then(|err| err.downcast::<&str>().ok());
            assert_eq!(
                message.as_deref().copied(),
                Some("assertion failed: info.is_dir()")
            );
            assert_eq!(GATES.take(), [path.as_path(), path.as_path()]);
            assert_eq!(fs::read(path).unwrap(), before);
        }

        #[test]
        fn unsupported_later_row_cannot_be_serialized_as_an_integer() {
            let db = Database::new().unwrap();
            let rows = vec![(vec![0x12], db.integer(9).unwrap())];
            assert_eq!(
                crate::native::rows_json(&rows),
                r#"[{"key_hex":"12","kind":"integer","integer":9}]"#
            );
            let mut rows = vec![
                (vec![0], db.bytes(&[0, 0xff]).unwrap()),
                (vec![0x12], db.integer(-2).unwrap()),
            ];
            assert_eq!(
                crate::native::rows_json(&rows),
                r#"[{"key_hex":"00","kind":"bytes","bytes_hex":"00ff"},{"key_hex":"12","kind":"integer","integer":-2}]"#
            );
            rows.push((vec![0xff], db.boolean(true).unwrap()));
            let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::native::rows_json(&rows)
            }));
            let message = failed.err().and_then(|p| p.downcast::<String>().ok());
            assert_eq!(
                message.as_deref().map(String::as_str),
                Some("unexpected row kind Boolean")
            );
        }

        #[test]
        fn media_inspection_and_retry_report_every_current_and_retained_byte() {
            let dir = Scratch::new("retry");
            for (mode, revision) in [
                ("inspect", 3),
                ("media", 3),
                ("retry", 4),
                ("inspect", 4),
                ("media", 4),
            ] {
                dir.run(mode, revision);
            }
        }
        #[test]
        fn failed_write_and_each_sync_report_their_own_outcome() {
            let dir = Scratch::new("barriers");
            for mode in ["fail", "fail-sync", "fail-slot-sync", "fail-witness-sync"] {
                dir.run(mode, 3);
            }
        }
    }
}

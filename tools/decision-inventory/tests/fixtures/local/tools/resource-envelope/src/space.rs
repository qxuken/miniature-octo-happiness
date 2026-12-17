#[cfg(all(unix, test))]
mod tests_local {
    use super::*;
    use crate::tests_local::Scratch;

    #[test]
    fn only_compaction_selects_a_hidden_partial_file() {
        let scratch = Scratch::new("partials");
        let dir = &scratch.0;
        let hidden = dir.join(".wdb-compact-partial");
        fs::write(&hidden, b"partial").unwrap();
        fs::write(dir.join("source.wdb"), b"original").unwrap();
        fs::write(dir.join("wdb-compact-decoy"), b"other").unwrap();
        assert_eq!(partial(dir, "compact"), hidden);
        assert_eq!(partial(dir, "backup"), dir.join("failed-backup.wdb"));
        assert_eq!(partial(dir, "restore"), dir.join("failed-restore.wdb"));
    }

    #[test]
    fn backup_restore_and_compact_copy_only_the_named_source() {
        let scratch = Scratch::new("copies");
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        let backup = dir.join("backup.wdb");
        let restored = dir.join("restored.wdb");
        let db = Database::create_file(&source, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        for n in 1..=2 {
            let mut tx = db.begin();
            tx.put(c, b"key", &db.unsigned(n).unwrap()).unwrap();
            assert_eq!(tx.commit(), Ok(n * 2));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(n));
        }
        drop(db);
        let original = fs::read(&source).unwrap();
        let saved = operation(dir, &source, "backup", &backup).unwrap();
        assert_eq!(fs::read(&source).unwrap(), original);
        assert_eq!(saved.before_bytes, original.len() as u64);
        let copied = operation(dir, &dir.join("absent"), "restore", &restored).unwrap();
        assert_eq!(copied.before_bytes, saved.after_bytes);
        verify_file_bytes(&restored, &backup);
        let compacted = operation(dir, &source, "compact", &source).unwrap();
        assert_eq!(compacted, saved);
        verify_file_bytes(&source, &backup);
        for path in [&source, &restored] {
            let db = Database::open_file(path, limits(CORE)).unwrap();
            assert_eq!(db.snapshot().revision(), 5);
            for id in 1..=2 {
                let view = db.retained_snapshot(id).unwrap();
                assert_eq!(
                    view.get(db.collection_id(1), b"key")
                        .unwrap()
                        .unwrap()
                        .as_u64(),
                    Ok(id)
                );
            }
        }
    }
    fn pair(scratch: &Scratch) -> (PathBuf, Vec<u8>) {
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        let db = Database::create_file(&source, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        for n in 1..=4 {
            let mut tx = db.begin();
            tx.put(c, b"clock", &db.unsigned(n).unwrap()).unwrap();
            assert_eq!(tx.commit(), Ok(if n == 1 { 2 } else { n + 2 }));
            if n == 1 {
                assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
            }
        }
        drop(db);
        let backup = dir.join("backup.wdb");
        storage::backup_file(&source, &backup, limits(COPY)).unwrap();
        let compacted = fs::read(&backup).unwrap();
        assert_ne!(fs::read(&source).unwrap(), compacted);
        (source, compacted)
    }

    fn retry_and_retire(kind: &'static str, op: &str, partial: Option<&str>) {
        let scratch = Scratch::new(&format!("space-{kind}"));
        let dir = &scratch.0;
        let (source, compacted) = pair(&scratch);
        let original = fs::read(&source).unwrap();
        let partial = partial.map(|name| dir.join(name));
        if let Some(file) = &partial {
            fs::write(file, [0u8; 4096]).unwrap();
        }
        let args = [std::ffi::OsString::from(op)];
        super::std::env::KIND.set(Some(kind));
        run(dir, &source, "space-retry", &args);
        if let Some(file) = &partial {
            assert_eq!(fs::read(file).unwrap(), [0u8; 4096]);
        }
        if op == "compact" {
            assert_eq!(fs::read(&source).unwrap(), compacted);
        } else {
            let prefix = if partial.is_some() { "retry" } else { "failed" };
            assert_eq!(
                fs::read(dir.join(format!("{prefix}-{op}.wdb"))).unwrap(),
                compacted
            );
            assert_eq!(fs::read(&source).unwrap(), original);
        }
        run(dir, &source, "space-retire", &args);
        super::std::env::KIND.set(None);
        assert_eq!(fs::read(dir.join("backup.wdb")).unwrap(), compacted);
        assert_eq!(names(dir), [source, dir.join("backup.wdb")].into());
    }

    #[test]
    fn retries_without_partials_retire_only_a_new_copy() {
        retry_and_retire("inode-quota", "backup", None);
        retry_and_retire("inode-enospc", "restore", None);
        retry_and_retire("writeback-cleanup-file", "compact", None);
    }

    #[test]
    fn retries_keep_failed_copies_until_retirement() {
        retry_and_retire("writeback-slot", "backup", Some("failed-backup.wdb"));
        retry_and_retire("enospc", "restore", Some("failed-restore.wdb"));
        retry_and_retire("quota", "compact", Some(".wdb-compact-partial"));
    }

    #[test]
    fn retirement_distinguishes_in_place_compaction_from_a_new_copy() {
        for kind in [
            "writeback-exchange-directory",
            "writeback-replacement-file",
            "writeback-cleanup-directory",
            "writeback-file-metadata",
            "writeback-witness",
            "writeback",
        ] {
            let scratch = Scratch::new("space-retire");
            let dir = &scratch.0;
            let source = dir.join("source.wdb");
            fs::write(&source, b"original").unwrap();
            let backup = dir.join("backup.wdb");
            fs::write(&backup, b"backup").unwrap();
            fs::write(dir.join(".wdb-compact-interrupted"), b"partial").unwrap();
            super::std::env::KIND.set(Some(kind));
            run(dir, &source, "space-retire", &["compact".into()]);
            super::std::env::KIND.set(None);
            assert_eq!(names(dir), [source.clone(), backup.clone()].into());
            assert_eq!(fs::read(source).unwrap(), b"original");
            assert_eq!(fs::read(backup).unwrap(), b"backup");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn ready_directory_allows_exchange_and_cleanup_without_capacity_pressure() {
        for mode in ["space-exchange", "space-cleanup"] {
            let scratch = Scratch::new("space-ready");
            let (source, compacted) = pair(&scratch);
            super::std::env::KIND.set(Some("enospc"));
            run(
                &scratch.0,
                &source,
                mode,
                &["compact".into(), scratch.0.clone().into_os_string()],
            );
            super::std::env::KIND.set(None);
            assert_eq!(fs::read(&source).unwrap(), compacted);
            assert_eq!(
                names(&scratch.0),
                [source, scratch.0.join("backup.wdb")].into()
            );
        }
    }
    use super::storage::{NativeIoDiagnostic, StorageFailure};

    // These cases exercise interpretation of reports, not native fault injection.
    // The controller sees real directory entries before and after the event.
    fn failure(
        kind: &'static str,
        op: &str,
        error: Error,
        native: (NativeIoOperation, NativeIoCategory, i32),
        outcome: super::storage::Outcome,
    ) {
        let scratch = Scratch::new(&format!("failure-{kind}-{op}"));
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        fs::write(&source, b"old").unwrap();
        let backup = dir.join("backup.wdb");
        fs::write(&backup, b"new").unwrap();
        let report = StorageFailure {
            error,
            native: Some(NativeIoDiagnostic {
                operation: native.0,
                category: native.1,
                raw_os_error: Some(native.2),
            }),
            verification: None,
        };
        let partial = dir.join(if op == "compact" {
            ".wdb-compact-copy".into()
        } else {
            format!("failed-{op}.wdb")
        });
        super::storage::arm(report, outcome, source.clone(), partial.clone());
        super::std::env::KIND.set(Some(kind));
        run(dir, &source, "space-fail", &[op.into()]);
        super::std::env::KIND.set(None);
        assert!(super::storage::consumed());
        assert_eq!(fs::read(backup).unwrap(), b"new");
        use super::storage::Outcome::*;
        let expected = if matches!(outcome, Installed | Exchanged) {
            b"new"
        } else {
            b"old"
        };
        assert_eq!(fs::read(source).unwrap(), expected);
        match outcome {
            Unchanged | Installed => assert!(!partial.exists()),
            Exchanged => assert_eq!(fs::read(partial).unwrap(), b"old"),
            Partial(n) => assert_eq!(fs::metadata(partial).unwrap().len(), n),
        }
    }

    #[test]
    fn copies_distinguish_no_inode_from_a_partial_write() {
        use super::storage::Outcome::*;
        use NativeIoCategory::{DiskFull, Quota};
        use NativeIoOperation::{Create, Write};
        failure(
            "inode-quota",
            "backup",
            Error::Io,
            (Create, Quota, 122),
            Unchanged,
        );
        failure(
            "inode-enospc",
            "restore",
            Error::Io,
            (Create, DiskFull, 28),
            Unchanged,
        );
        failure(
            "quota",
            "compact",
            Error::Io,
            (Write, Quota, 122),
            Partial(1_048_576),
        );
        failure(
            "enospc",
            "backup",
            Error::Io,
            (Write, DiskFull, 28),
            Partial(1_052_672),
        );
    }

    #[test]
    fn copy_metadata_sync_reports_uncertainty_only_for_a_named_copy() {
        use super::storage::Outcome::Partial;
        let sync = (NativeIoOperation::Sync, NativeIoCategory::Other, 5);
        for (kind, op, error) in [
            ("writeback-slot", "backup", Error::OutcomeUnknown),
            ("writeback-witness", "restore", Error::OutcomeUnknown),
            ("writeback-slot", "compact", Error::Io),
            ("writeback-file-metadata", "compact", Error::Io),
            ("writeback", "restore", Error::Io),
        ] {
            failure(kind, op, error, sync, Partial(63_074_304));
        }
    }

    #[test]
    fn published_compaction_reports_the_surviving_name_at_each_barrier() {
        use super::storage::Outcome::*;
        let sync = (NativeIoOperation::Sync, NativeIoCategory::Other, 5);
        for (kind, outcome) in [
            ("writeback-replacement-file", Exchanged),
            ("writeback-exchange-directory", Exchanged),
            ("writeback-cleanup-directory", Installed),
            ("writeback-cleanup-file", Installed),
        ] {
            failure(kind, "compact", Error::OutcomeUnknown, sync, outcome);
        }
    }

    #[cfg(target_os = "macos")]
    fn exchange_report(scratch: &Scratch, cleanup: bool) {
        let source = scratch.0.join("source.wdb");
        fs::write(&source, b"old").unwrap();
        let error = StorageFailure {
            error: Error::OutcomeUnknown,
            native: Some(NativeIoDiagnostic {
                operation: NativeIoOperation::Exchange,
                category: NativeIoCategory::DiskFull,
                raw_os_error: Some(28),
            }),
            verification: None,
        };
        super::storage::arm(
            error,
            super::storage::Outcome::Unchanged,
            source.clone(),
            scratch.0.join("unused"),
        );
        compact_at_capacity(&source, scratch.0.clone(), std::process::id(), cleanup);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn exchange_can_report_disk_full_before_replacement() {
        let scratch = Scratch::new("exchange-report");
        exchange_report(&scratch, false);
        assert!(super::storage::consumed());
        assert_eq!(fs::read(scratch.0.join("source.wdb")).unwrap(), b"old");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn cleanup_must_not_accept_exchange_failure() {
        let scratch = Scratch::new("cleanup-report");
        let result = std::panic::catch_unwind(|| exchange_report(&scratch, true));
        assert!(result.is_err());
        let message = result.unwrap_err();
        assert!(
            message
                .downcast_ref::<String>()
                .unwrap()
                .starts_with("expected APFS to retire the old image at capacity")
        );
        assert!(super::storage::consumed());
        assert_eq!(fs::read(scratch.0.join("source.wdb")).unwrap(), b"old");
    }

    #[test]
    fn unknown_operation_cannot_create_an_output() {
        let scratch = Scratch::new("invalid-op");
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        let dest = dir.join("output.wdb");
        let result = std::panic::catch_unwind(|| operation(dir, &source, "copy", &dest));
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().downcast_ref::<&str>(),
            Some(&"unknown maintenance operation")
        );
        assert!(names(dir).is_empty());
    }
}

// Feed the maintenance selector without changing the process environment.
// Delegate every other standard-library operation, including file I/O.
#[cfg(all(unix, test))]
mod std {
    pub use ::std::*;
    pub mod env {
        use ::std::cell::Cell;
        pub use ::std::env::*;
        ::std::thread_local! {
            pub(in super::super) static KIND: Cell<Option<&'static str>> = const { Cell::new(None) };
        }
        pub fn var(key: &str) -> Result<String, VarError> {
            if key == "WEEKEND_PRIVATE_MAINTENANCE"
                && let Some(value) = KIND.get()
            {
                return Ok(value.to_owned());
            }
            ::std::env::var(key)
        }
    }
}

// One-shot diagnostic transcript, local to the calling fixture. All ordinary
// operations (including retries and the earlier copy fixtures) use the engine.
#[cfg(all(unix, test))]
mod storage {
    use ::std::{cell::Cell, fs, path::PathBuf};
    pub use weekend_db::storage::*;
    #[derive(Clone, Copy)]
    pub(super) enum Outcome {
        Unchanged,
        Partial(u64),
        Installed,
        Exchanged,
    }
    struct Report(StorageFailure, Outcome, PathBuf, PathBuf);
    ::std::thread_local! {
        static NEXT: Cell<Option<Report>> = const { Cell::new(None) };
    }
    pub(super) fn arm(error: StorageFailure, outcome: Outcome, source: PathBuf, partial: PathBuf) {
        assert!(
            NEXT.replace(Some(Report(error, outcome, source, partial)))
                .is_none()
        );
    }
    pub(super) fn consumed() -> bool {
        NEXT.take().is_none()
    }
    pub(super) fn with_storage_diagnostics<T>(
        run: impl FnOnce() -> weekend_db::Result<T>,
    ) -> Result<T, StorageFailure> {
        let Some(Report(error, outcome, source, partial)) = NEXT.take() else {
            return weekend_db::storage::with_storage_diagnostics(run);
        };
        match outcome {
            Outcome::Unchanged => (),
            // Sparse length only. No payload and no disk-filling loop.
            Outcome::Partial(n) => fs::File::create_new(partial).unwrap().set_len(n).unwrap(),
            Outcome::Exchanged | Outcome::Installed => {
                if matches!(outcome, Outcome::Exchanged) {
                    fs::rename(&source, partial).unwrap();
                }
                fs::write(source, b"new").unwrap();
            }
        }
        Err(error)
    }
}

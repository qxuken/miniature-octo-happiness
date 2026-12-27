// Only in a disposable test executable. Device responses are scripted.
// No mount, disk fill, environment edits or native error receipts.
#[cfg(all(test, unix))]
mod sim {
    use std::{
        cell::{Cell, RefCell},
        fs, io,
        path::{Path, PathBuf},
    };
    use weekend_db::{
        Database, Error, Limits, Transaction,
        storage::{
            self, Fault, NativeIoCategory, NativeIoDiagnostic, NativeIoOperation, SimulatedDisk,
            StorageFailure,
        },
    };

    thread_local! {
        static ACCEPTED: Cell<Option<usize>> = const { Cell::new(None) };
        static DIR: RefCell<PathBuf> = RefCell::default();
        static MODE: Cell<&'static str> = const { Cell::new("diskfull") };
        static DISK: RefCell<Option<SimulatedDisk>> = const { RefCell::new(None) };
        static EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    pub fn mode() -> Option<&'static str> {
        Some(MODE.get())
    }
    pub fn root() -> Option<PathBuf> {
        Some(DIR.with_borrow(Clone::clone))
    }
    pub fn source() -> Option<&'static str> {
        Some(weekend_db::version::SOURCE_ID)
    }
    pub fn private() -> Result<String, std::env::VarError> {
        Ok("1".into())
    }

    fn record(action: &str, path: &Path) {
        DIR.with_borrow(|dir| assert_eq!(path.parent(), Some(dir.as_path())));
        EVENTS.with_borrow_mut(|events| {
            events.push(format!(
                "{action} {}",
                path.file_name().unwrap().to_str().unwrap()
            ))
        });
    }

    pub struct Sink(usize);
    pub fn ballast(path: PathBuf) -> io::Result<Sink> {
        record("ballast", &path);
        fs::File::create_new(path)?;
        Ok(Sink(0))
    }
    impl io::Write for Sink {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            assert_eq!(buf, &[0xa5; 65536]);
            // The "never full" transcript counts accepted blocks in memory.
            if let Some(count) = ACCEPTED.get() {
                ACCEPTED.set(Some(count + 1));
                return Ok(buf.len());
            }
            self.0 += 1;
            if self.0 >= 3 {
                assert_eq!(self.0, 3);
                return Err(io::ErrorKind::StorageFull.into());
            }
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn response(category: NativeIoCategory) -> StorageFailure {
        StorageFailure {
            error: Error::Io,
            native: Some(NativeIoDiagnostic {
                operation: if category == NativeIoCategory::Permission {
                    NativeIoOperation::Create
                } else {
                    NativeIoOperation::Write
                },
                category,
                raw_os_error: None,
            }),
            verification: None,
        }
    }
    pub fn denied(path: &Path, _: Limits) -> Result<(), StorageFailure> {
        record("deny", path);
        Err(response(NativeIoCategory::Permission))
    }
    pub fn create(path: &Path, limits: Limits) -> weekend_db::Result<Database> {
        record("create", path);
        let disk = SimulatedDisk::new()?;
        DISK.set(Some(disk.clone()));
        Database::create_on(disk, [17; 16], limits)
    }
    pub fn fault(tx: &mut Transaction<'_>, path: &Path) -> Result<u64, StorageFailure> {
        let disk = DISK.take().unwrap();
        let before = disk.durable_image().unwrap();
        disk.arm(0, Fault::Error);
        let failure = tx.commit_with_diagnostics().unwrap_err();
        assert_eq!(failure.error, Error::Io);
        assert_eq!(disk.durable_image().unwrap(), before);
        // Exercise native reopen, retry and maintenance on that exact image.
        fs::write(path, before).unwrap();
        Err(response(NativeIoCategory::DiskFull))
    }

    pub fn diagnose(f: impl FnOnce() -> weekend_db::Result<()>) -> Result<(), StorageFailure> {
        assert_eq!(f(), Err(Error::Io));
        Err(response(NativeIoCategory::DiskFull))
    }
    pub fn backup(source: &Path, target: &Path, _: Limits) -> weekend_db::Result<()> {
        record("backup", source);
        record("absent", target);
        assert!(!target.exists());
        Err(Error::Io)
    }
    pub fn restore(source: &Path, target: &Path, _: Limits) -> weekend_db::Result<()> {
        record("restore", source);
        record("partial", target);
        fs::write(target, b"partial").unwrap();
        Err(Error::Io)
    }
    pub fn compact(path: &Path, _: Limits) -> weekend_db::Result<()> {
        record("compact", path);
        Err(Error::Io)
    }
    pub fn inspect(path: &Path, limits: Limits) -> weekend_db::Result<storage::ImageInfo> {
        record("inspect", path);
        storage::inspect_file(path, limits)
    }
    pub fn open(path: &Path, limits: Limits) -> weekend_db::Result<Database> {
        record("check", path);
        Database::open_file(path, limits)
    }

    mod tests_local {
        use super::*;
        struct Arena(PathBuf);
        impl Drop for Arena {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        fn run(mode: &'static str) -> Vec<String> {
            let name = if ACCEPTED.get().is_some() {
                "unsaturated"
            } else {
                mode
            };
            let path = std::env::temp_dir().join(format!("drill-{}-{name}", std::process::id()));
            fs::create_dir(&path).unwrap();
            let _scratch = Arena(path.clone());
            DIR.set(path);
            MODE.set(mode);
            crate::linux::run();
            EVENTS.take()
        }
        #[test]
        fn the_drill_refuses_an_unsaturated_sink_after_exactly_256_blocks() {
            ACCEPTED.set(Some(0));
            let failure = std::panic::catch_unwind(|| run("diskfull"));
            let count = ACCEPTED.take();
            let Err(payload) = failure else {
                panic!("the drill accepted unsaturated storage")
            };
            let message = match payload.downcast_ref::<&str>() {
                Some(message) => *message,
                None => std::panic::resume_unwind(payload),
            };
            assert_eq!(message, "private tmpfs must fill within 16 MiB bound");
            assert_eq!(count, Some(256));
            assert_eq!(EVENTS.take(), ["create database.wdb", "ballast ballast"]);
        }
        #[test]
        fn permission_denial_stops_before_ballast() {
            assert_eq!(run("permission"), ["deny database.wdb"]);
        }
        #[test]
        fn backup_and_restore_use_distinct_inputs_and_check_each_retry() {
            assert_eq!(
                run("diskfull"),
                [
                    "create database.wdb",
                    "ballast ballast",
                    "ballast ballast",
                    "backup database.wdb",
                    "absent full-backup.wdb",
                    "restore good-backup.wdb",
                    "partial full-restore.wdb",
                    "compact database.wdb",
                    "check database.wdb",
                    "check good-backup.wdb",
                    "inspect full-restore.wdb",
                    "check database.wdb",
                    "check retry-backup.wdb",
                    "check retry-restore.wdb"
                ]
            );
        }
    }
}

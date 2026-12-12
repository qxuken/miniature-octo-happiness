#![cfg(any(
    target_os = "macos",
    windows,
    all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
))]
#[path = "support/bytestore_contract.rs"]
mod bytestore_contract;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use weekend_db::{Database, Error, Limits, storage::FileStore};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "weekend-db-file-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("{e}"),
            }
        }
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn seed(path: &Path) {
    let db = Database::create_file(path, Limits::default()).unwrap();
    let c = db.create_collection().unwrap();
    let mut tx = db.begin();
    let one = db.integer(1).unwrap();
    tx.put(c, b"a", &one).unwrap();
    tx.put(c, b"b", &one).unwrap();
    tx.commit().unwrap();
    drop(tx);
    db.retain_snapshot(&db.snapshot()).unwrap();
    let mut tx = db.begin();
    let two = db.integer(2).unwrap();
    tx.put(c, b"a", &two).unwrap();
    tx.put(c, b"b", &two).unwrap();
    tx.commit().unwrap();
}
fn number(snapshot: &weekend_db::Snapshot<'_>, db: &Database, key: &[u8]) -> i64 {
    snapshot
        .get(db.collection_id(1), key)
        .unwrap()
        .unwrap()
        .as_i64()
        .unwrap()
}

#[test]
fn native_file_passes_public_bytestore_lifecycle_contract() {
    let dir = Directory::new();
    bytestore_contract::check_lifecycle(
        |name| FileStore::create(dir.file(name)),
        |name| FileStore::open(dir.file(name)),
    );
}

#[test]
fn file_reopen_retention_abort_and_live_reader_lifetimes() {
    let dir = Directory::new();
    let path = dir.file("space and λ.db");
    seed(&path);
    let db = Database::open_file(&path, Limits::default()).unwrap();
    let old = db.retained_snapshot(1).unwrap();
    assert_eq!(number(&old, &db, b"a"), 1);
    assert_eq!(number(&db.snapshot(), &db, b"a"), 2);
    let revision = db.snapshot().revision();
    let mut aborted = db.begin();
    aborted
        .put(db.collection_id(1), b"a", &db.integer(999).unwrap())
        .unwrap();
    aborted.abort().unwrap();
    drop(aborted);
    assert_eq!(db.snapshot().revision(), revision);
    db.release_retained(1).unwrap();
    assert_eq!(number(&old, &db, b"b"), 1);
    drop(old);
    drop(db);
    let db = Database::open_file(&path, Limits::default()).unwrap();
    assert!(db.retained_ids().unwrap().is_empty());
    assert_eq!(number(&db.snapshot(), &db, b"a"), 2);
}
#[test]
fn creation_is_exclusive_and_aliases_cannot_bypass_locking() {
    #[cfg(unix)]
    use std::os::unix::fs::{PermissionsExt, symlink};
    let dir = Directory::new();
    let path = dir.file("store.db");
    seed(&path);
    let original = fs::read(&path).unwrap();
    assert!(matches!(
        Database::create_file(&path, Limits::default()),
        Err(Error::AlreadyExists)
    ));
    assert_eq!(fs::read(&path).unwrap(), original);
    for suffix in ["/", "/.", "/.."] {
        let malformed = PathBuf::from(format!("{}{suffix}", path.display()));
        assert!(matches!(
            Database::open_file(&malformed, Limits::default()),
            Err(Error::Invalid)
        ));
    }
    #[cfg(unix)]
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let hard = dir.file("hard.db");
    fs::hard_link(&path, &hard).unwrap();
    let db = Database::open_file(&path, Limits::default()).unwrap();
    assert!(matches!(
        Database::open_file(&path, Limits::default()),
        Err(Error::Busy)
    ));
    assert!(matches!(
        Database::open_file(&hard, Limits::default()),
        Err(Error::Busy)
    ));
    drop(db);
    #[cfg(unix)]
    {
        let link = dir.file("symbolic.db");
        symlink(&path, &link).unwrap();
        assert!(matches!(
            Database::open_file(&link, Limits::default()),
            Err(Error::Invalid)
        ));
    }
    drop(Database::open_file(&hard, Limits::default()).unwrap());
    assert!(matches!(
        Database::open_file(dir.file("missing"), Limits::default()),
        Err(Error::NotFound)
    ));
}
#[test]
fn malformed_files_are_rejected_without_repair_or_truncation() {
    let dir = Directory::new();
    let path = dir.file("store.db");
    seed(&path);
    let mut bytes = fs::read(&path).unwrap();
    let at = bytes.len() - weekend_db::storage::REGION + 64;
    bytes[at] ^= 1;
    fs::write(&path, &bytes).unwrap();
    assert!(matches!(
        Database::open_file(&path, Limits::default()),
        Err(Error::Corrupt)
    ));
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[cfg(feature = "fault-injection")]
mod interruption {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        process::{Child, Command, Stdio},
        sync::mpsc,
        time::Duration,
    };
    struct Worker {
        child: Child,
        lines: mpsc::Receiver<String>,
    }
    impl Worker {
        fn spawn(path: &Path, op: &str, phase: &str, index: usize, after: bool) -> Self {
            let mut child = Command::new(env!("CARGO_BIN_EXE_file-worker"))
                .arg(path)
                .args([
                    op,
                    phase,
                    &index.to_string(),
                    if after { "after" } else { "before" },
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap();
            let stdout = child.stdout.take().unwrap();
            let (sender, lines) = mpsc::channel();
            std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    if sender.send(line.unwrap()).is_err() {
                        break;
                    }
                }
            });
            Self { child, lines }
        }
        fn line(&self) -> String {
            self.lines
                .recv_timeout(Duration::from_secs(30))
                .expect("worker exited or timed out before its boundary marker")
        }
        fn kill(&mut self) {
            self.child.kill().unwrap();
            assert!(!self.child.wait().unwrap().success());
        }
    }
    impl Drop for Worker {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
    fn check(path: &Path, op: &str, acknowledged: bool) {
        match Database::open_file(path, Limits::default()) {
            Err(e) if op == "create" && !acknowledged => {
                assert!(matches!(e, Error::Corrupt | Error::UnsupportedFormat))
            }
            Ok(db) if op == "create" => {
                assert_eq!(db.snapshot().revision(), 0);
                assert!(db.retained_ids().unwrap().is_empty());
            }
            result => {
                let db = result.unwrap();
                let a = number(&db.snapshot(), &db, b"a");
                let b = number(&db.snapshot(), &db, b"b");
                assert_eq!(a, b, "partial record batch after {op}");
                let ids = db.retained_ids().unwrap();
                match op {
                    "data" => {
                        assert!(a == 2 || a == 3);
                        if acknowledged {
                            assert_eq!(a, 3);
                        }
                        assert_eq!(ids, vec![1]);
                    }
                    "retain" => {
                        assert_eq!(a, 2);
                        assert!(ids == vec![1] || ids == vec![1, 2]);
                        if acknowledged {
                            assert_eq!(ids, vec![1, 2]);
                        }
                    }
                    "release" => {
                        assert_eq!(a, 2);
                        assert!(ids == vec![1] || ids.is_empty());
                        if acknowledged {
                            assert!(ids.is_empty());
                        }
                    }
                    "recover" | "compact" => {
                        assert_eq!(a, 2);
                        assert_eq!(ids, vec![1]);
                    }
                    _ => panic!(),
                }
                for id in ids {
                    assert_eq!(
                        number(&db.retained_snapshot(id).unwrap(), &db, b"a"),
                        if id == 1 { 1 } else { 2 }
                    );
                }
            }
        }
    }
    #[test]
    fn operating_system_locks_exclude_another_process_and_release_on_kill() {
        let dir = Directory::new();
        let path = dir.file("store.db");
        seed(&path);
        let mut holder = Worker::spawn(&path, "hold", "hold", 0, false);
        assert_eq!(holder.line(), "READY");
        assert!(matches!(
            Database::open_file(&path, Limits::default()),
            Err(Error::Busy)
        ));
        let mut other = Worker::spawn(&path, "try", "trace", 0, false);
        assert_eq!(other.line(), "BUSY");
        assert!(other.child.wait().unwrap().success());
        holder.kill();
        check(&path, "recover", true);
    }
    #[test]
    fn process_kill_at_file_io_boundaries_preserves_acknowledged_data_and_catalogs() {
        let dir = Directory::new();
        let base = dir.file("base.db");
        seed(&base);
        let mut cases = 0;
        for op in [
            "data",
            "retain",
            "release",
            "recover",
            "create",
            #[cfg(unix)]
            "compact",
        ] {
            let trace_path = dir.file(&format!("trace-{op}.db"));
            if op != "create" {
                fs::copy(&base, &trace_path).unwrap();
            }
            let mut trace = Worker::spawn(&trace_path, op, "trace", 0, false);
            let report = trace.line();
            assert!(report.starts_with("ACK "), "{report}");
            assert!(trace.child.wait().unwrap().success());
            let fields: Vec<_> = report.split_whitespace().collect();
            let events: Vec<_> = fields[3].split(',').collect();
            assert_eq!(fields[1].parse::<usize>().unwrap(), events.len());
            for (index, kind) in events.iter().enumerate() {
                // Process-kill recovery tests focus on verification entry and the
                // three stabilization I/O calls; simulator tests cover every read.
                if op == "recover" && !matches!(*kind, "sync" | "write") && index != 0 {
                    continue;
                }
                for after in [false, true] {
                    let path = dir.file(&format!("cut-{op}-{index}-{after}.db"));
                    if op != "create" {
                        fs::copy(&base, &path).unwrap();
                    }
                    let mut worker = Worker::spawn(&path, op, "cut", index, after);
                    let line = worker.line();
                    assert!(line.starts_with("CUT "), "{op} {index} {line}");
                    worker.kill();
                    check(&path, op, false);
                    cases += 1;
                }
            }
            let path = dir.file(&format!("ack-{op}.db"));
            if op != "create" {
                fs::copy(&base, &path).unwrap();
            }
            let mut worker = Worker::spawn(&path, op, "ack", 0, false);
            assert!(worker.line().starts_with("ACK "));
            worker.kill();
            check(&path, op, true);
            cases += 1;
        }
        eprintln!("real-file process-kill boundary/acknowledgment cases: {cases}");
    }
}

#[test]
#[cfg(unix)]
fn unlocked_adapter_cannot_reacquire_a_replaced_inode() {
    use weekend_db::storage::{ByteStore, FileStore};
    let dir = Directory::new();
    let path = dir.file("store.db");
    seed(&path);
    let mut stale = FileStore::open(&path).unwrap();
    stale.lock().unwrap();
    stale.unlock();
    Database::compact_file(&path, Limits::default()).unwrap();
    assert_eq!(stale.lock(), Err(Error::Busy));
    assert_eq!(stale.write(0, b"bad"), Err(Error::Io));
    let db = Database::open_file(&path, Limits::default()).unwrap();
    assert_eq!(number(&db.snapshot(), &db, b"a"), 2);
}
#[test]
#[cfg(unix)]
fn native_byte_names_and_a_renamed_parent_preserve_the_held_file() {
    #[cfg(target_os = "linux")]
    use std::os::unix::ffi::OsStringExt;
    let dir = Directory::new();
    let parent = dir.file("parent");
    fs::create_dir(&parent).unwrap();
    #[cfg(target_os = "linux")]
    let name = std::ffi::OsString::from_vec(b"native-\xff.db".to_vec());
    #[cfg(target_os = "macos")]
    let name = std::ffi::OsString::from("native-λ.db");
    let path = parent.join(&name);
    let db = Database::create_file(&path, Limits::default()).unwrap();
    let c = db.create_collection().unwrap();
    let moved = dir.file("moved");
    fs::rename(&parent, &moved).unwrap();
    let mut tx = db.begin();
    tx.put(c, b"a", &db.integer(7).unwrap()).unwrap();
    tx.commit().unwrap();
    drop(tx);
    drop(db);
    let db = Database::open_file(moved.join(&name), Limits::default()).unwrap();
    assert_eq!(number(&db.snapshot(), &db, b"a"), 7);
}

#[test]
#[cfg(unix)]
fn nonregular_leaves_and_parents_are_rejected_without_blocking() {
    use std::{
        ffi::{CString, c_char, c_int},
        os::unix::ffi::OsStrExt,
    };
    #[cfg(target_os = "macos")]
    type Mode = u16;
    #[cfg(target_os = "linux")]
    type Mode = u32;
    unsafe extern "C" {
        fn mkfifo(path: *const c_char, mode: Mode) -> c_int;
    }
    let dir = Directory::new();
    let fifo = dir.file("fifo");
    let native = CString::new(fifo.as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { mkfifo(native.as_ptr(), 0o600) }, 0);
    let plain = dir.file("plain");
    fs::write(&plain, b"").unwrap();
    // macOS can reject the FIFO's O_EXLOCK before the regular-file check;
    // either result rejects it immediately, without interpreting database bytes.
    assert!(matches!(
        Database::open_file(&fifo, Limits::default()),
        Err(Error::Invalid | Error::Io)
    ));
    for path in [&dir.0, &fifo.join("child"), &plain.join("child")] {
        assert!(
            matches!(
                Database::open_file(path, Limits::default()),
                Err(Error::Invalid)
            ),
            "{path:?}"
        );
    }
}

#[cfg(windows)]
#[test]
fn ntfs_compact_copy_retains_roots_and_source_remains_open() {
    use weekend_db::storage::FileStore;
    let dir = Directory::new();
    let source = dir.file("source.db");
    let target = dir.file("copy λ.db");
    seed(&source);
    let mut db = Database::open_file(&source, Limits::default()).unwrap();
    let revision = db.snapshot().revision();
    let stats = db.compact_to(FileStore::create(&target).unwrap()).unwrap();
    assert!(stats.after_bytes <= stats.before_bytes);
    assert_eq!(number(&db.snapshot(), &db, b"a"), 2);
    assert!(matches!(
        Database::open_file(&source, Limits::default()),
        Err(Error::Busy)
    ));
    let copy = Database::open_file(&target, Limits::default()).unwrap();
    assert_eq!(copy.snapshot().revision(), revision);
    assert_eq!(number(&copy.snapshot(), &copy, b"a"), 2);
    assert_eq!(number(&copy.retained_snapshot(1).unwrap(), &copy, b"a"), 1);
}

#[cfg(windows)]
#[test]
fn windows_rejects_streams_and_devices_and_unlock_closes_handle() {
    use std::ffi::OsString;
    use weekend_db::storage::{ByteStore, FileStore};
    let dir = Directory::new();
    let path = dir.file("store.db");
    seed(&path);
    assert!(matches!(
        Database::create_file(dir.file("store.db:stream"), Limits::default()),
        Err(Error::Invalid)
    ));
    assert!(matches!(
        Database::open_file(r"\\.\NUL", Limits::default()),
        Err(Error::UnsupportedPlatform)
    ));
    let mut invalid = OsString::from(dir.0.canonicalize().unwrap());
    invalid.push(r"\directory/store.db");
    assert!(matches!(
        Database::open_file(invalid, Limits::default()),
        Err(Error::Invalid)
    ));
    let mut file = FileStore::open(&path).unwrap();
    file.lock().unwrap();
    assert_eq!(file.lock(), Err(Error::Busy));
    file.unlock();
    assert_eq!(file.lock(), Err(Error::Closed));
    assert_eq!(file.length(), Err(Error::Io));
    drop(Database::open_file(&path, Limits::default()).unwrap());
}

#[cfg(windows)]
#[test]
fn windows_open_failures_report_the_native_stage_and_preserve_roots() {
    use weekend_db::storage::{FileStore, NativeIoOperation, StorageFailure};

    fn check(failure: StorageFailure, error: Error, operation: NativeIoOperation, codes: &[i32]) {
        assert_eq!(failure.error, error);
        let native = failure.native.unwrap();
        assert_eq!(native.operation, operation);
        assert!(codes.contains(&native.raw_os_error.unwrap()), "{native:?}");
    }

    let dir = Directory::new();
    let path = dir.file("store.db");
    seed(&path);
    let before = fs::read(&path).unwrap();
    check(
        FileStore::open_with_diagnostics(dir.file("missing-parent").join("store.db"))
            .err()
            .unwrap(),
        Error::NotFound,
        NativeIoOperation::OpenDirectory,
        &[2, 3],
    );
    check(
        FileStore::open_with_diagnostics(dir.file("missing.db"))
            .err()
            .unwrap(),
        Error::NotFound,
        NativeIoOperation::Open,
        &[2, 3],
    );
    check(
        FileStore::create_with_diagnostics(&path).err().unwrap(),
        Error::AlreadyExists,
        NativeIoOperation::Create,
        &[80, 183],
    );
    let held = FileStore::open_read_only(&path).unwrap();
    check(
        FileStore::open_with_diagnostics(&path).err().unwrap(),
        Error::Busy,
        NativeIoOperation::Open,
        &[32, 33],
    );
    drop(held);
    assert_eq!(fs::read(&path).unwrap(), before);
    let db = Database::open_file(&path, Limits::default()).unwrap();
    assert_eq!(number(&db.snapshot(), &db, b"a"), 2);
    assert_eq!(number(&db.retained_snapshot(1).unwrap(), &db, b"a"), 1);
}

#[cfg(windows)]
#[test]
fn windows_claim_guards_io_and_unlock_releases_the_read_only_handle() {
    use weekend_db::storage::{ByteStore, FileStore, NativeIoOperation, with_storage_diagnostics};

    fn check_guard(store: &mut FileStore) {
        let mut out = [0x5a; 4];
        for result in [
            with_storage_diagnostics(|| store.length().map(|_| ())),
            with_storage_diagnostics(|| store.read(0, &mut out).map(|_| ())),
            with_storage_diagnostics(|| store.write(0, b"x").map(|_| ())),
            with_storage_diagnostics(|| store.sync()),
        ] {
            let blocked = result.unwrap_err();
            assert_eq!(blocked.error, Error::Io);
            assert_eq!(blocked.native, None);
        }
        assert_eq!(out, [0x5a; 4]);
    }

    let dir = Directory::new();
    let path = dir.file("lease.db");
    seed(&path);
    let before = fs::read(&path).unwrap();
    let mut store = FileStore::open_read_only(&path).unwrap();
    check_guard(&mut store);
    assert_eq!(
        FileStore::open_with_diagnostics(&path).err().unwrap().error,
        Error::Busy
    );
    store.lock().unwrap();
    assert_eq!(store.lock(), Err(Error::Busy));
    assert_eq!(store.length(), Ok(before.len() as u64));
    let mut out = [0; 4];
    assert_eq!(store.read(0, &mut out), Ok(4));
    assert_eq!(out, before[..4]);
    let refused = with_storage_diagnostics(|| store.write(0, b"x")).unwrap_err();
    assert_eq!(refused.error, Error::Io);
    let native = refused.native.unwrap();
    assert_eq!(native.operation, NativeIoOperation::Write);
    assert!(native.raw_os_error.is_some());
    store.unlock();
    check_guard(&mut store);
    store.unlock();
    assert_eq!(store.lock(), Err(Error::Closed));
    drop(FileStore::open(&path).unwrap());
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn verify_binding_requires_a_claim_and_rechecks_the_current_name() {
    use weekend_db::storage::ByteStore;

    let dir = Directory::new();
    let path = dir.file("current");
    let moved = dir.file("original");
    fs::write(&path, b"original").unwrap();
    let mut store = FileStore::open(&path).unwrap();
    assert_eq!(store.verify_binding(), Err(Error::Io));
    store.lock().unwrap();
    assert_eq!(store.verify_binding(), Ok(()));

    fs::rename(&path, &moved).unwrap();
    assert_eq!(store.verify_binding(), Err(Error::Busy));
    fs::write(&path, b"replacement").unwrap();
    assert_eq!(store.verify_binding(), Err(Error::Busy));
    fs::remove_file(&path).unwrap();
    fs::hard_link(&moved, &path).unwrap();
    assert_eq!(store.verify_binding(), Ok(()));

    store.unlock();
    fs::remove_file(&path).unwrap();
    assert_eq!(store.verify_binding(), Err(Error::Io));
    assert_eq!(fs::read(&moved).unwrap(), b"original");
}

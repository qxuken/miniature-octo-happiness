#[cfg(all(test, unix))]
use tests_local::Child;
#[cfg(test)]
mod tests_local {
    use super::*;
    #[cfg(unix)]
    pub(super) fn leaf(value: &Value) -> &[u8] {
        let leaf = value.as_bytes();
        assert!(leaf.is_ok());
        leaf.unwrap()
    }

    // Execute the requested copy locally, then return a fixed worker RSS.
    // No test binary is launched and no process-wide settings are changed.
    #[cfg(unix)]
    pub(super) trait Child {
        fn worker(&self) -> std::io::Result<std::process::Output>;
    }
    #[cfg(unix)]
    impl Child for std::process::Command {
        fn worker(&self) -> std::io::Result<std::process::Output> {
            use std::os::unix::process::ExitStatusExt;
            let args = self.get_args().collect::<Vec<_>>();
            assert_eq!(args.len(), 4);
            assert_eq!(args[2], "maintenance-child");
            maintenance(
                args[3].to_str().unwrap(),
                Path::new(args[1]),
                Path::new(args[0]),
            );
            Ok(std::process::Output {
                status: std::process::ExitStatus::from_raw(0),
                stdout: b"12345678\n".to_vec(),
                stderr: Vec::new(),
            })
        }
    }

    #[test]
    #[cfg(unix)]
    fn isolated_maintenance_includes_worker_rss_and_validates_the_partial_block() {
        let scratch = Scratch::new("isolated-cycle");
        let source = scratch.0.join("source");
        let backup = scratch.0.join("backup");
        let db = Database::create_file(&source, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"leaf", &db.bytes(&[42; 66_000]).unwrap())
            .unwrap();
        assert_eq!(tx.commit(), Ok(2));
        drop(tx);
        drop(db);
        assert_eq!(
            maintenance_detail("cycle_backup", &source, &backup, true),
            r#"{"copy_budget":268435456, "maintenance_peak_rss_bytes":12345678}"#
        );
        let bytes = fs::read(&backup).unwrap();
        assert!(bytes.len() > 65536 && bytes.len() < 131072);
        Database::compact_file(&source, limits(CORE)).unwrap();
        assert!(fs::read(&source).unwrap() == bytes);
        let checked = v::collect(|| verify_file_bytes(&source, &backup));
        checked.expect("left_block[..size]==right_block[..size]", 2);
    }

    #[test]
    fn byte_oracle_is_incremental_and_order_sensitive() {
        let mut h = OFFSET;
        hash(&mut h, &[]);
        assert_eq!(h, 0xcbf2_9ce4_8422_2325);
        hash(&mut h, &[123]);
        assert_eq!(h, 0xaf63_f64c_8602_18ba);
        h = OFFSET;
        hash(&mut h, &[1, 2]);
        hash(&mut h, &[3, 4]);
        assert_eq!(h, 0xbe7a_5e77_5165_785d);
    }

    fn writer_row() -> Database {
        let db = Database::new().unwrap();
        db.create_collection().unwrap();
        db.create_collection().unwrap();
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, &[2], &row(&db, 2, 7)).unwrap();
        assert_eq!(tx.commit(), Ok(4));
        db
    }

    #[test]
    fn row_oracle_accepts_pinned_or_observed_sequences() {
        let db = writer_row();
        for hint in [Some(7), None] {
            let (seq, value) = check_cell(&db.snapshot(), &db, 2, hint);
            assert_eq!(seq, 7);
            let bytes = value.as_bytes().unwrap();
            assert_eq!(bytes.len(), 65_536);
            assert_eq!(&bytes[..8], &1027u64.to_le_bytes());
            assert_eq!(bytes[65_535], ((1027 * 13 + 65_535) % 251) as u8);
        }
    }

    #[test]
    fn mismatched_pinned_sequence_is_rejected_by_the_row_oracle() {
        let db = writer_row();
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            check_cell(&db.snapshot(), &db, 2, Some(8));
        }));
        assert!(failure.is_err());
        let panic = failure.unwrap_err();
        let message = panic.downcast_ref::<String>().unwrap();
        assert!(message.contains("left: 7") && message.contains("right: 8"));
    }

    pub(crate) struct Scratch(pub std::path::PathBuf);
    impl Scratch {
        pub(crate) fn new(label: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("resource-{label}-{}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn local_cycle_copies_report_the_actual_budget_and_preserve_bookmarks() {
        let scratch = Scratch::new("local-cycle");
        let source = scratch.0.join("source.wdb");
        let backup = scratch.0.join("backup.wdb");
        let restored = scratch.0.join("restored.wdb");
        let db = Database::create_file(&source, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        for value in 1..=3 {
            let mut tx = db.begin();
            tx.put(c, b"key", &db.unsigned(value).unwrap()).unwrap();
            assert_eq!(tx.commit(), Ok(value * 2));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(value));
        }
        drop(db);
        for (phase, from, to) in [
            ("cycle_backup", &source, &backup),
            ("cycle_restore", &backup, &restored),
            ("cycle_compact", &source, &source),
        ] {
            assert_eq!(
                maintenance_detail(phase, from, to, false),
                r#"{"copy_budget":268435456}"#
            );
            let reopened = Database::open_file(to, limits(CORE)).unwrap();
            assert_eq!(reopened.snapshot().revision(), 7);
            assert_eq!(reopened.retained_ids().unwrap(), [1, 2, 3]);
            for id in 1..=3 {
                let view = reopened.retained_snapshot(id).unwrap();
                assert_eq!(view.revision(), id * 2);
                assert_eq!(
                    view.get(reopened.collection_id(1), b"key")
                        .unwrap()
                        .unwrap()
                        .as_u64(),
                    Ok(id)
                );
            }
        }
        verify_file_bytes(&source, &backup);
        verify_file_bytes(&source, &restored);
    }

    #[cfg(unix)]
    #[test]
    fn expected_limit_rejection_does_not_accept_a_successful_small_backup() {
        let scratch = Scratch::new("short-cycle");
        let source = scratch.0.join("source.wdb");
        let output = scratch.0.join("backup.wdb");
        drop(Database::create_file(&source, limits(CORE)).unwrap());
        let result = std::panic::catch_unwind(|| {
            maintenance_detail("cycle_backup_rejected", &source, &output, false)
        });
        assert!(result.is_err());
        let failure = result.unwrap_err();
        let detail = failure.downcast_ref::<String>().unwrap();
        assert!(detail.contains("left: Ok(") && detail.contains("right: Err(Limit)"));
        let copy = Database::open_file(&output, limits(CORE)).unwrap();
        assert_eq!(copy.snapshot().revision(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn unknown_cycle_phase_cannot_create_a_destination() {
        let scratch = Scratch::new("unknown-cycle");
        let source = scratch.0.join("source.wdb");
        let output = scratch.0.join("unused.wdb");
        let result = std::panic::catch_unwind(|| maintenance("cycle", &source, &output));
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().downcast_ref::<&str>(),
            Some(&"invalid maintenance phase")
        );
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);
    }

    // Use the production shape and the independent digests frozen in
    // resource-oracles.json. Only the publication order is serialized.
    #[test]
    fn compound_oracle_covers_each_retained_root_and_changed_writer() {
        let db = Database::with_limits(limits(CORE)).unwrap();
        prepare(&db);
        let mut expected = [
            2_395_918_955_545_059_960,
            10_593_364_300_825_519_773,
            6_765_992_199_539_664_772,
            13_346_994_205_906_133_797,
        ];
        let checks = v::collect(|| assert_eq!(verify(&db, 180, 0, false, true), expected));
        checks.expect("db.retained_ids()", 1);
        checks.expect("view.count(db.collection_id(1))", 65);
        checks.expect("value.as_bytes().unwrap(),expected", 65 * 48);
        checks.expect("value.len(),Ok(1)", 65 * 63);
        writers(&db);
        assert_eq!(probe(&db).commit(), Ok(213));
        expected[2] = 2_096_980_158_401_681_248;
        let checks = v::collect(|| assert_eq!(verify(&db, 213, 4, true, false), expected));
        checks.absent("db.retained_ids()");
        checks.expect("view.count(db.collection_id(3))", 65);
    }
    pub(crate) fn prepare(db: &Database) {
        let bulk = db.create_collection().unwrap();
        let tree = db.create_collection().unwrap();
        let cells = db.create_collection().unwrap();
        for key in 0..48u64 {
            let mut tx = db.begin();
            let value = db.bytes(&payload(100 + key, 896 * 1024)).unwrap();
            tx.put(bulk, &key.to_be_bytes(), &value).unwrap();
            assert_eq!(tx.commit(), Ok(key + 4));
        }
        let mut tx = db.begin();
        for writer in 0..8 {
            tx.put(cells, &[writer as u8], &row(db, writer, 0)).unwrap();
        }
        assert_eq!(tx.commit(), Ok(52));
        drop(tx);
        for epoch in 1..=64 {
            let mut tx = db.begin();
            tx.put(tree, b"nested", &nested(db, epoch)).unwrap();
            assert_eq!(tx.commit(), Ok(51 + 2 * epoch));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(epoch));
        }
    }
    pub(crate) fn writers(db: &Database) {
        let cells = db.collection_id(3);
        for seq in 1..=4 {
            for writer in 0..8 {
                let mut tx = db.begin();
                tx.put(cells, &[writer as u8], &row(db, writer, seq))
                    .unwrap();
                tx.commit().unwrap();
            }
        }
    }
}

// The disposable main imports this module at the argv boundary. Dispatch ends
// at typed receivers so no malformed command can launch a worker.
#[cfg(all(test, unix))]
mod cli {
    use std::{cell::RefCell, ffi::OsString, path::Path};
    thread_local! {
        static ARGS:RefCell<Vec<OsString>>=const{RefCell::new(Vec::new())};
        static CALLS:RefCell<Vec<String>>=const{RefCell::new(Vec::new())};
    }
    pub(super) fn args() -> Vec<OsString> {
        ARGS.with_borrow(Clone::clone)
    }
    fn save(text: String) {
        CALLS.with_borrow_mut(|v| v.push(text))
    }
    fn path(p: &Path) -> &str {
        p.file_name().unwrap().to_str().unwrap()
    }
    pub(super) fn native(dir: &Path) {
        save(format!("native {}", path(dir)))
    }
    pub(super) fn faults(dir: &Path, src: &Path) {
        save(format!("faults {} {}", path(dir), path(src)))
    }
    pub(super) fn cycles(dir: &Path, src: &Path, isolated: bool) {
        save(format!("cycles {} {} {isolated}", path(dir), path(src)))
    }
    pub(super) fn maintenance_child(mode: &str, src: &Path, dir: &Path) {
        save(format!("child {} {} {mode}", path(dir), path(src)))
    }
    pub(super) mod breadth {
        use super::*;
        pub(crate) fn run(dir: &Path) {
            save(format!("breadth {}", path(dir)))
        }
        pub(crate) mod sustained {
            use super::*;
            pub(crate) fn run(
                dir: &Path,
                read: Option<u64>,
                write: Option<u64>,
                cycles: Option<u64>,
            ) {
                save(format!("load {} {read:?} {write:?} {cycles:?}", path(dir)))
            }
        }
    }
    pub(super) mod space {
        use super::*;
        pub(crate) fn run(dir: &Path, src: &Path, mode: &str, rest: &[OsString]) {
            save(format!("{mode} {} {} {rest:?}", path(dir), path(src)))
        }
    }
    pub(super) mod resilience {
        use super::*;
        pub(crate) fn maintenance(dir: &Path, src: &Path, publish: bool) {
            save(format!("maintenance {} {} {publish}", path(dir), path(src)))
        }
        pub(crate) fn native_failures(dir: &Path, src: &Path, tool: &Path) {
            save(format!(
                "failures {} {} {}",
                path(dir),
                path(src),
                path(tool)
            ))
        }
        pub(crate) fn namespace_child(src: &Path, control: bool) {
            save(format!("namespace {} {control}", path(src)))
        }
        pub(crate) fn recovery(dir: &Path, src: &Path, index: usize) {
            save(format!("recover {} {} {index}", path(dir), path(src)))
        }
        pub(crate) fn child(src: &Path, step: usize, count: usize, after: bool) {
            save(format!("cut {} {step} {count} {after}", path(src)))
        }
        pub(crate) fn check(src: &Path, label: &str, rev: u64, changed: bool) {
            save(format!("check {} {label} {rev} {changed}", path(src)))
        }
    }
    mod tests_local {
        use super::*;
        fn command(tail: &str) {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let run = crate::tests_local::Scratch::new(&format!(
                "compound-cli-{}",
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            let mut args = vec![
                OsString::from("compound"),
                run.0.join("out").into_os_string(),
            ];
            args.extend(tail.split_whitespace().map(OsString::from));
            ARGS.replace(args);
            crate::main();
        }
        #[test]
        fn dispatch_preserves_breadth_periods_and_explicit_cycles() {
            for (tail, expected) in [
                ("-- breadth-arrivals", "load out Some(500) None None"),
                ("-- breadth-sustained", "load out None None None"),
                ("-- breadth", "breadth out"),
                ("-- breadth-arrivals 750", "load out Some(750) None None"),
                (
                    "-- breadth-arrivals 250 1600",
                    "load out Some(250) Some(1600) None",
                ),
                (
                    "-- breadth-arrivals 250 1600 8",
                    "load out Some(250) Some(1600) Some(8)",
                ),
            ] {
                command(tail);
                assert_eq!(CALLS.take(), [expected]);
            }
        }
        #[test]
        fn dispatch_rejects_unknown_breadth_modes_at_every_arity() {
            for tail in [
                "-- unknown",
                "-- unknown 250",
                "-- unknown 250 1600",
                "-- unknown 250 1600 8",
            ] {
                let fail = std::panic::catch_unwind(|| command(tail));
                assert!(fail.is_err());
                assert_eq!(
                    fail.unwrap_err().downcast_ref::<&str>(),
                    Some(&"invalid breadth workload arguments")
                );
                assert!(CALLS.take().is_empty());
            }
        }
        #[test]
        fn dispatch_preserves_image_and_all_cut_parameters() {
            for (tail, expected) in [
                ("db cycles-isolated", "cycles out db true"),
                ("db cycles", "cycles out db false"),
                ("db maintenance-copy", "maintenance out db false"),
                ("db maintenance-publish", "maintenance out db true"),
                (
                    "db maintenance-child cycle_backup",
                    "child out db cycle_backup",
                ),
                ("db namespace-failures tool", "failures out db tool"),
                ("db namespace-failure-child 0", "namespace db true"),
                ("db namespace-failure-child 1", "namespace db false"),
                ("db resilience-child 11 2 true", "cut db 11 2 true"),
                ("db resilience-recovery 4", "recover out db 4"),
                (
                    "db resilience-check backup 54 false",
                    "check db backup 54 false",
                ),
                ("db space-check old", r#"space-check out db ["old"]"#),
                ("db", "faults out db"),
                ("", "native out"),
            ] {
                command(tail);
                assert_eq!(CALLS.take(), [expected]);
            }
        }
        #[test]
        fn unknown_image_mode_rejects_before_opening_the_supplied_path() {
            let failure = std::panic::catch_unwind(|| command("not-an-image unknown")).unwrap_err();
            let diagnostic = failure.downcast_ref::<String>().unwrap();
            assert!(diagnostic.contains("unknown") && diagnostic.contains("inspect"));
            assert!(CALLS.take().is_empty());
        }
    }
}

// The tiny fault fixture uses the real disk, draft workers, allocation
// refusal and both reopen operations. Three collections, one writer row,
// then one retained snapshot give the initial revision 5.
#[cfg(all(test, unix))]
use tiny_faults::{Bounded, START, TINY, audit, note, send_on_panic};
#[cfg(all(test, unix))]
mod tiny_faults {
    use super::*;
    use std::cell::RefCell;
    pub(super) const TINY: usize = 8 * MIB;
    pub(super) const START: u64 = 5;
    // All normal sends and receives retain the production behavior. When
    // a caller assertion unwinds before the release loop, send its pending
    // permits during cleanup. Otherwise both sleeping workers would also
    // panic on Disconnected and obscure the original assertion. The scoped
    // parent still joins them, and workers still check RecoveryRequired.
    pub(super) struct Permit(Option<mpsc::Sender<()>>);
    pub(super) fn send_on_panic() -> (Permit, mpsc::Receiver<()>) {
        let (tx, rx) = mpsc::channel();
        (Permit(Some(tx)), rx)
    }
    impl Permit {
        pub(super) fn send(mut self, item: ()) -> Result<(), mpsc::SendError<()>> {
            self.0.take().unwrap().send(item)
        }
    }
    impl Drop for Permit {
        fn drop(&mut self) {
            if thread::panicking()
                && let Some(sender) = self.0.take()
            {
                let _ = sender.send(());
            }
        }
    }
    #[test]
    fn only_unwind_releases_pending_workers_and_scope_joins_them() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let (sender, rx) = send_on_panic();
        drop(sender);
        assert_eq!(rx.pull(), Err(mpsc::RecvTimeoutError::Disconnected));

        let completed = AtomicUsize::new(0);
        let result = std::panic::catch_unwind(|| {
            thread::scope(|scope| {
                let mut release = Vec::new();
                for _ in 0..2 {
                    let (tx, rx) = send_on_panic();
                    release.push(tx);
                    let finished = &completed;
                    scope.spawn(move || {
                        rx.pull().unwrap();
                        finished.fetch_add(1, Ordering::Relaxed);
                    });
                }
                std::panic::resume_unwind(Box::new("caller interrupted"));
            })
        });
        assert_eq!(
            result.unwrap_err().downcast_ref::<&str>(),
            Some(&"caller interrupted")
        );
        assert_eq!(completed.load(Ordering::Relaxed), 2);
    }

    pub(super) trait Bounded {
        fn pull(&self) -> Result<(), mpsc::RecvTimeoutError>;
    }
    impl Bounded for mpsc::Receiver<()> {
        fn pull(&self) -> Result<(), mpsc::RecvTimeoutError> {
            self.recv_timeout(std::time::Duration::from_secs(4))
        }
    }
    thread_local! {
        static STEPS: RefCell<Vec<(&'static str,u64)>>=const{ RefCell::new(Vec::new()) };
    }
    fn check(db: &Database, rev: u64, changed: bool) {
        assert_eq!(db.snapshot().revision(), rev);
        assert_eq!(db.retained_ids().unwrap(), [1]);
        assert!(!db.requires_recovery());
        let old = db.retained_snapshot(1).unwrap();
        assert_eq!(old.revision(), 4);
        for (view, seq) in [(old, 4u64), (db.snapshot(), if changed { 5 } else { 4 })] {
            let c = db.collection_id(3);
            assert_eq!(view.count(c), Ok(1));
            let item = view.get(c, &[0]).unwrap().unwrap();
            assert_eq!(item.map_get(b"seq").unwrap().unwrap().as_u64(), Ok(seq));
            let value = item.map_get(b"payload").unwrap().unwrap();
            let bytes = value.as_bytes().unwrap();
            assert_eq!(bytes.len(), 65536);
            assert_eq!(bytes[..8], (1000 + seq).to_le_bytes());
            assert!(
                bytes
                    .iter()
                    .enumerate()
                    .skip(8)
                    .all(|(i, b)| *b == (((1000 + seq) * 13 + i as u64) % 251) as u8)
            );
        }
    }
    pub(super) fn audit(db: &Database, revision: u64, seq: u64, changed: bool, catalog: bool) {
        assert_eq!((seq, catalog), (4, true));
        check(db, revision, changed);
        STEPS.with_borrow_mut(|steps| steps.push(("reopened", revision)));
    }
    pub(super) fn note(
        name: &'static str,
        db: &Database,
        revision: u64,
        seq: u64,
        changed: bool,
        _elapsed: u128,
        detail: &str,
        catalog: bool,
    ) {
        assert_eq!((seq, changed, catalog), (4, true, true));
        assert!(detail.contains(&format!(r#""reopened_revision":{},"#, revision - 1)));
        check(db, revision, true);
        STEPS.with_borrow_mut(|steps| steps.push((name, revision)));
    }
    mod tests_local {
        use super::*;
        #[test]
        fn faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes() {
            let scratch = crate::tests_local::Scratch::new("tiny-faults");
            let path = scratch.0.join("seed.wdb");
            let disk = SimulatedDisk::new().unwrap();
            let db = Database::create_on(disk.clone(), [41; 16], limits(TINY)).unwrap();
            db.create_collection().unwrap();
            db.create_collection().unwrap();
            let c = db.create_collection().unwrap();
            let mut tx = db.begin();
            tx.put(c, &[0], &row(&db, 0, 4)).unwrap();
            assert_eq!(tx.commit(), Ok(4));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
            drop(tx);
            drop(db);
            fs::write(&path, disk.durable_image().unwrap()).unwrap();
            let checks = v::collect(|| faults(&scratch.0.join("out"), &path));
            let expected = [
                ("allocation", 5),
                ("append_drop", 5),
                ("append_persist", 5),
                ("root_drop", 5),
                ("root_persist", 6),
                ("witness_drop", 6),
                ("witness_persist", 6),
                ("acknowledged", 6),
            ];
            assert_eq!(
                STEPS.take(),
                expected
                    .into_iter()
                    .flat_map(|(name, rev)| [("reopened", rev), (name, rev + 1)])
                    .collect::<Vec<_>>()
            );
            checks.expect("result,error.map_or(", 8);
            checks.expect("tx.commit(),Err(Error::Closed)", 7);
        }
    }
}

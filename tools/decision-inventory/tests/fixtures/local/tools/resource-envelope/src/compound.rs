#[cfg(all(test, unix))]
use tests_local::{
    Child, Gate, LOW, at_capacity, checked_compact, clock, copy_to, inline, marker, observe, ready,
    restore, sequential, sparse, stage, tag,
};
// Confirm that the rejected draft actually requested four distinct MiB
// chunks. Even a smaller payload can be large enough to fail the commit.
#[cfg(all(test, unix))]
trait CheckDraft {
    fn add(
        &mut self,
        collection: weekend_db::CollectionId,
        key: &[u8],
        value: &Value,
    ) -> weekend_db::Result<()>;
}
#[cfg(all(test, unix))]
impl CheckDraft for weekend_db::Transaction<'_> {
    fn add(
        &mut self,
        collection: weekend_db::CollectionId,
        key: &[u8],
        value: &Value,
    ) -> weekend_db::Result<()> {
        assert_eq!(value.len(), Ok(4));
        for i in 0..4 {
            let chunk = value.list_get(i)?;
            let bytes = chunk.as_bytes()?;
            assert_eq!(bytes.len(), 1_048_576);
            assert_eq!(&bytes[..8], &(9000 + i as u64).to_le_bytes());
        }
        self.put(collection, key, value)
    }
}
#[cfg(test)]
mod tests_local {
    use super::*;
    // Drive each worker closure on its caller for the small marker fixture,
    // without synchronization or detached work. The same scheduler is used
    // for the sustained writer lanes.
    pub(crate) struct Scope;
    pub(crate) struct Finished<T>(T);
    pub(crate) fn inline<T>(run: impl FnOnce(&Scope) -> T) -> T {
        run(&Scope)
    }
    impl Scope {
        pub(crate) fn spawn<T>(&self, work: impl FnOnce() -> T) -> Finished<T> {
            Finished(work())
        }
    }
    impl<T> Finished<T> {
        pub(crate) fn join(self) -> Result<T, ()> {
            Ok(self.0)
        }
    }
    thread_local! {
        static GATES:std::cell::RefCell<Vec<(usize,usize)>>=const { std::cell::RefCell::new(Vec::new()) };
        static READERS:std::cell::RefCell<Vec<(u64,usize,u64)>>=const { std::cell::RefCell::new(Vec::new()) };
        static EVENTS:std::cell::Cell<usize>=const { std::cell::Cell::new(0) };
    }
    pub(super) struct Gate(usize);
    impl Gate {
        pub(super) fn new(participants: usize) -> Self {
            GATES.with_borrow_mut(|g| {
                g.push((participants, 0));
                Self(g.len() - 1)
            })
        }
        pub(super) fn wait(&self) {
            GATES.with_borrow_mut(|g| g[self.0].1 += 1);
        }
    }
    pub(super) fn tag(db: &Database, writer: usize, seq: u64) -> Value {
        db.unsigned(writer as u64 * 256 + seq).unwrap()
    }
    pub(super) fn observe(
        view: &Snapshot<'_>,
        db: &Database,
        writer: usize,
        expected: Option<u64>,
    ) -> (u64, Value) {
        let value = view
            .get(db.collection_id(3), &[writer as u8])
            .unwrap()
            .unwrap();
        let marker = value.as_u64().unwrap();
        assert_eq!(marker / 256, writer as u64);
        let seq = marker % 256;
        if let Some(old) = expected {
            assert_eq!(seq, old);
        }
        READERS.with_borrow_mut(|log| log.push((view.revision(), writer, seq)));
        (seq, value)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn clock(
        phase: &str,
        db: &Database,
        revision: u64,
        seq: u64,
        changed: bool,
        _: u128,
        detail: &str,
        catalog: bool,
    ) {
        assert_eq!(phase, "contended_commits");
        assert_eq!((revision, seq), (37, 4));
        assert_eq!(db.snapshot().revision(), revision);
        assert!(catalog && !changed);
        let (writes, reads) = detail.split_once(r#"],"reader_ns":["#).unwrap();
        assert_eq!(writes.matches(',').count() + 1, 32);
        assert_eq!(
            reads.split_once(']').unwrap().0.matches(',').count() + 1,
            256
        );
        EVENTS.set(EVENTS.get() + 1);
    }
    #[cfg(unix)]
    #[test]
    fn serial_contention_checks_every_rendezvous_request_and_reader_pair() {
        let db = Database::new().unwrap();
        for _ in 0..3 {
            db.create_collection().unwrap();
        }
        let c = db.collection_id(3);
        let mut seed = db.begin();
        for writer in 0..8 {
            seed.put(c, &[writer as u8], &tag(&db, writer, 0)).unwrap();
        }
        assert_eq!(seed.commit(), Ok(4));
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
        contended(&db, 0);
        assert_eq!(EVENTS.take(), 1);
        assert_eq!(GATES.take(), [(11, 11), (8, 32), (8, 32)]);
        let reads = READERS.take();
        assert_eq!(reads.len(), 2 * 128 * 8 * 2);
        for (n, pair) in reads.chunks_exact(2).enumerate() {
            assert_eq!(pair, [(37, n % 8, 4), (4, n % 8, 0)]);
        }
    }
    // Preserve the original commit clock and all bookmark IDs. A sparse
    // prefix and small records keep the real append limit in reach without
    // paying for 42 MiB of payloads on each invocation. The separate full
    // pair fixtures retain the original byte counts and payload digests.
    pub(super) const LOW: usize = 4 * MIB;
    pub(super) fn sparse(path: &Path, policy: Limits) -> weekend_db::Result<Database> {
        drop(Database::create_file(path, policy)?);
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_len(58 * 1024 * 1024).unwrap();
        file.sync_all().unwrap();
        drop(file);
        Database::open_file(path, policy)
    }
    pub(super) fn marker(db: &Database, epoch: u64) -> Value {
        db.unsigned(epoch).unwrap()
    }
    thread_local! {
        static PHASES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    pub(super) fn ready(db: &Database) {
        assert_eq!(db.snapshot().revision(), 180);
        assert_eq!(db.snapshot().count(db.collection_id(1)), Ok(48));
        assert_eq!(db.snapshot().count(db.collection_id(3)), Ok(8));
    }
    pub(super) fn sequential(db: &Database) {
        writers(db);
        assert_eq!(db.snapshot().revision(), 212);
    }
    pub(super) fn at_capacity(db: &Database, revision: u64, seq: u64) {
        assert_eq!((revision, seq), (212, 4));
        assert!(db.storage_space().unwrap().remaining_append_bytes < 4 * 1024 * 1024);
    }
    pub(super) fn copy_to(
        source: &Path,
        path: &Path,
        limits: Limits,
    ) -> weekend_db::Result<storage::CompactionStats> {
        assert!(!path.exists());
        assert_eq!(path.file_name().unwrap(), "backup.wdb");
        storage::backup_file(source, path, limits)
    }
    pub(super) fn restore(
        source: &Path,
        path: &Path,
        limits: Limits,
    ) -> weekend_db::Result<storage::CompactionStats> {
        assert_eq!(source.file_name().unwrap(), "backup.wdb");
        assert!(source.is_file());
        assert_eq!(path.file_name().unwrap(), "restored.wdb");
        storage::restore_file(source, path, limits)
    }
    pub(super) fn checked_compact(
        path: &Path,
        limits: Limits,
    ) -> weekend_db::Result<storage::CompactionStats> {
        assert!(path.is_file());
        // Both copy schedules must publish a restored image before
        // starting in-place compaction of the third destination.
        assert!(path.with_file_name("restored.wdb").is_file());
        Database::compact_file(path, limits)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn stage(
        phase: &str,
        db: &Database,
        revision: u64,
        seq: u64,
        changed: bool,
        _: u128,
        _: &str,
        catalog: bool,
    ) {
        assert!(catalog && !changed);
        assert_eq!(db.snapshot().revision(), revision);
        assert_eq!(db.retained_ids().unwrap(), (1..=64).collect::<Vec<_>>());
        assert_eq!(db.snapshot().count(db.collection_id(3)), Ok(8));
        for writer in 0..8 {
            check_cell(&db.snapshot(), db, writer, Some(seq));
        }
        for id in 1..=64 {
            let view = db.retained_snapshot(id).unwrap();
            assert_eq!(view.revision(), 51 + 2 * id);
            assert_eq!(view.count(db.collection_id(3)), Ok(8));
            assert_eq!(
                view.get(db.collection_id(2), b"nested")
                    .unwrap()
                    .unwrap()
                    .as_u64(),
                Ok(id)
            );
        }
        PHASES.with_borrow_mut(|log| log.push(phase.to_owned()));
    }
    #[cfg(unix)]
    #[test]
    fn native_copies_preserve_all_writer_rows_and_retained_snapshots() {
        let scratch = Scratch::new("native-copies");
        let dir = scratch.0.join("case");
        native(&dir);
        assert_eq!(
            PHASES.take(),
            [
                "fixture",
                "reopen",
                "backup_budget_rejected",
                "backup",
                "restore",
                "compact"
            ]
        );
        for name in ["restored.wdb", "compact.wdb"] {
            verify_file_bytes(&dir.join("backup.wdb"), &dir.join(name));
        }
    }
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
            assert!(to.is_file());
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
    fn compact_is_in_place_and_never_writes_the_copy_destination() {
        let scratch = Scratch::new("in-place");
        let source = scratch.0.join("source.wdb");
        let output = scratch.0.join("unused.wdb");
        drop(Database::create_file(&source, limits(CORE)).unwrap());
        maintenance("cycle_compact", &source, &output);
        assert!(source.is_file());
        assert!(!output.exists());
    }

    #[cfg(unix)]
    #[test]
    fn unknown_cycle_phase_cannot_create_a_destination() {
        let scratch = Scratch::new("unknown-cycle");
        let source = scratch.0.join("source.wdb");
        let output = scratch.0.join("unused.wdb");
        drop(Database::create_file(&source, limits(CORE)).unwrap());
        let before = fs::read(&source).unwrap();
        let result = std::panic::catch_unwind(|| maintenance("cycle", &source, &output));
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().downcast_ref::<&str>(),
            Some(&"invalid maintenance phase")
        );
        assert_eq!(fs::read(&source).unwrap(), before);
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 1);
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
    // Every dispatch may only consume fields provided by the caller.
    pub(super) struct Arguments(Vec<OsString>);
    impl std::ops::Deref for Arguments {
        type Target = [OsString];
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    impl<I: std::slice::SliceIndex<[OsString]>> std::ops::Index<I> for Arguments {
        type Output = I::Output;
        fn index(&self, index: I) -> &Self::Output {
            let field = self.0.get(index);
            assert!(field.is_some());
            field.unwrap()
        }
    }
    pub(super) fn args() -> Arguments {
        Arguments(ARGS.with_borrow(Clone::clone))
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
        fn reject_breadth(tail: &str) {
            let fail = std::panic::catch_unwind(|| command(tail));
            assert!(fail.is_err());
            assert_eq!(
                fail.unwrap_err().downcast_ref::<&str>(),
                Some(&"invalid breadth workload arguments")
            );
            assert!(CALLS.take().is_empty());
        }
        #[test]
        fn dispatch_rejects_unknown_breadth_modes_at_every_arity() {
            reject_breadth("-- unknown");
            reject_breadth("-- unknown 250");
            reject_breadth("-- unknown 250 1600");
            reject_breadth("-- unknown 250 1600 8");
        }
        #[test]
        fn invalid_period_command_cannot_start_a_load() {
            reject_breadth("-- unknown 250");
        }
        #[test]
        fn invalid_reader_writer_command_cannot_start_a_load() {
            reject_breadth("-- unknown 250 1600");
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
        fn unknown_image_mode_with_valid_check_arguments_cannot_dispatch_a_worker() {
            let failure =
                std::panic::catch_unwind(|| command("not-an-image unknown backup 54 false")).err();
            assert!(
                failure
                    .as_ref()
                    .and_then(|value| value.downcast_ref::<String>())
                    .is_some_and(|diagnostic| diagnostic.contains("unknown")
                        && diagnostic.contains("inspect"))
            );
            assert!(CALLS.take().is_empty());
        }
        #[test]
        fn unknown_image_mode_rejects_before_opening_the_supplied_path() {
            let failure = std::panic::catch_unwind(|| command("not-an-image unknown")).err();
            assert!(
                failure
                    .as_ref()
                    .and_then(|value| value.downcast_ref::<String>())
                    .is_some_and(|diagnostic| diagnostic.contains("unknown")
                        && diagnostic.contains("inspect"))
            );
            assert!(CALLS.take().is_empty());
        }
    }
}

// Replay the isolated controller independently of the writer, budget
// and child-copy tests above. A worker response contains its own image,
// so the controller can be checked one phase at a time.
#[cfg(all(test, unix))]
use sim::log;
#[cfg(all(test, unix))]
mod sim {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static EVENTS:RefCell<Vec<(String,u64,u64)>>=const{RefCell::new(Vec::new())};
        static REPLY:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
    }

    fn marker(db: &Database) -> u64 {
        db.snapshot()
            .get(db.collection_id(1), b"cycle")
            .unwrap()
            .unwrap()
            .as_u64()
            .unwrap()
    }
    pub(super) fn write(db: &Database, start: u64) {
        let mut tx = db.begin();
        tx.put(
            db.collection_id(1),
            b"cycle",
            &db.unsigned(start + 4).unwrap(),
        )
        .unwrap();
        assert!(tx.commit().is_ok());
    }
    pub(super) fn decline(db: &Database, rev: u64, seq: u64) {
        assert_eq!(marker(db), seq);
        assert_eq!(rev, 212 + (seq - 4) * 8);
    }
    pub(super) fn answer(phase: &str, from: &Path, to: &Path, isolated: bool) -> String {
        assert!(isolated);
        let directory = to.parent().unwrap();
        let (src, dst) = match phase {
            "cycle_backup_rejected" => ("cycles.wdb", "rejected.wdb"),
            "cycle_backup" => ("cycles.wdb", "backup.wdb"),
            "cycle_restore" => ("backup.wdb", "restored.wdb"),
            "cycle_compact" => ("cycles.wdb", "cycles.wdb"),
            _ => panic!("unexpected isolated phase"),
        };
        assert_eq!(from, directory.join(src));
        assert_eq!(to, directory.join(dst));
        match phase {
            "cycle_backup_rejected" => {
                let compact = directory.join("reply.wdb");
                storage::backup_file(from, &compact, limits(CORE)).unwrap();
                REPLY.set(fs::read(&compact).unwrap());
                fs::remove_file(compact).unwrap();
                fs::File::create_new(to).unwrap();
            }
            "cycle_compact" => Database::compact_file(from, limits(CORE))
                .map(|_| ())
                .unwrap(),
            _ => REPLY.with_borrow(|image| fs::write(to, image).unwrap()),
        }
        phase.to_owned()
    }
    pub(super) fn compare(left: &Path, right: &Path) {
        assert!(left.is_file() && right.is_file());
        verify_file_bytes(left, right)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn log(
        phase: &str,
        db: &Database,
        rev: u64,
        seq: u64,
        changed: bool,
        _ns: u128,
        detail: &str,
        catalog: bool,
    ) {
        assert!(catalog && !changed);
        if phase != "cycle_open" {
            assert_eq!(detail, phase);
            assert_eq!(marker(db), seq);
        }
        EVENTS.with_borrow_mut(|events| events.push((phase.into(), rev, seq)));
    }
    mod tests_local {
        use super::*;
        #[test]
        fn each_isolated_cycle_reopens_and_retires_both_copies() {
            let scratch = crate::tests_local::Scratch::new("cycles");
            let seed = scratch.0.join("seed");
            let db = Database::create_file(&seed, limits(CORE)).unwrap();
            db.create_collection().unwrap();
            super::write(&db, 0);
            drop(db);
            let output = scratch.0.join("out");
            cycles(&output, &seed, true);
            let mut expected = Vec::new();
            for i in 0..24 {
                expected.push(("cycle_open".to_owned(), 212 + i * 32, 4 + i * 4));
                for phase in [
                    "cycle_backup_rejected",
                    "cycle_backup",
                    "cycle_restore",
                    "cycle_compact",
                ] {
                    expected.push((phase.to_owned(), 244 + i * 32, 8 + i * 4));
                }
            }
            assert_eq!(EVENTS.take(), expected);
            assert_eq!(fs::read_dir(&output).unwrap().count(), 1);
            let db = Database::open_file(output.join("cycles.wdb"), limits(CORE)).unwrap();
            assert_eq!(marker(&db), 100);
        }
    }
}

// The tiny fault fixture uses the real disk, draft workers, allocation
// refusal and both reopen operations. Three collections, one writer row,
// then one retained snapshot give the initial revision 5.
#[cfg(all(test, unix))]
use tiny_faults::{Bounded, START, TINY, audit, count_ready, note, send_on_panic};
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
    // The ready channel still transports one message per staged draft.
    // Count the producer handles before waiting, and drain any outstanding
    // messages on an interrupted prefix. All receives keep the same deadline.
    use std::{cell::Cell, rc::Rc};
    pub(super) struct Ready(mpsc::Sender<()>, Rc<Cell<usize>>);
    pub(super) struct Receipts {
        expected: Rc<Cell<usize>>,
        arrived: Cell<usize>,
        rx: mpsc::Receiver<()>,
    }
    pub(super) fn count_ready() -> (Ready, Receipts) {
        let (tx, rx) = mpsc::channel();
        let expected = Rc::new(Cell::new(0));
        (
            Ready(tx, expected.clone()),
            Receipts {
                expected,
                arrived: Cell::new(0),
                rx,
            },
        )
    }
    impl Ready {
        pub(super) fn issue(&self) -> mpsc::Sender<()> {
            self.1.set(self.1.get() + 1);
            self.0.clone()
        }
    }
    impl Receipts {
        fn next(&self) -> Result<(), mpsc::RecvTimeoutError> {
            self.rx.pull()?;
            self.arrived.set(self.arrived.get() + 1);
            Ok(())
        }
        pub(super) fn pull(&self) -> Result<(), mpsc::RecvTimeoutError> {
            assert_eq!(
                self.expected.get(),
                2,
                "both pending writers must be staged"
            );
            self.next()
        }
        pub(super) fn ok(self) -> Vec<weekend_db::Value> {
            let count = self.arrived.get();
            drop(self);
            assert_eq!(count, 2, "both ready signals must be consumed");
            Vec::new()
        }
    }
    impl Drop for Receipts {
        fn drop(&mut self) {
            while self.arrived.get() < self.expected.get() {
                if self.next().is_err() {
                    break;
                }
            }
        }
    }
    thread_local! {
        static SENDS:Cell<usize>=const{Cell::new(0)};
        static JOINS:Cell<usize>=const{Cell::new(0)};
    }
    impl Cleanup for Permit {
        fn cleanup(self) {
            let _ = self.send(());
        }
    }
    impl Pending<Permit> {
        pub(super) fn send(self, value: ()) -> Result<(), mpsc::SendError<()>> {
            self.take().send(value)?;
            SENDS.set(SENDS.get() + 1);
            Ok(())
        }
    }
    impl Cleanup for thread::ScopedJoinHandle<'_, ()> {
        fn cleanup(self) {
            let _ = self.join();
        }
    }
    impl Pending<thread::ScopedJoinHandle<'_, ()>> {
        pub(super) fn join(self) -> thread::Result<()> {
            self.take().join()?;
            JOINS.set(JOINS.get() + 1);
            Ok(())
        }
    }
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
        // Both workers have joined. Neither allocation refusal nor a
        // successful commit requires recovery. Every I/O fault does.
        assert_eq!(SENDS.take(), 2, "two explicit releases per fault");
        assert_eq!(JOINS.take(), 2, "two explicit joins per fault");
        let expected = match name {
            "allocation" | "acknowledged" => 0,
            "append_drop" | "append_persist" | "root_drop" | "root_persist" | "witness_drop"
            | "witness_persist" => 2,
            _ => panic!("unexpected fault label"),
        };
        assert_eq!(
            REFUSALS.swap(0, std::sync::atomic::Ordering::Relaxed),
            expected
        );
    }
    // This tests the archived caller's arm/commit/disarm sequence, not an
    // archived engine. Feed the requested allowance to today's allocator
    // for just the real commit. The old hook had wider database scope.
    thread_local! {
        static COMMANDS: RefCell<Option<Vec<Option<usize>>>> = const { RefCell::new(None) };
    }
    pub(super) fn archived() -> bool {
        COMMANDS.with_borrow(Option::is_some)
    }
    pub(super) struct Hook;
    pub(super) struct Commit<'a, 'db> {
        allocator: Option<&'a TestAllocator>,
        tx: &'a mut weekend_db::Transaction<'db>,
    }
    pub(super) fn legacy<'a, 'db>(
        allocator: &'a Option<Arc<TestAllocator>>,
        tx: &'a mut weekend_db::Transaction<'db>,
    ) -> (Hook, Commit<'a, 'db>) {
        (
            Hook,
            Commit {
                allocator: allocator.as_deref(),
                tx,
            },
        )
    }
    impl Hook {
        pub(super) fn fail_allocations_after(&self, allowance: Option<usize>) {
            COMMANDS.with_borrow_mut(|log| log.as_mut().unwrap().push(allowance));
        }
    }
    impl Commit<'_, '_> {
        pub(super) fn commit(self) -> weekend_db::Result<u64> {
            let allowance =
                COMMANDS.with_borrow(|log| log.as_ref().unwrap().last().copied().flatten());
            match allowance {
                Some(n) => self.allocator.unwrap().with_refusal(n, || self.tx.commit()),
                None => self.tx.commit(),
            }
        }
    }

    mod tests_local {
        use super::*;
        #[test]
        fn faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes() {
            assert!(!archived());
            run_schedule();
        }
        #[test]
        fn archived_caller_arms_only_the_allocation_commit() {
            struct Reset;
            impl Drop for Reset {
                fn drop(&mut self) {
                    COMMANDS.take();
                }
            }
            assert!(COMMANDS.replace(Some(vec![])).is_none());
            let _reset = Reset;
            run_schedule();
            let mut expected = [None; 9];
            expected[0] = Some(0);
            assert_eq!(COMMANDS.take().unwrap(), expected);
        }
        fn run_schedule() {
            // Both paths count worker refusals in the same process-wide atomic.
            static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
            let _guard = LOCK.lock().unwrap();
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

    // A thread-local assertion trace in the caller cannot observe the
    // pending worker transactions. Report their actual outcomes across
    // the existing join boundary, leaving the original assertion in place.
    static REFUSALS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    pub(super) trait CommitReceipt {
        fn record(&mut self) -> weekend_db::Result<u64>;
    }
    impl CommitReceipt for weekend_db::Transaction<'_> {
        fn record(&mut self) -> weekend_db::Result<u64> {
            let result = self.commit();
            if result == Err(Error::RecoveryRequired) {
                REFUSALS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            result
        }
    }
}

#[cfg(all(test, unix))]
use tiny_faults::CommitReceipt;

// Attribute natural events from each worker to its actual calling test.
// The scope, captured state, wait, release and join handles remain real.
#[cfg(all(test, unix))]
trait Named<'scope> {
    fn named(
        &'scope self,
        task: impl FnOnce() + Send + 'scope,
    ) -> thread::ScopedJoinHandle<'scope, ()>;
}
#[cfg(all(test, unix))]
impl<'scope, 'env> Named<'scope> for thread::Scope<'scope, 'env> {
    fn named(
        &'scope self,
        task: impl FnOnce() + Send + 'scope,
    ) -> thread::ScopedJoinHandle<'scope, ()> {
        let name = thread::current().name().expect("named caller").to_owned();
        thread::Builder::new()
            .name(name)
            .spawn_scoped(self, task)
            .unwrap()
    }
}

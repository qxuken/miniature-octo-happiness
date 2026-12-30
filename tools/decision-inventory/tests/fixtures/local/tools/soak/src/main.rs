// Keep the two real writers, readers, database files and maintenance calls.
// Fixtures control argv, starting history, update count, clock and output.
#[cfg(all(test, unix))]
use soak::{SourceRead, TraceRead, history, note, put, round as n};

// Report an incomplete seed in the caller, before either reader can
// encounter a missing key. Keep the seed commit on the original path.
#[cfg(all(test, unix))]
fn end(tx: &mut weekend_db::Transaction<'_>, c: weekend_db::CollectionId, pairs: u64) {
    assert_eq!(tx.count(c), Ok(4 * pairs as usize));
    tx.commit().unwrap();
}

#[cfg(all(test, unix))]
mod soak {
    use super::*;
    thread_local! {
        pub(super) static CHECKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    pub(super) trait SourceRead {
        fn measure(&mut self, bytes: &mut [u8]) -> std::io::Result<()>;
    }
    impl SourceRead for std::fs::File {
        fn measure(&mut self, bytes: &mut [u8]) -> std::io::Result<()> {
            std::io::Read::read_exact(self, bytes)?;
            CHECKED.set(CHECKED.get() + bytes.len());
            Ok(())
        }
    }
    pub(super) fn counter(value: &Value) -> u64 {
        let count = value.as_u64();
        assert!(count.is_ok());
        count.unwrap()
    }

    use std::cell::RefCell;
    type Reads = Vec<(u64, [u8; 3])>;
    thread_local! {
        pub(super) static ARGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        pub(super) static LINES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        pub(super) static READS: RefCell<Option<Reads>> = const { RefCell::new(None) };
    }
    // Replay the first eviction with all 256 slots, the original update
    // count, both live writers and both live readers. The first eight
    // bookmarks are prepared in one transaction per round.
    thread_local! {
        pub(super) static START:std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
        pub(super) static FAIL_SECOND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    pub(super) fn history(path: &Path) -> VecDeque<(u64, u64, u64)> {
        if START.get() == 0 {
            return VecDeque::new();
        }
        let db = Database::open_file(path, limits()).unwrap();
        let c = db.collection_id(1);
        assert_eq!(db.snapshot().count(c), Ok(1024));
        prepare(&db, c, 1, START.get())
    }
    pub(super) fn prepare(
        db: &Database,
        c: weekend_db::CollectionId,
        start: u64,
        last: u64,
    ) -> VecDeque<(u64, u64, u64)> {
        let mut retained = VecDeque::new();
        for round in start..=last {
            let mut tx = db.begin();
            let slots = if round == 0 {
                0..256
            } else {
                (round - 1) * WRITES..round * WRITES
            };
            for slot in slots {
                for w in 0..2 {
                    let item = record(
                        db,
                        w,
                        slot as u8,
                        if round == 0 { 0 } else { slot + 1 },
                        true,
                    );
                    for side in [0, 1] {
                        tx.put(c, &[w, side, slot as u8], &item).unwrap();
                    }
                }
            }
            let rev = tx.commit().unwrap();
            if round > 0 {
                let id = db.retain_snapshot(&db.snapshot()).unwrap();
                retained.push_back((id, round * WRITES, rev))
            }
        }
        retained
    }
    pub(super) fn writes() -> u64 {
        if FAIL_SECOND.take() {
            1
        } else if START.get() == 0 {
            2
        } else {
            WRITES
        }
    }
    pub(super) struct WriterFailure;
    pub(super) fn put(mut tx: weekend_db::Transaction<'_>, writer: u8, writes: u64) {
        sync_readers::update();
        tx.commit().unwrap();
        // Only the failure fixture selects one write. Both writers pass the
        // real barrier, commit their paired keys and reach their last write.
        if writes == 1 && writer == 1 {
            std::panic::resume_unwind(Box::new(WriterFailure));
        }
    }
    pub(super) fn round() -> u64 {
        START.get()
    }
    pub(super) fn args() -> impl Iterator<Item = String> {
        ARGS.take().into_iter()
    }
    pub(super) fn elapsed() -> Duration {
        Duration::from_secs(LINES.with_borrow(|l| l.len()) as u64)
    }
    macro_rules! note { ($($arg:tt)*) => {{let s=format!($($arg)*);soak::LINES.with_borrow_mut(|l|l.push(s));}} }
    pub(super) use note;
    // Record successful reads on the verifying thread only. Reader thread
    // counts depend on scheduling and are deliberately outside this oracle.
    pub(super) trait TraceRead {
        fn see(&self, c: weekend_db::CollectionId, key: &[u8])
        -> weekend_db::Result<Option<Value>>;
    }
    impl TraceRead for Snapshot<'_> {
        fn see(
            &self,
            c: weekend_db::CollectionId,
            key: &[u8],
        ) -> weekend_db::Result<Option<Value>> {
            let value = self.get(c, key)?;
            sync_readers::observe();
            READS.with_borrow_mut(|reads| {
                if let Some(r) = reads {
                    r.push((self.revision(), key.try_into().unwrap()));
                }
            });
            Ok(value)
        }
    }
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use std::{fs, path::PathBuf};

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn counter_and_repeated_payload_have_distinct_physical_shapes() {
        let db = Database::new().unwrap();
        assert_eq!(record(&db, 1, 3, 400, false).as_u64(), Ok(400));
        let nested = record(&db, 1, 3, 400, true);
        assert_eq!(nested.len(), Ok(2));
        assert_eq!(read_record(&nested, 1, 3, true), 400);
        let mut expected = (400_u64..416)
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        expected[126..].copy_from_slice(&[1, 3]);
        for key in [b"a", b"b"] {
            assert_eq!(
                nested.map_get(key).unwrap().unwrap().as_bytes().unwrap(),
                expected
            );
        }
    }

    #[test]
    fn second_writer_failure_resumes_after_both_commits() {
        let path = std::env::temp_dir().join(format!("soak-failure-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let scratch = Scratch(path);
        let dir = scratch.0.join("new");
        soak::ARGS.set(vec![
            "soak".into(),
            dir.to_str().unwrap().into(),
            "1".into(),
            "1".into(),
            "3".into(),
        ]);
        soak::FAIL_SECOND.set(true);
        let failure = std::panic::catch_unwind(main);
        assert!(matches!(failure, Err(ref payload) if payload.is::<soak::WriterFailure>()));
        assert!(soak::LINES.take().is_empty());
        assert!(!dir.join("backup.db").try_exists().unwrap());
        assert!(!dir.join("restore.db").try_exists().unwrap());
        let db = Database::open_file(&dir.join("live.db"), limits()).unwrap();
        verify(&db, 1, &VecDeque::new(), 4, 3, false);
    }

    fn exercise(nested: bool, seconds: u64, maximum: u64) {
        let path =
            std::env::temp_dir().join(format!("soak-{}-{seconds}-{maximum}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let scratch = Scratch(path);
        let dir = scratch.0.join("new");
        let mut args = vec![
            "soak".into(),
            dir.to_str().unwrap().into(),
            seconds.to_string(),
            maximum.to_string(),
            "3".into(),
        ];
        if nested {
            args.push("--nested".into());
        }
        soak::ARGS.set(args);
        soak::READS.set(Some(vec![]));
        main();
        let rounds = seconds.min(maximum);
        let lines = soak::LINES.take();
        assert_eq!(lines.len() as u64, rounds + 1);
        let reads = soak::READS.take().unwrap();
        // 2 seed revisions. Each round has two writers, a bookmark and
        // (from round nine on) one eviction. Enumerate both sides of each
        // row in every view, including the evicted yet still-live snapshot.
        let mut expected = vec![];
        let mut check = |revision| {
            for writer in [0, 1] {
                for slot in [0, 1, 2] {
                    for side in [0, 1] {
                        expected.push((revision, [writer, side, slot]));
                    }
                }
            }
        };
        let mut head = 2;
        let mut markers = VecDeque::new();
        for n in 1..=rounds {
            check(head);
            head += 4;
            markers.push_back(head);
            head += 1;
            if n > 8 {
                check(markers.pop_front().unwrap());
                head += 1;
            }
            // Current image before and after compaction, backup and restore.
            for _ in 0..4 {
                check(head);
                for &revision in &markers {
                    check(revision);
                }
            }
            let line = &lines[n as usize - 1];
            assert!(line.starts_with(&format!("{{\"round\":{n},\"records\":12,")));
            assert_eq!(line.contains("\"nested_bytes\":128,"), nested);
            assert!(line.contains(&format!("\"revision\":{head},")));
            assert!(line.contains(&format!("\"retained\":{},", markers.len())));
        }
        assert_eq!(reads, expected);
        assert!(lines.last().unwrap().starts_with("{\"complete\":true,"));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        let db = Database::open_file(dir.join("live.db"), limits()).unwrap();
        assert_eq!(db.snapshot().revision(), head);
        let ids = db.retained_ids().unwrap();
        assert_eq!(
            ids,
            (rounds.saturating_sub(7).max(1)..=rounds).collect::<Vec<_>>()
        );
        for (id, revision) in ids.into_iter().zip(markers) {
            assert_eq!(db.retained_snapshot(id).unwrap().revision(), revision);
        }
    }

    #[test]
    fn paired_workers_stop_after_complete_reads() {
        sync_readers::TRACK.set(true);
        exercise(false, 1, 1);
        assert_eq!(
            sync_readers::JOINS.take(),
            2,
            "both stopped readers explicitly joined"
        );
    }
    #[test]
    fn stop_at_duration_before_round_cap() {
        exercise(false, 2, 3);
    }
    #[test]
    fn turnover_after_nine_nested_rounds_releases_only_the_oldest_bookmark() {
        exercise(true, 10, 9);
    }
    fn full_width(start: u64) {
        let path = std::env::temp_dir().join(format!("soak-full-{}-{start}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let scratch = Scratch(path);
        let dir = scratch.0.join("new");
        soak::START.set(start);
        let round = start + 1;
        soak::ARGS.set(vec![
            "soak".into(),
            dir.to_str().unwrap().into(),
            "1".into(),
            round.to_string(),
            "256".into(),
            "--nested".into(),
        ]);
        main();
        let lines = soak::LINES.take();
        assert_eq!(lines.len(), 2);
        soak::START.set(0);
        assert!(lines[0].starts_with(&format!("{{\"round\":{round},\"records\":1024,")));
        assert_eq!(
            lines[0].contains("\"refused_compaction_bytes\":4325376"),
            round == 9
        );
        assert_eq!(soak::CHECKED.take() > 0, round == 9);
        assert!(lines[1].contains(&format!("\"rounds\":{round},")));
        let db = Database::open_file(dir.join("live.db"), limits()).unwrap();
        assert_eq!(
            db.retained_ids().unwrap(),
            (round.saturating_sub(7).max(1)..=round).collect::<Vec<_>>()
        );
        assert_eq!(db.snapshot().revision(), if round == 9 { 84 } else { 7 });
        drop(db);
        // A refused in-place compaction leaves its private partial output.
        // Neither copy nor the refusal oracle may leave a named backup.
        let mut partials = 0;
        for entry in fs::read_dir(&dir).unwrap() {
            let entry = entry.unwrap();
            if entry.file_name() == "live.db" {
                continue;
            }
            let name = entry.file_name().into_string().unwrap();
            assert!(name.starts_with(".wdb-compact-") && name.ends_with(".tmp"));
            assert!(entry.file_type().unwrap().is_file());
            partials += 1;
        }
        assert_eq!(partials, usize::from(round == 9));
    }
    #[test]
    fn first_full_width_round_does_not_report_refusal() {
        full_width(0)
    }
    #[test]
    fn turnover_after_nine_nested_rounds_checks_refusal_at_full_width() {
        full_width(8)
    }
    // Seed one complete turn of the default writer workload per checkpoint,
    // with each turn's rows published in one transaction. The same retained
    // values must still open under the original 4224 KiB refusal budget.
    #[test]
    fn refusal_rechecks_the_entire_file_and_all_retained_values() {
        let path = std::env::temp_dir().join(format!("soak-refusal-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let scratch = Scratch(path);
        let file = scratch.0.join("live.db");
        let db = Database::create_file(&file, limits()).unwrap();
        let c = db.create_collection().unwrap();
        let mut retained = soak::prepare(&db, c, 0, 9);
        db.release_retained(retained.pop_front().unwrap().0)
            .unwrap();
        let revision = db.snapshot().revision();
        drop(db);
        let before = fs::read(&file).unwrap();
        check_refusal(&file, 9 * 32, &retained, revision);
        assert!(fs::read(&file).unwrap() == before);
        assert_eq!(soak::CHECKED.take(), before.len());
        assert!(!file.with_extension("before").exists());
    }
}

// Use a named worker only for this one-round transcript. The clock still
// advances at the real output boundary and every stop load reads the atomic.
#[cfg(all(test, unix))]
use sync_readers::{Signal, TrackPair, Workers};
#[cfg(all(test, unix))]
mod sync_readers {
    use super::*;
    use std::{cell::Cell, thread};

    thread_local! {
        pub(super) static TRACK:Cell<bool>=const{Cell::new(false)};
        pub(super) static JOINS:Cell<usize>=const{Cell::new(0)};
        static READ_KEYS:Cell<usize>=const{Cell::new(0)};
        static WRITTEN:Cell<usize>=const{Cell::new(0)};
        static UPDATES:Cell<usize>=const{Cell::new(0)};
        static LAST:Cell<Option<bool>>=const{Cell::new(None)};
    }
    pub(super) fn observe() {
        if TRACK.get() {
            READ_KEYS.set(READ_KEYS.get() + 1);
        }
    }
    pub(super) fn update() {
        if TRACK.get() {
            assert_eq!(WRITTEN.take(), 2, "both sides of each transaction");
            UPDATES.set(UPDATES.get() + 1);
        }
    }
    pub(super) trait TrackPair {
        fn add(
            &mut self,
            id: weekend_db::CollectionId,
            key: &[u8],
            value: &Value,
        ) -> weekend_db::Result<()>;
    }
    impl TrackPair for weekend_db::Transaction<'_> {
        fn add(
            &mut self,
            id: weekend_db::CollectionId,
            key: &[u8],
            value: &Value,
        ) -> weekend_db::Result<()> {
            self.put(id, key, value)?;
            if TRACK.get() {
                WRITTEN.set(WRITTEN.get() + 1);
            }
            Ok(())
        }
    }
    pub(super) struct Signal {
        stop: AtomicBool,
        sampled: AtomicBool,
    }
    impl Signal {
        pub(super) fn new(initial: bool) -> Self {
            Self {
                stop: AtomicBool::new(initial),
                sampled: AtomicBool::new(false),
            }
        }
        pub(super) fn load(&self, ordering: Ordering) -> bool {
            let value = self.stop.load(ordering);
            if TRACK.get() {
                LAST.set(Some(value));
                self.sampled.store(true, Ordering::Relaxed);
                assert_eq!(READ_KEYS.take(), 4, "two complete pairs per observation");
            }
            value
        }
        pub(super) fn store(&self, value: bool, ordering: Ordering) {
            // Select a schedule with at least one read before stopping.
            // If a worker fails before sampling, always signal stop anyway.
            if TRACK.get() {
                let start = Instant::now();
                while !self.sampled.load(Ordering::Relaxed)
                    && start.elapsed() < Duration::from_secs(2)
                {
                    thread::yield_now();
                }
            }
            self.stop.store(value, ordering);
        }
    }

    type Handle<'s> = thread::ScopedJoinHandle<'s, ()>;
    pub(super) trait Workers<'s> {
        fn watch(&'s self, task: impl FnOnce() + Send + 's) -> Handle<'s>;
        fn write(&'s self, task: impl FnOnce() + Send + 's) -> Handle<'s>;
    }
    impl<'s, 'e> Workers<'s> for thread::Scope<'s, 'e> {
        fn watch(&'s self, task: impl FnOnce() + Send + 's) -> Handle<'s> {
            if !TRACK.get() {
                return self.spawn(task);
            }
            thread::Builder::new()
                .name(thread::current().name().unwrap().to_owned())
                .spawn_scoped(self, move || {
                    TRACK.set(true);
                    task();
                    assert_eq!(
                        LAST.get(),
                        Some(true),
                        "reader exited without observing stop"
                    );
                })
                .unwrap()
        }
        fn write(&'s self, task: impl FnOnce() + Send + 's) -> Handle<'s> {
            if !TRACK.get() {
                return self.spawn(task);
            }
            thread::Builder::new()
                .name(thread::current().name().unwrap().to_owned())
                .spawn_scoped(self, move || {
                    TRACK.set(true);
                    task();
                    assert_eq!(UPDATES.take(), 2, "both paired updates per writer");
                })
                .unwrap()
        }
    }
    impl Cleanup for Handle<'_> {
        fn cleanup(self) {
            let _ = self.join();
        }
    }
    impl Pending<Handle<'_>> {
        pub(super) fn join(self) -> thread::Result<()> {
            let result = self.take().join();
            if TRACK.get() {
                // As with writers, preserve the original payload, including
                // a bounded-prefix return. All other readers are still joined.
                if let Err(e) = result {
                    std::panic::resume_unwind(e)
                }
                JOINS.set(JOINS.get() + 1);
                return Ok(());
            }
            result
        }
    }
}

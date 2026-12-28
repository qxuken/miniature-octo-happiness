// Replay just the copy pipeline on a near-capacity file. The original
// breadth seed and disjoint writes have their own independent tests.
#[cfg(test)]
use crate::tests_local::{checked_compact, copy_to, restore};
#[cfg(test)]
use tests_local::{bounded, check_copy, done, seen, stamp};
// Keep the full 1024-row write and all seven simulated fault schedules.
// The torn-tail fixture separately starts from a padded retained image.
#[cfg(test)]
use tests_local::{Cut, Scalar, audit, audit_values, prove_publication, same_copy};
#[cfg(test)]
mod tests_local {
    use super::*;
    pub(super) fn bounded(path: &Path, policy: weekend_db::Limits) -> weekend_db::Result<Database> {
        let db = Database::create_file(path, policy)?;
        db.create_collection()?;
        assert_eq!(stage(&db, 0..1, 0).commit(), Ok(2));
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
        drop(db);
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_len(MAX_IMAGE_BYTES as u64).unwrap();
        file.sync_all().unwrap();
        drop(file);
        Database::open_file(path, policy)
    }
    pub(super) fn seen(db: &Database) {
        assert_eq!(db.snapshot().revision(), 3);
        let old = db.retained_snapshot(1).unwrap();
        assert_eq!(old.revision(), 2);
        let c = db.collection_id(1);
        for view in [db.snapshot(), old] {
            assert_eq!(view.count(c), Ok(1));
            assert_eq!(
                view.get(c, &0u32.to_be_bytes()).unwrap().unwrap().as_u64(),
                Ok(0)
            );
        }
    }
    thread_local! {
        static PHASES:std::cell::RefCell<Vec<String>>=const { std::cell::RefCell::new(Vec::new()) };
    }
    pub(super) fn stamp(
        phase: &str,
        db: &Database,
        updates: Updates,
        _: Duration,
        inspected: Option<bool>,
    ) {
        assert!(updates == Updates::Seed && inspected.is_none());
        seen(db);
        PHASES.with_borrow_mut(|p| p.push(phase.to_owned()));
    }
    pub(super) fn check_copy(dir: &Path, compacted: &Path, identity: [u8; 16]) {
        assert_eq!(compacted, dir.join("compact.wdb"));
        for name in ["source.wdb", "backup.wdb", "restored.wdb", "compact.wdb"] {
            let path = dir.join(name);
            let info = storage::inspect_file(&path, limits(CORE)).unwrap();
            assert_eq!(info.identity, identity);
            assert_eq!(info.revision, 3);
        }
    }
    pub(super) fn done(compacted: &Path) {
        assert!(fs::metadata(compacted).unwrap().len() < MAX_IMAGE_BYTES as u64);
    }
    #[test]
    fn near_limit_copy_phases_preserve_the_retained_value() {
        let scratch = crate::tests_local::Scratch::new("copy-breadth");
        run(&scratch.0.join("case"));
        assert_eq!(
            PHASES.take(),
            [
                "near_cap",
                "image_limit",
                "reopen",
                "backup",
                "restore",
                "compact"
            ]
        );
    }
    // Exercise both updates before the full ordered scan. A wrong rule at
    // key zero alone would otherwise miss the disjoint range entirely.
    pub(super) fn audit_values(
        view: &Snapshot<'_>,
        collection: CollectionId,
        digest: &mut u64,
        expected: impl Fn(u32) -> u64,
    ) {
        if SMALL_HISTORY.get() {
            // The winner fills the first range. The retry replaces
            // all the independent rows with one shared scalar.
            let first = if view.revision() >= 134 { 1024 } else { 1 };
            let rows = view.scan(collection).unwrap();
            assert_eq!(rows.len(), first as usize + 1024);
            hash(digest, &view.revision().to_le_bytes());
            for (index, (key, value)) in (0u32..first).chain(2048..3072).zip(rows) {
                assert_eq!(key, index.to_be_bytes());
                let bits = value.as_u64().unwrap();
                assert_eq!(bits, expected(index));
                hash(digest, &bits.to_le_bytes());
            }
            return;
        }
        for key in [0u32, 2048, 3071, 3072] {
            let value = view.get(collection, &key.to_be_bytes()).unwrap().unwrap();
            assert_eq!(value.as_u64(), Ok(expected(key)));
        }
        verify_values(view, collection, digest, expected);
    }
    pub(super) trait Scalar {
        fn number(&self) -> weekend_db::Result<u64>;
    }
    impl Scalar for Value {
        fn number(&self) -> weekend_db::Result<u64> {
            let bits = self.as_u64();
            assert!(bits.is_ok());
            bits
        }
    }

    thread_local! {
        static OBSERVED:std::cell::RefCell<Vec<(String,u64,bool)>>=const { std::cell::RefCell::new(Vec::new()) };
        static SMALL_HISTORY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    pub(super) fn audit(
        phase: &str,
        db: &Database,
        updates: Updates,
        _: Duration,
        inspected: Option<bool>,
    ) {
        let c = db.collection_id(1);
        let old = db.retained_snapshot(1).unwrap();
        assert_eq!(old.revision(), 2);
        assert_eq!(old.count(c), Ok(1));
        assert_eq!(
            old.get(c, &0u32.to_be_bytes()).unwrap().unwrap().as_u64(),
            Ok(17)
        );
        let head = db.snapshot();
        assert_eq!(head.revision(), updates.revision());
        let changed = updates == Updates::First;
        assert_eq!(head.count(c), Ok(if changed { 1024 } else { 1 }));
        for key in 0..if changed { 1024u32 } else { 1 } {
            let row = head.get(c, &key.to_be_bytes()).unwrap().unwrap();
            let expected = if changed {
                (65u64 << 32) + u64::from(key)
            } else {
                17
            };
            assert_eq!(row.as_u64(), Ok(expected));
        }
        OBSERVED
            .with_borrow_mut(|o| o.push((phase.to_owned(), head.revision(), inspected.unwrap())));
    }

    pub(super) fn prove_publication(
        image: &[u8],
        append: &[u8],
        events: &[IoEvent],
        first: usize,
        last: usize,
    ) {
        let flushes = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| (e.kind == IoKind::Sync).then_some(i))
            .collect::<Vec<_>>();
        assert_eq!(flushes.len(), 3);
        assert_eq!((flushes[0], flushes[2]), (first, last));
        assert!(!append.is_empty());
        let data = events[..first]
            .iter()
            .filter(|e| e.kind == IoKind::Write)
            .collect::<Vec<_>>();
        assert_eq!(data[0].offset, image.len() as u64);
        assert_eq!(data.iter().map(|e| e.len).sum::<usize>(), append.len());
    }

    pub(super) trait Cut<T> {
        fn chosen(self) -> T;
    }
    impl<'a> Cut<(usize, &'a IoEvent)> for Option<(usize, &'a IoEvent)> {
        fn chosen(self) -> (usize, &'a IoEvent) {
            assert!(matches!(self, Some((_, io)) if io.kind == IoKind::Write));
            self.unwrap()
        }
    }

    // The padding is unreachable after compaction. Compare the exact bytes
    // with a separate compaction of the untouched seed.
    pub(super) fn same_copy(recovered: &SimulatedDisk, seed: &[u8]) -> bool {
        let disk = SimulatedDisk::from_image(seed).unwrap();
        let mut db = Database::open_on(disk, limits(256 * MIB)).unwrap();
        let pristine = SimulatedDisk::new().unwrap();
        db.compact_to(pristine.clone()).unwrap();
        recovered.durable_image().unwrap() == pristine.durable_image().unwrap()
    }

    fn bookmarked(db: &Database) {
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, &0u32.to_be_bytes(), &db.unsigned(17).unwrap())
            .unwrap();
        assert_eq!(tx.commit(), Ok(2));
        drop(tx);
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
        for rev in 4..=132 {
            assert_eq!(db.begin().commit(), Ok(rev));
        }
    }

    // Measure the physical growth on a private copy. Leave one full write
    // and one further region free, so the tear falls inside a later write.
    fn padding(seed: &[u8]) -> u64 {
        let disk = SimulatedDisk::from_image(seed).unwrap();
        let db = Database::open_on(disk.clone(), limits(CORE)).unwrap();
        assert_eq!(db.begin().commit(), Ok(133));
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(stage(&db, 0..1024, 65).commit(), Ok(134));
        let events = disk.trace().unwrap();
        let first = events.iter().find(|io| io.kind == IoKind::Write).unwrap();
        let spare = first.len + storage::REGION;
        (MAX_IMAGE_BYTES - disk.durable_image().unwrap().len() - spare) as u64
    }

    fn reopen_padded(file: &Path, length: u64) -> Database {
        let handle = fs::OpenOptions::new().write(true).open(file).unwrap();
        assert!(length > handle.metadata().unwrap().len());
        handle.set_len(length).unwrap();
        handle.sync_all().unwrap();
        drop(handle);
        Database::open_file(file, limits(CORE)).unwrap()
    }

    #[test]
    fn torn_tail_retries_before_at_and_after_the_last_aligned_fit() {
        let scratch = crate::tests_local::Scratch::new("tail-breadth");
        let file = scratch.0.join("seed.wdb");
        let db = Database::create_file(&file, limits(CORE)).unwrap();
        bookmarked(&db);
        drop(db);
        // Publish the last revision beyond a sparse prefix, leaving room
        // for one full 1024-key append but not two.
        let seed = fs::read(&file).unwrap();
        let db = reopen_padded(&file, seed.len() as u64 + padding(&seed));
        assert_eq!(db.begin().commit(), Ok(133));
        drop(db);
        let image = fs::read(&file).unwrap();
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let db = Database::open_on(disk.clone(), limits(CORE)).unwrap();
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(stage(&db, 0..1024, 65).commit(), Ok(134));
        let trace = disk.trace().unwrap();
        let flushes = trace
            .iter()
            .enumerate()
            .filter_map(|(n, e)| (e.kind == IoKind::Sync).then_some(n))
            .collect::<Vec<_>>();
        assert_eq!(flushes.len(), 3);
        let append = disk.durable_image().unwrap()[image.len()..].to_vec();
        drop(db);
        drop(disk);
        prove_publication(&image, &append, &trace, flushes[0], flushes[2]);
        retry_torn_append(&image, &append, &trace, flushes[0], flushes[2]);
        assert_eq!(
            OBSERVED.take(),
            [
                ("tail_before_fit", 133, true),
                ("tail_before_recovered", 134, false),
                ("tail_exact_fit", 133, true),
                ("tail_exact_recovered", 134, false),
                ("tail_limit_rejected", 133, true),
                ("tail_compact_retry", 134, true),
            ]
            .map(|(phase, rev, witness)| (phase.to_owned(), rev, witness))
        );
    }

    #[test]
    fn every_publication_cut_rechecks_the_head_bookmark_and_witness() {
        let scratch = crate::tests_local::Scratch::new("bounded-breadth");
        let file = scratch.0.join("input");
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on(disk.clone(), [43; 16], limits(CORE)).unwrap();
        bookmarked(&db);
        assert_eq!(db.begin().commit(), Ok(133));
        drop(db);
        fs::write(&file, disk.durable_image().unwrap()).unwrap();
        simulate(&file);
        assert_eq!(
            OBSERVED.take(),
            [
                ("acknowledged", 134, true),
                ("slot_drop", 133, true),
                ("witness_drop", 134, false),
                ("append_torn", 133, true),
                ("slot_before_checksum", 133, true),
                ("slot_through_checksum", 134, false),
                ("witness_before_checksum", 134, false),
                ("witness_through_checksum", 134, true),
            ]
            .map(|(phase, rev, witness)| (phase.to_owned(), rev, witness))
        );
    }

    #[test]
    fn epoch_boundaries_keep_the_last_full_or_single_write() {
        for (root, key, epoch) in [
            (2, 0, 2),
            (64, 1023, 9),
            (64, 1024, 0),
            (64, 1033, 0),
            (9, 1034, 0),
            (10, 1034, 10),
            (63, 1088, 0),
            (64, 1088, 64),
            (65, 1089, 0),
        ] {
            assert_eq!(seed_bits(root, key), (epoch << 32) | u64::from(key));
        }
    }

    #[test]
    fn drafts_write_exactly_the_half_open_key_range() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        for n in 0..=3 {
            let mut tx = stage(&db, 23..23 + n, 2);
            for key in 22u32..=26 {
                let v = tx.get(c, &key.to_be_bytes()).unwrap();
                assert_eq!(
                    v.map(|v| v.as_u64().unwrap()),
                    (23..23 + n)
                        .contains(&key)
                        .then_some((2 << 32) | u64::from(key))
                );
            }
            tx.abort().unwrap();
        }
    }

    #[test]
    fn seed_and_two_disjoint_writes_leave_the_early_views_intact() {
        let db = Database::with_limits(limits(CORE)).unwrap();
        let checks = v::collect(|| seed(&db));
        checks.expect("draft.commit(),Ok(", 4);
        checks.expect("db.retain_snapshot(", 64);
        let c = db.collection_id(1);
        let views = retained_views(&db);
        assert_eq!(views.len(), 64);
        let early = &views[..2];
        sustained::check_complete_seed(&db, c);
        // FNV-1a over each revision, its 4095 scalar fields, then both
        // ordered 4096-entry branches. Append roots 1 and 2 in that order.
        assert_eq!(
            verify_views(&db.snapshot(), early, c, Updates::Seed),
            0xac07_a5a5_7137_5409
        );
        assert_eq!(stage(&db, 0..1024, 65).commit(), Ok(134));
        assert_eq!(
            verify_views(&db.snapshot(), early, c, Updates::First),
            0x453b_b665_e86c_3ad6
        );

        let value = db.unsigned(SHARED).unwrap();
        let mut tx = db.begin();
        for key in 2048u32..3072 {
            tx.put(c, &key.to_be_bytes(), &value).unwrap();
        }
        assert_eq!(tx.commit(), Ok(135));
        assert_eq!(
            verify_views(&db.snapshot(), early, c, Updates::Both),
            0x0301_95b2_ea21_4667
        );
    }
    #[test]
    fn concurrent_retry_publishes_the_complete_disjoint_range_after_reopening() {
        let scratch = crate::tests_local::Scratch::new("concurrent-breadth");
        let file = scratch.0.join("seed.wdb");
        let db = Database::create_file(&file, limits(CORE)).unwrap();
        let identity = db.storage_identity().unwrap();
        db.create_collection().unwrap();
        // Existing keys give the third draft independent observations.
        // Missing keys would share the winner's collection dependency.
        assert_eq!(stage(&db, 2048..3072, 0).commit(), Ok(2));
        for revision in 3..=5 {
            assert_eq!(db.begin().commit(), Ok(revision));
        }
        for epoch in 1..=63 {
            assert_eq!(stage(&db, 0..1, epoch.min(9)).commit(), Ok(4 + 2 * epoch));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(epoch));
        }
        drop(db);
        let db = reopen_padded(&file, (MAX_IMAGE_BYTES - 6 * MIB) as u64);
        assert_eq!(stage(&db, 0..1, 9).commit(), Ok(132));
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(64));
        drop(db);

        SMALL_HISTORY.set(true);
        concurrent(&scratch.0, &file, identity);
        SMALL_HISTORY.set(false);
        let db = Database::open_file(scratch.0.join("concurrent.wdb"), limits(CORE)).unwrap();
        let c = db.collection_id(1);
        let head = db.snapshot();
        assert_eq!(head.revision(), 135);
        assert_eq!(head.count(c), Ok(2048));
        let old = db.retained_snapshot(64).unwrap();
        assert_eq!(old.count(c), Ok(1025));
        for key in 2048u32..3072 {
            assert_eq!(
                head.get(c, &key.to_be_bytes()).unwrap().unwrap().as_u64(),
                Ok(0x5348_4152_4544)
            );
            assert_eq!(
                old.get(c, &key.to_be_bytes()).unwrap().unwrap().as_u64(),
                Ok(u64::from(key))
            );
        }
    }

    #[test]
    fn pause_is_consumed_once_and_only_after_a_successful_sync() {
        let scratch = crate::tests_local::Scratch::new("pause");
        let (arrived, observed) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        // Queue the permit up front so no fixture depends on a scheduler.
        release.send(()).unwrap();
        let mut store = PauseAfterSync {
            file: FileStore::create(scratch.0.join("pause.wdb")).unwrap(),
            armed: Arc::new(AtomicBool::new(true)),
            pause: Some((arrived, resume)),
        };
        assert_eq!(store.sync(), Err(Error::Io));
        assert!(store.armed.load(Ordering::Relaxed));
        store.lock().unwrap();
        assert_eq!(store.sync(), Ok(()));
        assert_eq!(observed.try_recv(), Ok(()));
        assert!(!store.armed.load(Ordering::Relaxed));
        assert_eq!(store.sync(), Ok(()));
        assert_eq!(observed.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        store.unlock();
    }
}

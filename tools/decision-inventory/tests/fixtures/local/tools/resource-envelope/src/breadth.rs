// Keep the controller's full 1024-row write and all seven fault schedules.
// Start with one retained row, isolating the simulated publication from the
// separate near-cap torn-tail retry. Audit that latter call's inputs here.
#[cfg(test)]
use tests_local::{Scalar, audit, prove_publication};
#[cfg(test)]
mod tests_local {
    use super::*;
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

    #[test]
    fn every_publication_cut_rechecks_the_head_bookmark_and_witness() {
        let scratch = crate::tests_local::Scratch::new("bounded-breadth");
        let file = scratch.0.join("input");
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on(disk.clone(), [43; 16], limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, &0u32.to_be_bytes(), &db.unsigned(17).unwrap())
            .unwrap();
        assert_eq!(tx.commit(), Ok(2));
        drop(tx);
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
        for rev in 4..=133 {
            assert_eq!(db.begin().commit(), Ok(rev));
        }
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

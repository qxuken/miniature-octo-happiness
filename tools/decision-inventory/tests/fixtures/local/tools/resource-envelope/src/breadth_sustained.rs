#[cfg(test)]
pub(super) fn check_complete_seed(db: &Database, collection: CollectionId) {
    let start = Start {
        barrier: Barrier::new(1),
        clock: OnceLock::new(),
    };
    let samples = completion_paced(db, collection, &start, 133, 133);
    assert_eq!(samples.len(), 1);
    let [revision, _, a, b, c] = samples[0];
    assert_eq!([revision, a, b, c], [133, 0, 0, 0]);
}

#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn unstarted_and_outside_lanes_keep_seed_bits() {
        let seq = [0, 2, 3];
        assert_eq!(expected(1023, seq), (9 << 32) | 1023);
        assert_eq!(expected(1024, seq), 0x5355_0001_0000_0002);
        assert_eq!(expected(3071, seq), 0x5355_0002_0000_0003);
        assert_eq!(expected(3072, seq), 3072);
    }

    #[test]
    fn samples_distinguish_seeded_and_advanced_lane_boundaries() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        // Only the six endpoints are needed for a non-scanning sample.
        // Bring the revision to the same clock as the full seed.
        for seq in 1..=131 {
            let mut tx = db.begin();
            tx.put(c, b"clock", &db.unsigned(seq).unwrap()).unwrap();
            assert_eq!(tx.commit(), Ok(seq + 1));
        }
        let mut tx = db.begin();
        for (key, bits) in [
            (0u32, 9 << 32),
            (1023, (9 << 32) | 1023),
            (1024, 1024),
            (2047, 2047),
            (2048, 2048),
            (3071, 3071),
        ] {
            tx.put(c, &key.to_be_bytes(), &db.unsigned(bits).unwrap())
                .unwrap();
        }
        assert_eq!(tx.commit(), Ok(133));
        let value = db.unsigned(0x5355_0001_0000_0001).unwrap();
        let mut update = db.begin();
        for key in [1024u32, 2047] {
            update.put(c, &key.to_be_bytes(), &value).unwrap();
        }
        assert_eq!(update.commit(), Ok(134));
        let [revision, _, a, b, c0] = snapshot_sample(&db, c, Instant::now(), |_| false);
        assert_eq!([revision, a, b, c0], [134, 0, 1, 0]);
    }
}

// Replay sample production separately from the profile controller. The
// controller still creates, copies, compacts and reopens real private stores.
#[cfg(test)]
use replay::{emit, emitln, lane, observed, pause, sample, sim_cycle, tiny};

#[cfg(test)]
mod replay {
    use super::*;
    use std::cell::{Cell, RefCell};
    thread_local! {
        static REPORT:RefCell<String>=const{RefCell::new(String::new())};
        static SEQUENCE:RefCell<Option<std::collections::VecDeque<u64>>>=const{RefCell::new(None)};
        static SLEEPS:Cell<u32>=const{Cell::new(0)};
    }
    pub(super) fn append(row: String) {
        REPORT.with_borrow_mut(|s| s.push_str(&row));
    }
    macro_rules! emit { ($($arg:tt)*)=>{ replay::append(format!($($arg)*)) } }
    macro_rules! emitln { ($($arg:tt)*)=>{{ emit!($($arg)*);replay::append("\n".into()); }} }
    pub(super) use {emit, emitln};
    pub(super) fn observed(profile: &str) {
        append(profile.into());
    }
    pub(super) fn tiny(db: &Database) {
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"round", &db.unsigned(0).unwrap()).unwrap();
        assert_eq!(tx.commit(), Ok(2));
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
    }
    pub(super) fn sample(db: &Database, expected: u64) -> u64 {
        let read = |snapshot: Snapshot<'_>| {
            snapshot
                .get(db.collection_id(1), b"round")
                .unwrap()
                .unwrap()
                .as_u64()
                .unwrap()
        };
        assert_eq!(read(db.retained_snapshot(1).unwrap()), 0);
        let actual = read(db.snapshot());
        assert_eq!(actual, expected);
        actual
    }
    pub(super) fn sim_cycle<const N: usize>(
        db: &Database,
        cycle: u64,
        period: Option<u64>,
        _: impl Fn(&Database, CollectionId, &Start, u64, u64) -> Vec<[u64; N]> + Sync,
    ) -> Samples<N> {
        let mut tx = db.begin();
        tx.put(
            db.collection_id(1),
            b"round",
            &db.unsigned(cycle * 16).unwrap(),
        )
        .unwrap();
        assert_eq!(tx.commit(), Ok(cycle + 3));
        Samples {
            writers: vec![vec![[cycle + 3, period.unwrap_or(0), 2, 3]]],
            readers: vec![vec![[1; N]]],
        }
    }
    pub(super) fn lane(
        db: &Database,
        c: CollectionId,
        start: Instant,
        scan: impl FnOnce(u64) -> bool,
    ) -> [u64; 5] {
        SEQUENCE.with_borrow_mut(|rows| match rows {
            Some(rows) => {
                assert!(!rows.is_empty());
                [rows.pop_front().unwrap(), 0, 0, 0, 0]
            }
            None => snapshot_sample(db, c, start, scan),
        })
    }
    pub(super) fn pause(delay: Duration) {
        assert_eq!(delay, Duration::from_micros(500));
        SLEEPS.set(SLEEPS.get() + 1);
    }
    mod tests_local {
        use super::*;
        #[test]
        fn offline_completion_waits_only_for_nonterminal_samples() {
            let db = Database::new().unwrap();
            let c = db.create_collection().unwrap();
            let start = Start {
                barrier: Barrier::new(1),
                clock: OnceLock::new(),
            };
            SEQUENCE.set(Some([133, 133, 135, 136].into()));
            let rows = completion_paced(&db, c, &start, 133, 136);
            assert_eq!(
                rows.iter().map(|r| r[0]).collect::<Vec<_>>(),
                [133, 133, 135, 136]
            );
            assert_eq!(SLEEPS.take(), 2);
            assert!(SEQUENCE.take().unwrap().is_empty());
        }
        #[test]
        fn offline_profile_carries_explicit_periods_counts_and_writer_columns() {
            let tmp = crate::tests_local::Scratch::new("sustained-report");
            for (name, read, write, count) in [
                ("paced", Some(500), Some(1200), Some(9)),
                ("unpaced", Some(250), None, None),
                ("completion", None, None, None),
            ] {
                let dir = tmp.0.join(name);
                run(&dir, read, write, count);
                let text = REPORT.take();
                let mut rows = text.lines();
                let seed = rows.next().unwrap();
                assert_eq!(seed.contains("\"arrival_period_us\":"), read.is_some());
                assert_eq!(seed.contains("\"writer_period_us\":"), write.is_some());
                assert_eq!(seed.contains("\"cycles\":"), count.is_some());
                if let Some(p) = read {
                    assert!(seed.contains(&format!("\"arrival_period_us\":{p},\"arrivals_per_lane\":{},\"acquisition_origin\":\"request_start\"",768000/p)));
                }
                if write.is_some() {
                    assert!(seed.ends_with(
                        "\"writer_period_us\":1200,\"writes_per_lane\":16,\"cycles\":9}"
                    ));
                }
                for cycle in 1..=count.unwrap_or(8) {
                    let row = rows.next().unwrap();
                    assert!(row.starts_with(&format!("{{\"phase\":\"sustained_cycle\",\"cycle\":{cycle},\"revision\":{},\"digest\":{},",cycle+3,cycle*16)));
                    let cols = if write.is_some() { "1200, 2, 3" } else { "3" };
                    assert!(row.contains(&format!("\"writers\":[[[{}, {cols}]]]", cycle + 3)));
                }
                assert_eq!(
                    rows.next(),
                    Some(if read.is_some() {
                        "breadth-arrivals"
                    } else {
                        "breadth-sustained"
                    })
                );
                assert_eq!(rows.next(), None);
                let reopened =
                    Database::open_file(dir.join("sustained.wdb"), limits(CORE)).unwrap();
                assert_eq!(reopened.snapshot().revision(), count.unwrap_or(8) + 3);
                assert_eq!(reopened.retained_ids().unwrap(), [1]);
            }
        }
        #[test]
        fn offline_profile_refuses_a_short_requested_campaign_before_writing() {
            let tmp = crate::tests_local::Scratch::new("sustained-invalid");
            let dir = tmp.0.join("invalid");
            let failure = std::panic::catch_unwind(|| run(&dir, Some(500), Some(1200), Some(1)));
            assert!(failure.is_err());
            assert!(!dir.exists());
            assert!(REPORT.take().is_empty());
        }
    }
}

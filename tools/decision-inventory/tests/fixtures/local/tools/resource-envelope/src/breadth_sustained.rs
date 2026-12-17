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

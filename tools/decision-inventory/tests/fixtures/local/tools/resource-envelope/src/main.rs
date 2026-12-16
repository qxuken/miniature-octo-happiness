#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn digest_hashes_every_byte_in_current_then_retained_key_order() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        assert_eq!(digest(&db, true, 0), 0xcbf2_9ce4_8422_2325);
        for (key, bytes) in [(1u64, [1, 2, 3]), (2, [4, 5, 6])] {
            let mut tx = db.begin();
            tx.put(c, &key.to_le_bytes(), &db.bytes(&bytes).unwrap())
                .unwrap();
            assert_eq!(tx.commit(), Ok(2 * key));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(key));
        }
        // FNV-1a over 123456, 123, 123456 (individual bytes, not ASCII).
        assert_eq!(digest(&db, true, 2), 0x4463_1225_2175_c551);
    }

    #[test]
    fn nested_root_is_the_same_with_or_without_catalog_enumeration() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        for epoch in 1..=64 {
            let mut tx = db.begin();
            tx.put(c, b"nested", &nested(&db, epoch)).unwrap();
            assert_eq!(tx.commit(), Ok(2 * epoch));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(epoch));
        }
        verify_nested(&db, true, 129);
        verify_nested_known(&db, true, 129, false);
        // FNV-1a over the 8192-byte leaves for epochs 64, 1 and 2.
        assert_eq!(digest(&db, false, 2), 0xbfe5_eafe_8928_ac56);
        for id in 1..=64 {
            db.release_retained(id).unwrap();
        }
        verify_nested(&db, false, 193);
        assert_eq!(digest(&db, false, 0), 0x4ac4_1cf4_c011_c6f5);
    }

    #[test]
    fn unexpected_bookmark_fails_catalog_enumeration() {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"nested", &nested(&db, 64)).unwrap();
        assert_eq!(tx.commit(), Ok(2));
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            verify_nested(&db, false, 3);
        }));
        assert!(failure.is_err(), "accepted an extra retained root");
        let panic = failure.unwrap_err();
        let message = panic.downcast_ref::<String>().unwrap();
        assert!(message.contains("left: [1]") && message.contains("right: []"));
    }
}

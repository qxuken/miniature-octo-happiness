#[cfg(test)]
mod tests_local {
    use super::*;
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
        assert_eq!(verify(&db, 180, 0, false, true), expected);
        writers(&db);
        assert_eq!(probe(&db).commit(), Ok(213));
        expected[2] = 2_096_980_158_401_681_248;
        assert_eq!(verify(&db, 213, 4, true, false), expected);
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

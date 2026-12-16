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
        assert!(failure.is_err(), "accepted a stale sequence");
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
}

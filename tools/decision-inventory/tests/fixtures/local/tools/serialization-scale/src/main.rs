#[cfg(test)]
mod tests_local {
    use super::*;
    use std::{cell::RefCell, path::PathBuf};

    thread_local! {
        static INPUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    pub(super) fn fixture_args() -> impl Iterator<Item = String> {
        INPUT.take().into_iter()
    }

    thread_local! {
        static SCANS: RefCell<Vec<u64>> = const {RefCell::new(Vec::new())};
        static PAYLOADS: RefCell<Vec<u64>> = const {RefCell::new(Vec::new())};
    }

    thread_local! {
        static ABORT_FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        pub(super) static STOP_BEFORE_REOPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    pub(super) trait Submission {
        fn submit(&mut self) -> weekend_db::Result<u64>;
    }
    impl Submission for weekend_db::Transaction<'_> {
        fn submit(&mut self) -> weekend_db::Result<u64> {
            if ABORT_FIRST.take() {
                self.abort()?;
            }
            self.commit()
        }
    }

    // One fixture exercises the full-width limit and its verification, then
    // stops before the separate reopen/backup/restore/compact campaign. The
    // ordinary width and history fixtures still run all post-commit phases.
    macro_rules! resume {
        ($phase:literal, $operation:expr) => {{
            if tests_local::STOP_BEFORE_REOPEN.take() {
                return;
            }
            measured($phase, $operation)
        }};
    }
    pub(super) use resume;

    pub(super) trait RecordScan {
        fn rows(&self, id: weekend_db::CollectionId) -> weekend_db::Result<weekend_db::Rows>;
    }
    impl RecordScan for Snapshot<'_> {
        fn rows(&self, id: weekend_db::CollectionId) -> weekend_db::Result<weekend_db::Rows> {
            let rows = self.scan(id)?;
            SCANS.with_borrow_mut(|calls| calls.push(self.revision()));
            Ok(rows)
        }
    }

    pub(super) trait RecordValue {
        fn value(&self, bytes: &[u8]) -> weekend_db::Result<weekend_db::Value>;
    }
    impl RecordValue for Database {
        fn value(&self, bytes: &[u8]) -> weekend_db::Result<weekend_db::Value> {
            let result = self.bytes(bytes)?;
            PAYLOADS.with_borrow_mut(|calls| {
                calls.push(u64::from_be_bytes(bytes[..8].try_into().unwrap()))
            });
            Ok(result)
        }
    }

    #[cfg(unix)]
    #[test]
    fn distinct_limit_rechecks_all_seven_bookmarks_before_reopen() {
        let scratch = std::env::temp_dir().join(format!("scale-limit-{}", std::process::id()));
        fs::create_dir(&scratch).unwrap();
        let tmp = Scratch(scratch);
        let path = tmp.0.join("distinct");
        INPUT.set(vec![
            "scale".into(),
            "distinct".into(),
            "2048".into(),
            path.to_str().unwrap().into(),
        ]);
        STOP_BEFORE_REOPEN.set(true);
        super::main();
        assert!(!STOP_BEFORE_REOPEN.take());
        let mut scans = vec![];
        for epoch in (1..=7).chain([7]) {
            scans.push(2 * epoch + 1);
            scans.extend((1..=epoch).map(|id| 2 * id));
        }
        assert_eq!(SCANS.take(), scans);
        assert_eq!(PAYLOADS.take().len(), 8 * 2049);
        assert!(!path.join("backup.wdb").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_closed_transaction_is_not_reported_as_an_image_limit() {
        let scratch = std::env::temp_dir().join(format!("scale-closed-{}", std::process::id()));
        fs::create_dir(&scratch).unwrap();
        let tmp = Scratch(scratch);
        let path = tmp.0.join("closed");
        INPUT.set(vec![
            "scale".into(),
            "shared".into(),
            "128".into(),
            path.to_str().unwrap().into(),
        ]);
        ABORT_FIRST.set(true);
        let failure = std::panic::catch_unwind(super::main).err();
        assert_eq!(
            failure
                .as_ref()
                .and_then(|e| e.downcast_ref::<String>())
                .map(String::as_str),
            Some("unexpected commit error: Closed")
        );
        assert_eq!(PAYLOADS.take(), [1]);
        assert!(SCANS.take().is_empty());
        let current = Database::open_file(path.join("source.wdb"), limits()).unwrap();
        assert_eq!(current.snapshot().revision(), 1);
        assert!(current.retained_ids().unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn both_width_modes_check_every_epoch_and_copy() {
        let scratch = std::env::temp_dir().join(format!("scale-views-{}", std::process::id()));
        fs::create_dir(&scratch).unwrap();
        let tmp = Scratch(scratch);
        for (shape, count) in [("shared", 1), ("distinct", 129)] {
            let path = tmp.0.join(shape);
            INPUT.set(vec![
                "scale".into(),
                shape.into(),
                "128".into(),
                path.to_str().unwrap().into(),
            ]);
            super::main();
            // One epoch payload is created before the fan-out. The distinct
            // shape also creates one fresh value for every key.
            let expected = (1..=8)
                .flat_map(|epoch| std::iter::repeat_n(epoch, count))
                .collect::<Vec<_>>();
            assert_eq!(PAYLOADS.take(), expected);
            let mut scans = vec![];
            for epoch in 1..=8 {
                scans.push(2 * epoch + 1);
                scans.extend((1..=epoch).map(|id| 2 * id));
            }
            // Reopen, both copies, then the compacted database.
            for _ in 0..4 {
                scans.extend([17, 2, 4, 6, 8, 10, 12, 14, 16]);
            }
            assert_eq!(SCANS.take(), scans);
            for name in ["source.wdb", "backup.wdb", "restored.wdb"] {
                let db = Database::open_file(path.join(name), limits()).unwrap();
                assert_eq!(db.snapshot().count(db.collection_id(1)), Ok(128));
                assert_eq!(db.retained_ids().unwrap(), [1, 2, 3, 4, 5, 6, 7, 8]);
            }
        }
    }
    #[test]
    fn unknown_shape_is_refused_before_output_creation() {
        let path = std::env::temp_dir().join(format!("scale-bad-{}", std::process::id()));
        INPUT.set(vec![
            "scale".into(),
            "unknown".into(),
            "128".into(),
            path.to_str().unwrap().into(),
        ]);
        let rejected = std::panic::catch_unwind(super::main);
        assert!(!path.exists());
        assert_eq!(rejected.unwrap_err().downcast_ref::<&str>(), Some(&"shape"));
    }
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn current_and_every_retained_value_survive_all_copies() {
        let tmp =
            std::env::temp_dir().join(format!("wdb-trace-serialization-{}", std::process::id()));
        fs::create_dir(&tmp).unwrap();
        let tmp = Scratch(tmp);
        for shape in ["shared", "distinct"] {
            let path = tmp.0.join(shape);
            INPUT.set(vec![
                "scale".into(),
                shape.into(),
                "8".into(),
                path.to_str().unwrap().into(),
                "8".into(),
            ]);
            super::main();
            for name in ["source.wdb", "backup.wdb", "restored.wdb"] {
                let db = Database::open_file(path.join(name), limits()).unwrap();
                assert_eq!(db.snapshot().revision(), 17);
                assert_eq!(db.retained_ids().unwrap(), [1, 2, 3, 4, 5, 6, 7, 8]);
                for epoch in 1..=8u64 {
                    let snapshot = db.retained_snapshot(epoch).unwrap();
                    let records = snapshot.scan(db.collection_id(1)).unwrap();
                    assert_eq!(records.len(), 8);
                    for (index, (key, value)) in records.into_iter().enumerate() {
                        assert_eq!(&key[..], (index as u64).to_be_bytes().as_slice());
                        assert_eq!(&value.as_bytes().unwrap()[..8], &epoch.to_be_bytes());
                    }
                }
            }
        }
    }
}
use tests_local::{RecordScan, RecordValue, Submission, fixture_args, resume};

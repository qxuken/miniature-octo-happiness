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
use tests_local::fixture_args;

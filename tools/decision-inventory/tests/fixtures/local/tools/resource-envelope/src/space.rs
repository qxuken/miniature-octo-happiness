#[cfg(all(unix, test))]
mod tests_local {
    use super::*;
    use crate::tests_local::Scratch;

    #[test]
    fn only_compaction_selects_a_hidden_partial_file() {
        let scratch = Scratch::new("partials");
        let dir = &scratch.0;
        let hidden = dir.join(".wdb-compact-partial");
        fs::write(&hidden, b"partial").unwrap();
        fs::write(dir.join("source.wdb"), b"original").unwrap();
        fs::write(dir.join("wdb-compact-decoy"), b"other").unwrap();
        assert_eq!(partial(dir, "compact"), hidden);
        assert_eq!(partial(dir, "backup"), dir.join("failed-backup.wdb"));
        assert_eq!(partial(dir, "restore"), dir.join("failed-restore.wdb"));
    }

    #[test]
    fn backup_restore_and_compact_copy_only_the_named_source() {
        let scratch = Scratch::new("copies");
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        let backup = dir.join("backup.wdb");
        let restored = dir.join("restored.wdb");
        let db = Database::create_file(&source, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        for n in 1..=2 {
            let mut tx = db.begin();
            tx.put(c, b"key", &db.unsigned(n).unwrap()).unwrap();
            assert_eq!(tx.commit(), Ok(n * 2));
            assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(n));
        }
        drop(db);
        let original = fs::read(&source).unwrap();
        let saved = operation(dir, &source, "backup", &backup).unwrap();
        assert_eq!(fs::read(&source).unwrap(), original);
        assert_eq!(saved.before_bytes, original.len() as u64);
        let copied = operation(dir, &dir.join("absent"), "restore", &restored).unwrap();
        assert_eq!(copied.before_bytes, saved.after_bytes);
        verify_file_bytes(&restored, &backup);
        let compacted = operation(dir, &source, "compact", &source).unwrap();
        assert_eq!(compacted, saved);
        verify_file_bytes(&source, &backup);
        for path in [&source, &restored] {
            let db = Database::open_file(path, limits(CORE)).unwrap();
            assert_eq!(db.snapshot().revision(), 5);
            for id in 1..=2 {
                let view = db.retained_snapshot(id).unwrap();
                assert_eq!(
                    view.get(db.collection_id(1), b"key")
                        .unwrap()
                        .unwrap()
                        .as_u64(),
                    Ok(id)
                );
            }
        }
    }
}

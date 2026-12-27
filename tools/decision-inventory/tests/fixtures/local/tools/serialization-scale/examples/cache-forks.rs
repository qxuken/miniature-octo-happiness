// This fixture checks the publication shapes on a small image. The near-cap
// seed and the instrumented storage counters have separate native runs.
#[cfg(all(unix, test))]
use tests_local::{RecordCell, RecordRead, argv, has_probe, tiny};

#[cfg(all(unix, test))]
mod tests_local {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        ffi::OsString,
        fs,
        path::PathBuf,
    };

    thread_local! {
        static INPUT: RefCell<Vec<OsString>> = const { RefCell::new(Vec::new()) };
        static PROBE: Cell<bool> = const { Cell::new(false) };
    }

    // Independent read transcript. Forward the exact arguments and return
    // the unmodified result from the selected production database.
    #[derive(Debug, PartialEq)]
    enum Read {
        Key(u64, u64, u64),
        Child(usize),
    }
    thread_local! {static READS:RefCell<Vec<Read>> = const {RefCell::new(Vec::new())};}
    pub(super) trait RecordRead {
        fn see(&self, c: weekend_db::CollectionId, key: &[u8])
        -> weekend_db::Result<Option<Value>>;
    }
    impl RecordRead for Snapshot<'_> {
        fn see(
            &self,
            c: weekend_db::CollectionId,
            key: &[u8],
        ) -> weekend_db::Result<Option<Value>> {
            let value = self.get(c, key)?;
            let key = u64::from_be_bytes(key.try_into().unwrap());
            READS.with_borrow_mut(|r| r.push(Read::Key(self.revision(), c.as_u64(), key)));
            Ok(value)
        }
    }
    pub(super) trait RecordCell {
        fn get_item(&self, index: usize) -> weekend_db::Result<Value>;
    }
    impl RecordCell for Value {
        fn get_item(&self, index: usize) -> weekend_db::Result<Value> {
            let value = self.list_get(index)?;
            READS.with_borrow_mut(|r| r.push(Read::Child(index)));
            Ok(value)
        }
    }
    fn expect_reads(mode: Option<Publication>) {
        let revisions: &[u64] = match mode {
            None => &[9, 5, 7],
            Some(Publication::Metadata) => &[10, 5, 7, 9],
            _ => &[10, 5, 7],
        };
        let mut expected = Vec::new();
        for &rev in revisions {
            for key in [0, 1, 2] {
                expected.extend([Read::Key(rev, 2, key), Read::Child(0), Read::Child(1)]);
            }
            if rev == 10 && revisions.len() == 3 {
                expected.extend([Read::Key(rev, 2, 3), Read::Child(0), Read::Child(1)]);
            }
        }
        for key in 0..9 {
            expected.extend(revisions.iter().map(|&rev| Read::Key(rev, 1, key)));
        }
        assert_eq!(READS.take(), expected);
    }

    pub(super) fn argv() -> impl Iterator<Item = OsString> {
        INPUT.take().into_iter()
    }
    pub(super) fn has_probe() -> bool {
        PROBE.get()
    }

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn invoke(file: &Path, words: &[&str]) {
        let mut args = vec!["cache-forks".into()];
        args.extend(words.iter().map(OsString::from));
        args.push(file.as_os_str().to_owned());
        INPUT.set(args);
        main()
    }
    pub(super) fn tiny(file: &Path, shared: bool) {
        let db = Database::create_file(file, limits()).unwrap();
        let bulk = db.create_collection().unwrap();
        let history = db.create_collection().unwrap();
        for chunk in (0..BULK).collect::<Vec<_>>().chunks(BATCH) {
            let mut tx = db.begin();
            for &key in chunk {
                let bytes = db.bytes(&payload(100 + key, BULK_BYTES)).unwrap();
                tx.put(bulk, &key.to_be_bytes(), &bytes).unwrap();
            }
            tx.commit().unwrap();
        }
        for epoch in 1..=EPOCHS {
            let mut tx = db.begin();
            let common = cell(&db, epoch);
            for k in 0..WIDTH {
                let value = if shared {
                    common.clone()
                } else {
                    cell(&db, epoch)
                };
                tx.put(history, &k.to_be_bytes(), &value).unwrap();
            }
            tx.commit().unwrap();
            if epoch < EPOCHS {
                assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(epoch));
            }
        }
        verify(&db, None);
    }

    #[test]
    fn metadata_reuse_and_new_cells_preserve_each_retained_root() {
        let dir = std::env::temp_dir().join(format!("cache-forks-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let scratch = Scratch(dir);
        assert_eq!((BULK, BATCH, EPOCHS, WIDTH), (9, 8, 3, 3));
        for (shape, shared) in [("independent", false), ("shared", true)] {
            assert_eq!(shared_shape(shape.as_ref()), shared);
            for (publication, name) in [
                (Publication::Metadata, "metadata"),
                (Publication::NewValue, "new-value"),
                (Publication::ReuseValue, "reuse-value"),
            ] {
                assert_eq!(Publication::parse(name), publication);
                assert_eq!(publication.name(), name);
                let file = scratch.0.join(format!("{name}-{shape}"));
                invoke(&file, &["seed", shape]);
                expect_reads(None);
                invoke(&file, &["measure", shape, name]);
                expect_reads(Some(publication));
                invoke(&file, &["verify", name]);
                expect_reads(Some(publication));
                let db = Database::open_file(&file, limits()).unwrap();
                let history = db.collection_id(2);
                let metadata = publication == Publication::Metadata;
                assert_eq!(db.snapshot().revision(), 10);
                assert_eq!(
                    db.snapshot().count(history),
                    Ok(if metadata { 3 } else { 4 })
                );
                let ids = db.retained_ids().unwrap();
                assert_eq!(ids, if metadata { vec![1, 2, 3] } else { vec![1, 2] });
                for id in ids {
                    let snapshot = db.retained_snapshot(id).unwrap();
                    assert_eq!(snapshot.count(history), Ok(3));
                    assert_eq!(snapshot.revision(), 3 + 2 * id);
                    let value = snapshot
                        .get(history, &1_u64.to_be_bytes())
                        .unwrap()
                        .unwrap();
                    for i in 0..2 {
                        let node = value.list_get(i).unwrap();
                        assert_eq!(&node.as_bytes().unwrap()[..8], &id.to_le_bytes());
                    }
                }
            }
        }
    }

    #[test]
    fn known_probe_vectors_distinguish_clone_and_rebuild() {
        // 9 bulk entries and 3 epochs, each containing one shared or
        // three independent two-node cells. No actual storage probe here.
        assert_counters(false, Publication::Metadata, [0; 6], [0; 6]);
        PROBE.set(true);
        for (shared, values, buckets) in [(true, 15, 32), (false, 27, 64)] {
            let opened = [values, 3, 0, 0, 0, 0];
            assert_counters(shared, Publication::Metadata, opened, opened);
            assert_counters(
                shared,
                Publication::ReuseValue,
                opened,
                [values, 3, 0, 0, 3, 3],
            );
            assert_counters(
                shared,
                Publication::NewValue,
                opened,
                [values, 3, values, buckets, 3, 3],
            );
        }
    }

    #[test]
    fn unrecognized_shape_must_not_select_a_seed_layout() {
        assert!(std::panic::catch_unwind(|| shared_shape("same".as_ref())).is_err());
    }

    // Supply a valid operand for each position so that a misspelled command
    // can't be rejected just because its input file or shape was invalid.
    fn reject(file: &Path, words: &[&str]) {
        let result = std::panic::catch_unwind(|| invoke(file, words));
        assert!(result.is_err());
        let error = result.unwrap_err();
        let text = error
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| error.downcast_ref::<String>().map(String::as_str))
            .unwrap();
        assert!(text.starts_with("expected seed "));
    }

    fn scratch(label: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("cache-{label}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Scratch(dir)
    }

    #[test]
    fn malformed_seed_cannot_create_a_file() {
        let dir = scratch("bad-seed");
        let file = dir.0.join("none");
        reject(&file, &["bad", "shared"]);
        assert!(!file.exists());
    }

    #[test]
    fn malformed_measure_cannot_publish_to_a_valid_seed() {
        let dir = scratch("bad-measure");
        let file = dir.0.join("seed");
        tiny(&file, true);
        let before = fs::read(&file).unwrap();
        reject(&file, &["bad", "shared", "metadata"]);
        assert_eq!(fs::read(&file).unwrap(), before);
    }

    #[test]
    fn malformed_verify_cannot_read_a_valid_publication() {
        let dir = scratch("bad-verify");
        let file = dir.0.join("metadata");
        tiny(&file, true);
        expect_reads(None);
        measure(&file, true, Publication::Metadata);
        expect_reads(Some(Publication::Metadata));
        reject(&file, &["bad", "metadata"]);
        assert!(READS.take().is_empty());
    }

    #[test]
    fn unknown_names_and_bad_commands_reject_without_creating_a_file() {
        assert!(std::panic::catch_unwind(|| Publication::parse("copy")).is_err());

        let scratch = scratch("cli");
        let file = scratch.0.join("none");
        for words in [
            &["bad", "shared"][..],
            &["bad", "shared", "metadata"],
            &["bad", "metadata"],
        ] {
            reject(&file, words);
            assert!(!file.exists());
        }
    }
}

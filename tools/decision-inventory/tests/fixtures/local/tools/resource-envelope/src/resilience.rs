#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn first_failure_separates_visible_and_durable_revisions() {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on(disk.clone(), *b"replay-recovery!", limits(CORE)).unwrap();
        for _ in 0..3 {
            db.create_collection().unwrap();
        }
        // Reach the same publication clock with just one changing key.
        let c = db.collection_id(3);
        for revision in 4..=FINAL {
            let mut tx = db.begin();
            tx.put(c, b"clock", &db.unsigned(revision).unwrap())
                .unwrap();
            assert_eq!(tx.commit(), Ok(revision));
        }
        drop(db);
        let image = disk.durable_image().unwrap();
        let db = Database::open_on(disk.clone(), limits(CORE)).unwrap();
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(probe(&db).commit(), Ok(FINAL + 1));
        let syncs: Vec<_> = disk
            .trace()
            .unwrap()
            .iter()
            .enumerate()
            .filter_map(|(index, event)| (event.kind == IoKind::Sync).then_some(index))
            .collect();
        assert_eq!(syncs.len(), 3);
        drop(db);

        let mut images = Vec::new();
        for (initial, visible, durable) in [
            (0, false, false),
            (1, false, false),
            (2, true, false),
            (3, true, true),
            (4, true, true),
            (5, true, true),
        ] {
            let interrupted = first(&image, initial, &syncs);
            let durable_image = interrupted.durable_image().unwrap();
            let persisted = SimulatedDisk::from_image(&durable_image).unwrap();
            images.push(durable_image);
            for (candidate, updated) in [(interrupted, visible), (persisted, durable)] {
                let reopened = Database::open_on(candidate, limits(CORE)).unwrap();
                let view = reopened.snapshot();
                assert_eq!(view.revision(), FINAL + u64::from(updated));
                let record = view.get(reopened.collection_id(3), &[0]).unwrap();
                assert_eq!(
                    record.map(|r| r.map_get(b"seq").unwrap().unwrap().as_u64().unwrap()),
                    updated.then_some(5)
                );
            }
        }
        // The first barrier persists only the append. The second publishes
        // the slot. The third adds the witness without advancing revision.
        assert!(images[0] == image);
        assert!(images[1].len() > image.len());
        assert!(images[1] == images[2]);
        assert!(images[2] != images[3]);
        assert!(images[3] == images[4]);
        assert!(images[4] != images[5]);
    }

    #[test]
    fn namespace_control_preserves_the_current_root_and_failure_does_not_create_it() {
        let scratch = crate::tests_local::Scratch::new("namespace");
        let image = scratch.0.join("namespace.wdb");
        namespace_child(&image, false);
        assert!(!image.exists());
        let db = Database::create_file(&image, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        for value in 1..=3 {
            let mut tx = db.begin();
            tx.put(c, b"root", &db.unsigned(value).unwrap()).unwrap();
            assert_eq!(tx.commit(), Ok(value + 1));
        }
        drop(db);
        let before = fs::metadata(&image).unwrap().len();
        namespace_child(&image, true);
        assert!(fs::metadata(&image).unwrap().len() < before);
        let db = Database::open_file(&image, limits(CORE)).unwrap();
        assert_eq!(db.snapshot().revision(), 4);
        assert_eq!(
            db.snapshot()
                .get(db.collection_id(1), b"root")
                .unwrap()
                .unwrap()
                .as_u64(),
            Ok(3)
        );
    }
}

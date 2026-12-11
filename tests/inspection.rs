use weekend_db::{
    Database, Error, Limits,
    storage::{self, Crash, Fault, IoKind, SimulatedDisk},
};

fn fixture() -> Vec<u8> {
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on(disk.clone(), [7; 16], Limits::default()).unwrap();
    let c = db.create_collection().unwrap();
    let mut tx = db.begin();
    tx.put(c, b"a", &db.integer(1).unwrap()).unwrap();
    tx.commit().unwrap();
    db.retain_snapshot(&db.snapshot()).unwrap();
    let mut tx = db.begin();
    tx.put(c, b"a", &db.integer(2).unwrap()).unwrap();
    tx.commit().unwrap();
    disk.durable_image().unwrap()
}
fn unchanged(disk: &SimulatedDisk, original: &[u8]) {
    assert_eq!(disk.durable_image().unwrap(), original);
    assert!(
        disk.trace()
            .unwrap()
            .iter()
            .all(|e| !matches!(e.kind, IoKind::Write | IoKind::Sync))
    );
}
fn verify_rows(disk: SimulatedDisk) {
    let db = Database::open_on(disk, Limits::default()).unwrap();
    let c = db.collection_id(1);
    assert_eq!(db.snapshot().revision(), 4);
    assert_eq!(db.snapshot().get(c, b"a").unwrap().unwrap().as_i64(), Ok(2));
    let old = db.retained_snapshot(1).unwrap();
    assert_eq!(old.revision(), 2);
    assert_eq!(old.get(c, b"a").unwrap().unwrap().as_i64(), Ok(1));
    assert_eq!(db.retain_snapshot(&old), Ok(2));
}
#[test]
fn inspection_verifies_all_roots_without_stabilizing_or_writing() {
    let original = fixture();
    for witness in [true, false] {
        let mut image = original.clone();
        if !witness {
            image[3 * storage::REGION..4 * storage::REGION].fill(0);
        }
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let info = storage::inspect_on(disk.clone(), Limits::default()).unwrap();
        assert_eq!(info.identity, [7; 16]);
        assert_eq!((info.revision, info.data_revision), (4, 4));
        assert_eq!(info.witnessed, witness);
        assert_eq!(info.retained.len(), 1);
        assert_eq!((info.retained[0].id, info.retained[0].revision), (1, 2));
        unchanged(&disk, &image);
        disk.crash(Crash::DropAll).unwrap();
        assert_eq!(storage::inspect_on(disk, Limits::default()).unwrap(), info);
    }
    let mut damaged = original;
    damaged[0] ^= 1;
    let disk = SimulatedDisk::from_image(&damaged).unwrap();
    assert_eq!(
        storage::inspect_on(disk.clone(), Limits::default()),
        Err(Error::UnsupportedFormat)
    );
    unchanged(&disk, &damaged);
}
#[test]
fn backup_preserves_history_and_rejects_busy_or_nonempty_stores() {
    let image = fixture();
    let source = SimulatedDisk::from_image(&image).unwrap();
    let target = SimulatedDisk::new().unwrap();
    storage::backup_on(source.clone(), target.clone(), Limits::default()).unwrap();
    unchanged(&source, &image);
    target.crash(Crash::DropAll).unwrap();
    let info = storage::inspect_on(target.clone(), Limits::default()).unwrap();
    assert_eq!(info.identity, [7; 16]);
    verify_rows(target);
    let existing = SimulatedDisk::from_image(&image).unwrap();
    assert_eq!(
        storage::backup_on(source.clone(), existing.clone(), Limits::default()),
        Err(Error::Invalid)
    );
    unchanged(&existing, &image);
    let db = Database::open_on(source.clone(), Limits::default()).unwrap();
    assert_eq!(
        storage::inspect_on(source.clone(), Limits::default()),
        Err(Error::Busy)
    );
    assert_eq!(
        storage::backup_on(source, SimulatedDisk::new().unwrap(), Limits::default()),
        Err(Error::Busy)
    );
    drop(db);
}
#[test]
fn backup_faults_preserve_source_and_never_report_partial_success() {
    let image = fixture();
    let clean = SimulatedDisk::new().unwrap();
    storage::backup_on(
        SimulatedDisk::from_image(&image).unwrap(),
        clean.clone(),
        Limits::default(),
    )
    .unwrap();
    let steps = clean.trace().unwrap().len();
    for step in 0..steps {
        let source = SimulatedDisk::from_image(&image).unwrap();
        let target = SimulatedDisk::new().unwrap();
        target.arm(step, Fault::Error);
        assert!(
            storage::backup_on(source.clone(), target.clone(), Limits::default()).is_err(),
            "step {step}"
        );
        unchanged(&source, &image);
        target.clear_fault();
        target.crash(Crash::DropAll).unwrap();
        if storage::inspect_on(target.clone(), Limits::default()).is_ok() {
            verify_rows(target);
        }
        assert_eq!(
            storage::inspect_on(source, Limits::default())
                .unwrap()
                .revision,
            4
        );
    }
}

#[test]
fn inspection_and_backup_source_read_faults_release_lease_without_writes() {
    let image = fixture();
    let clean = SimulatedDisk::from_image(&image).unwrap();
    storage::inspect_on(clean.clone(), Limits::default()).unwrap();
    for step in 0..clean.trace().unwrap().len() {
        let source = SimulatedDisk::from_image(&image).unwrap();
        source.arm(step, Fault::Error);
        assert_eq!(
            storage::inspect_on(source.clone(), Limits::default()),
            Err(Error::Io)
        );
        unchanged(&source, &image);
        source.clear_fault();
        assert_eq!(
            storage::inspect_on(source.clone(), Limits::default())
                .unwrap()
                .revision,
            4
        );
        source.arm(step, Fault::Error);
        let target = SimulatedDisk::new().unwrap();
        assert_eq!(
            storage::backup_on(source.clone(), target.clone(), Limits::default()),
            Err(Error::Io)
        );
        unchanged(&source, &image);
        assert!(target.durable_image().unwrap().is_empty());
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn native_backup_restore_and_check_run_in_independent_processes() {
    use std::{fs, process::Command};
    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let path = std::env::temp_dir().join(format!("weekend-inspection-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let directory = Directory(path);
    let source = directory.0.join("source.wdb");
    let backup = directory.0.join("backup.wdb");
    let restored = directory.0.join("restored.wdb");
    let image = fixture();
    fs::write(&source, &image).unwrap();
    let info = storage::inspect_file_with_options(&source, Limits::default().into()).unwrap();
    assert_eq!(info.revision, 4);
    assert_eq!(info.retained[0].revision, 2);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&source, fs::Permissions::from_mode(0o400)).unwrap();
    }
    for (command, args) in [
        ("check", vec![&source]),
        ("backup", vec![&source, &backup]),
        ("restore", vec![&backup, &restored]),
        ("check", vec![&restored]),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_weekend-admin"))
            .arg(command)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert_eq!(fs::read(&source).unwrap(), image);
    assert_eq!(
        storage::backup_file(&source, &backup, Limits::default()),
        Err(Error::AlreadyExists)
    );
    let db = Database::open_file(&restored, Limits::default()).unwrap();
    let c = db.collection_id(1);
    assert_eq!(db.snapshot().get(c, b"a").unwrap().unwrap().as_i64(), Ok(2));
    assert_eq!(
        db.retained_snapshot(1)
            .unwrap()
            .get(c, b"a")
            .unwrap()
            .unwrap()
            .as_i64(),
        Ok(1)
    );
    assert_eq!(
        storage::inspect_file(&restored, Limits::default()),
        Err(Error::Busy)
    );
    let absent = directory.0.join("must-not-exist.wdb");
    let limits = Limits::default();
    let format = storage::FileFormat::Packed;
    assert_eq!(storage::inspect_file(&absent, limits), Err(Error::NotFound));
    assert_eq!(
        storage::backup_file(&restored, &absent, limits),
        Err(Error::Busy)
    );
    assert_eq!(
        storage::migrate_file_to(&restored, &absent, format, limits),
        Err(Error::Busy)
    );
    assert!(!absent.exists());
    drop(db);

    let broken = directory.0.join("broken.wdb");
    let mut damaged = image.clone();
    damaged[0] ^= 1;
    fs::write(&broken, &damaged).unwrap();
    assert_eq!(
        storage::restore_file(&broken, &absent, limits),
        Err(Error::UnsupportedFormat)
    );
    assert_eq!(
        storage::migrate_file_to(&broken, &absent, format, limits),
        Err(Error::UnsupportedFormat)
    );
    assert!(!absent.exists());
    assert_eq!(fs::read(&broken).unwrap(), damaged);

    let before = fs::read(&backup).unwrap();
    assert_eq!(
        storage::migrate_file_to(&source, &backup, format, limits),
        Err(Error::AlreadyExists)
    );
    assert_eq!(fs::read(&backup).unwrap(), before);
    storage::migrate_file_to(&source, &absent, format, limits).unwrap();
    let migrated = storage::inspect_file(&absent, limits).unwrap();
    assert_eq!(migrated.identity, info.identity);
    assert_eq!(migrated.revision, info.revision);
    assert_eq!(migrated.retained, info.retained);
    assert_eq!(fs::read(&source).unwrap(), image);
}

#[test]
fn backup_verification_read_failure_returns_no_receipt_for_a_durable_copy() {
    let image = fixture();
    let source = SimulatedDisk::from_image(&image).unwrap();
    let clean = SimulatedDisk::new().unwrap();
    let expected = storage::backup_on(source.clone(), clean.clone(), Limits::default()).unwrap();
    let trace = clean.trace().unwrap();
    let last_sync = trace
        .iter()
        .rposition(|event| event.kind == IoKind::Sync)
        .unwrap();
    let verify_read = trace
        .iter()
        .enumerate()
        .skip(last_sync + 1)
        .find(|(_, event)| event.kind == IoKind::Read && event.offset == 0)
        .map(|(step, _)| step)
        .unwrap();

    let target = SimulatedDisk::new().unwrap();
    target.arm(verify_read, Fault::Error);
    assert_eq!(
        storage::backup_on(source.clone(), target.clone(), Limits::default()),
        Err(Error::Io)
    );
    assert_eq!(target.trace().unwrap(), trace[..=verify_read]);
    unchanged(&source, &image);
    target.clear_fault();
    target.crash(Crash::DropAll).unwrap();
    assert_eq!(
        target.durable_image().unwrap(),
        clean.durable_image().unwrap()
    );
    verify_rows(target);

    let retry = SimulatedDisk::new().unwrap();
    assert_eq!(
        storage::backup_on(source.clone(), retry.clone(), Limits::default()),
        Ok(expected)
    );
    verify_rows(retry);
    unchanged(&source, &image);
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn native_maintenance_validates_limits_before_accessing_missing_source() {
    let directory =
        std::env::temp_dir().join(format!("weekend-inspection-limits-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let source = directory.join("missing");
    let destination = directory.join("output");
    let invalid = Limits {
        max_depth: 0,
        ..Limits::default()
    };
    for (limits, expected) in [
        (invalid, Error::Invalid),
        (Limits::default(), Error::NotFound),
    ] {
        assert_eq!(
            storage::inspect_file_with_options(&source, limits.into()).err(),
            Some(expected)
        );
        assert_eq!(
            storage::backup_file(&source, &destination, limits).err(),
            Some(expected)
        );
        assert_eq!(
            storage::migrate_file_to(&source, &destination, storage::FileFormat::Packed, limits)
                .err(),
            Some(expected)
        );
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 0);
    }
    std::fs::remove_dir(directory).unwrap();
}

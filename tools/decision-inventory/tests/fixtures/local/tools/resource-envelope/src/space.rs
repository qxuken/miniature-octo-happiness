#[cfg(all(unix, test))]
::std::thread_local! {
    static IN_PLACE: ::std::cell::Cell<bool> = const { ::std::cell::Cell::new(true) };
}

#[cfg(all(unix, test))]
fn host_os() -> bool {
    IN_PLACE.get()
}

#[cfg(all(unix, test))]
fn remove_owned(path: PathBuf) -> ::std::io::Result<()> {
    assert!(path.is_file());
    fs::remove_file(path)
}

#[cfg(all(unix, test))]
mod tests_local {
    use super::*;
    use crate::tests_local::Scratch;

    #[test]
    fn offline_device_quota_probe_sets_the_owner_and_creates_only_the_probe() {
        let scratch = Scratch::new("owner-probe");
        let dir = &scratch.0;
        let probe = dir.join("probe");
        IN_PLACE.set(false);
        super::std::env::KIND.set(Some("ntfs-quota"));
        run(dir, &probe, "space-quota-probe", &["probe".into()]);
        super::std::env::KIND.set(None);
        IN_PLACE.set(true);
        assert_eq!(quota_token::attempts(), 1);
        assert_eq!(fs::read(&probe).unwrap(), b"");
        assert_eq!(names(dir), [probe].into());
    }

    #[test]
    fn offline_device_copy_receipts_distinguish_quota_from_disk_full() {
        use super::storage::Outcome::Partial;
        IN_PLACE.set(false);
        for (kind, category, raw, owners) in [
            ("ntfs-quota", NativeIoCategory::Quota, 1295, 1),
            ("ntfs-enospc", NativeIoCategory::DiskFull, 112, 0),
        ] {
            failure(
                kind,
                "backup",
                Error::Io,
                (NativeIoOperation::Write, category, raw),
                Partial(1_048_576),
            );
            assert_eq!(quota_token::attempts(), owners);
        }
        IN_PLACE.set(true);
    }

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
    fn copy_only_host_preserves_the_seed_and_reopens_the_retained_value() {
        let scratch = Scratch::new("copy-only");
        let dir = &scratch.0;
        let (source, backup) = pair(&scratch);
        let original = fs::read(&source).unwrap();
        for in_place in [false, true] {
            IN_PLACE.set(in_place);
            assert!(!replaces_source("restore"));
            assert_eq!(replaces_source("compact"), in_place);
        }
        let copy = dir.join("failed-compact.wdb");
        let stats = compact_copy(&source, &copy).unwrap();
        assert_eq!(stats.before_bytes, original.len() as u64);
        assert_eq!(stats.after_bytes, backup.len() as u64);
        assert_eq!(fs::read(&copy).unwrap(), backup);
        assert_eq!(fs::read(&source).unwrap(), original);
        let db = Database::open_file(&copy, limits(COPY)).unwrap();
        assert_eq!(db.snapshot().revision(), 6);
        assert_eq!(
            db.retained_snapshot(1)
                .unwrap()
                .get(db.collection_id(1), b"clock")
                .unwrap()
                .unwrap()
                .as_u64(),
            Ok(1)
        );
    }

    #[test]
    fn backup_and_restore_choose_different_generations() {
        let scratch = Scratch::new("generations");
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        for (path, n) in [(&source, 1), (&dir.join("backup.wdb"), 2)] {
            let db = Database::create_file(path, limits(CORE)).unwrap();
            let c = db.create_collection().unwrap();
            let mut tx = db.begin();
            tx.put(c, b"key", &db.unsigned(n).unwrap()).unwrap();
            tx.commit().unwrap();
        }
        for (op, n) in [("backup", 1), ("restore", 2)] {
            let destination = dir.join(format!("new-{op}.wdb"));
            assert!(operation(dir, &source, op, &destination).is_ok());
            assert!(destination.is_file());
            let copy = Database::open_file(&destination, limits(CORE)).unwrap();
            assert_eq!(
                copy.snapshot()
                    .get(copy.collection_id(1), b"key")
                    .unwrap()
                    .unwrap()
                    .as_u64(),
                Ok(n)
            );
        }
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
    fn full_pair(scratch: &Scratch) -> PathBuf {
        let source = scratch.0.join("source.wdb");
        let db = Database::create_file(&source, limits(CORE)).unwrap();
        crate::tests_local::prepare(&db);
        crate::tests_local::writers(&db);
        assert_eq!(db.snapshot().revision(), 212);
        assert_eq!(db.retained_ids().unwrap(), (1..=64).collect::<Vec<_>>());
        drop(db);
        let backup = scratch.0.join("backup.wdb");
        let stats = storage::backup_file(&source, &backup, limits(COPY)).unwrap();
        assert_eq!(stats.before_bytes, 66_154_496);
        assert_eq!(stats.after_bytes, 63_074_304);
        source
    }

    #[test]
    fn full_publication_keeps_the_first_and_last_retained_roots() {
        let scratch = Scratch::new("space-publication");
        let source = full_pair(&scratch);
        super::std::env::KIND.set(Some("inode-enospc"));
        run(&scratch.0, &source, "space-publish", &["compact".into()]);
        super::std::env::KIND.set(None);
        assert_eq!(fs::metadata(&source).unwrap().len(), 63_074_304);
        verify_file_bytes(&source, &scratch.0.join("backup.wdb"));
        let db = Database::open_file(&source, limits(CORE)).unwrap();
        assert_eq!(db.snapshot().revision(), 212);
        assert_eq!(db.retained_snapshot(1).unwrap().revision(), 53);
        assert_eq!(db.retained_snapshot(64).unwrap().revision(), 179);
    }

    // Build real failed destinations. A publication can leave the old
    // source behind, or a new compact image with its witness not yet synced.
    fn interrupted_copy_retry(kind: &'static str, old_source: bool, witnessed: bool) {
        let scratch = Scratch::new(kind);
        let dir = &scratch.0;
        let source = full_pair(&scratch);
        let backup = dir.join("backup.wdb");
        let partial = dir.join(".wdb-compact-0123456789abcdef0123456789abcdef.tmp");
        if old_source {
            fs::rename(&source, &partial).unwrap();
            fs::copy(&backup, &source).unwrap();
        } else {
            fs::copy(&backup, &partial).unwrap();
        }
        if !witnessed {
            use ::std::io::{Seek, SeekFrom, Write};
            let mut f = fs::OpenOptions::new().write(true).open(&partial).unwrap();
            f.seek(SeekFrom::Start(3 * storage::REGION as u64)).unwrap();
            f.write_all(&[0; storage::REGION]).unwrap();
            f.sync_all().unwrap();
        }
        let before = storage::inspect_file(&partial, limits(COPY)).unwrap();
        assert_eq!(
            before.committed_bytes,
            if old_source { 66_154_496 } else { 63_074_304 }
        );
        assert_eq!(before.witnessed, witnessed);
        assert_eq!(before.revision, 212);
        super::std::env::KIND.set(Some(kind));
        run(dir, &source, "space-retry", &["compact".into()]);
        let after = storage::inspect_file(&partial, limits(COPY)).unwrap();
        assert_eq!(after.witnessed, witnessed);
        assert_eq!(after.retained.len(), 64);
        assert_eq!(after.committed_bytes, before.committed_bytes);
        verify_file_bytes(&source, &backup);
        run(dir, &source, "space-retire", &["compact".into()]);
        super::std::env::KIND.set(None);
        assert_eq!(names(dir), [source, backup].into());
    }
    #[test]
    fn retry_keeps_the_unsynced_witness_untouched() {
        interrupted_copy_retry("writeback-witness", false, false);
    }
    #[test]
    fn retry_preserves_the_original_after_replacement() {
        interrupted_copy_retry("writeback-replacement-file", true, true);
    }
    #[test]
    fn cleanup_directory_retry_preserves_the_previous_image_if_present() {
        interrupted_copy_retry("writeback-cleanup-directory", true, true);
    }
    #[test]
    fn retry_keeps_the_unpublished_compact_image() {
        interrupted_copy_retry("writeback-file-metadata", false, true);
    }

    #[test]
    fn unknown_mode_never_retires_the_named_copy() {
        let scratch = Scratch::new("unknown-mode");
        let dir = &scratch.0;
        let (source, backup) = pair(&scratch);
        let partial = dir.join("failed-backup.wdb");
        fs::write(&partial, b"failed").unwrap();
        let retry = dir.join("retry-backup.wdb");
        fs::write(&retry, b"retry").unwrap();
        super::std::env::KIND.set(Some("quota"));
        let error =
            std::panic::catch_unwind(|| run(dir, &source, "space-delete", &["backup".into()]));
        super::std::env::KIND.set(None);
        assert!(error.is_err());
        assert_eq!(
            error.unwrap_err().downcast_ref::<&str>(),
            Some(&"unknown maintenance mode")
        );
        assert_eq!(fs::read(&partial).unwrap(), b"failed");
        assert_eq!(fs::read(&retry).unwrap(), b"retry");
        assert_eq!(fs::read(dir.join("backup.wdb")).unwrap(), backup);
    }

    #[test]
    fn full_check_rejects_a_large_edit_then_advances_one_row() {
        let scratch = Scratch::new("space-advance");
        let source = full_pair(&scratch);
        let db = Database::open_file(&source, limits(CORE)).unwrap();
        super::super::reject_large_commit(&db, 212, 4);
        assert!(
            db.snapshot()
                .get(db.collection_id(3), b"image-limit")
                .unwrap()
                .is_none()
        );
        drop(db);
        super::std::env::KIND.set(Some("enospc"));
        run(&scratch.0, &source, "space-check", &["original".into()]);
        run(&scratch.0, &source, "space-advance", &["advanced".into()]);
        super::std::env::KIND.set(None);
        let reopened = Database::open_file(&source, limits(CORE)).unwrap();
        assert_eq!(reopened.snapshot().revision(), 213);
        for writer in 0..8 {
            let expected = if writer == 0 { 5 } else { 4 };
            assert_eq!(
                check_cell(&reopened.snapshot(), &reopened, writer, None).0,
                expected
            );
        }
        assert_eq!(reopened.retained_ids().unwrap().len(), 64);
        assert_eq!(
            check_cell(&reopened.retained_snapshot(64).unwrap(), &reopened, 0, None).0,
            0
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn missing_capacity_gate_is_polled_again_before_exchange() {
        let scratch = Scratch::new("deferred-gate");
        let (source, compacted) = pair(&scratch);
        let before = fs::metadata(&source).unwrap().len();
        let after = compacted.len();
        let pid = std::process::id();
        let gate = scratch.0.join("deferred");
        super::fs::OPEN_AFTER_MISS.set(Some(gate.clone()));
        compact_at_capacity(&source, gate.clone(), pid, false);
        assert!(gate.is_dir());
        assert!(super::fs::OPEN_AFTER_MISS.take().is_none());
        assert_eq!(super::fs::POLL_COUNT.take(), 2);
        assert_eq!(
            super::STAGES.take(),
            [
                format!("ready exchange {pid}"),
                format!(
                    r#"{{"stage":"exchange-completed","operation":"compact","pid":{pid},"before_bytes":{before},"after_bytes":{after}}}"#
                ),
            ]
        );
        assert_eq!(fs::read(source).unwrap(), compacted);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_regular_gate_file_cannot_authorize_exchange() {
        let scratch = Scratch::new("regular-gate");
        let (source, _) = pair(&scratch);
        let before = fs::read(&source).unwrap();
        let gate = scratch.0.join("gate");
        fs::write(&gate, b"closed").unwrap();
        let pid = std::process::id();
        let failure =
            std::panic::catch_unwind(|| compact_at_capacity(&source, gate.clone(), pid, false))
                .err();
        assert_eq!(
            failure
                .as_deref()
                .and_then(|p| p.downcast_ref::<&str>())
                .copied(),
            Some("assertion failed: info.is_dir()")
        );
        assert_eq!(super::STAGES.take(), [format!("ready exchange {pid}")]);
        assert_eq!(fs::read(&source).unwrap(), before);
        assert_eq!(fs::read(gate).unwrap(), b"closed");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn invalid_capacity_gate_parent_stops_before_exchange() {
        let scratch = Scratch::new("invalid-gate");
        let (source, _) = pair(&scratch);
        let before = fs::read(&source).unwrap();
        let bad = source.join("invalid");
        super::fs::TERMINAL.set(Some(bad.clone()));
        let error = std::panic::catch_unwind(|| {
            compact_at_capacity(&source, bad, std::process::id(), false)
        });
        assert!(error.is_err());
        assert!(super::fs::TERMINAL.take().is_none());
        assert_eq!(super::fs::RETRY.take(), Some(source.join("invalid")));
        let message = error.unwrap_err();
        assert!(
            message
                .downcast_ref::<String>()
                .unwrap()
                .starts_with("inspect exchange gate:")
        );
        assert_eq!(fs::read(&source).unwrap(), before);
    }
    fn pair(scratch: &Scratch) -> (PathBuf, Vec<u8>) {
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        let db = Database::create_file(&source, limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        for n in 1..=4 {
            let mut tx = db.begin();
            tx.put(c, b"clock", &db.unsigned(n).unwrap()).unwrap();
            assert_eq!(tx.commit(), Ok(if n == 1 { 2 } else { n + 2 }));
            if n == 1 {
                assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
            }
        }
        drop(db);
        let backup = dir.join("backup.wdb");
        storage::backup_file(&source, &backup, limits(COPY)).unwrap();
        let compacted = fs::read(&backup).unwrap();
        assert_ne!(fs::read(&source).unwrap(), compacted);
        (source, compacted)
    }

    fn retry_and_retire(kind: &'static str, op: &str, partial: Option<&str>) {
        let scratch = Scratch::new(&format!("space-{kind}"));
        let dir = &scratch.0;
        let (source, compacted) = pair(&scratch);
        let original = fs::read(&source).unwrap();
        let partial = partial.map(|name| dir.join(name));
        if let Some(file) = &partial {
            fs::write(file, [0u8; 4096]).unwrap();
        }
        let args = [std::ffi::OsString::from(op)];
        super::std::env::KIND.set(Some(kind));
        let checks = super::v::collect(|| run(dir, &source, "space-retry", &args));
        let slot = "inspection,Err(Error::Corrupt)";
        if kind == "writeback-slot" {
            checks.expect(slot, 1);
        } else {
            checks.absent(slot);
        }
        if let Some(file) = &partial {
            assert_eq!(fs::read(file).unwrap(), [0u8; 4096]);
        }
        if op == "compact" {
            assert_eq!(fs::read(&source).unwrap(), compacted);
        } else {
            let prefix = if partial.is_some() { "retry" } else { "failed" };
            assert_eq!(
                fs::read(dir.join(format!("{prefix}-{op}.wdb"))).unwrap(),
                compacted
            );
            assert_eq!(fs::read(&source).unwrap(), original);
        }
        run(dir, &source, "space-retire", &args);
        super::std::env::KIND.set(None);
        assert_eq!(fs::read(dir.join("backup.wdb")).unwrap(), compacted);
        assert_eq!(names(dir), [source, dir.join("backup.wdb")].into());
    }

    #[test]
    fn retries_without_partials_retire_only_a_new_copy() {
        retry_and_retire("inode-quota", "backup", None);
        retry_and_retire("inode-enospc", "restore", None);
        retry_and_retire("writeback-cleanup-file", "compact", None);
    }

    #[test]
    fn retries_keep_failed_copies_until_retirement() {
        retry_and_retire("writeback-slot", "backup", Some("failed-backup.wdb"));
        retry_and_retire("enospc", "restore", Some("failed-restore.wdb"));
        retry_and_retire("quota", "compact", Some(".wdb-compact-partial"));
    }

    #[test]
    fn retirement_distinguishes_in_place_compaction_from_a_new_copy() {
        for kind in [
            "writeback-exchange-directory",
            "writeback-replacement-file",
            "writeback-cleanup-directory",
            "writeback-file-metadata",
            "writeback-witness",
            "writeback",
        ] {
            let scratch = Scratch::new("space-retire");
            let dir = &scratch.0;
            let source = dir.join("source.wdb");
            fs::write(&source, b"original").unwrap();
            let backup = dir.join("backup.wdb");
            fs::write(&backup, b"backup").unwrap();
            fs::write(dir.join(".wdb-compact-interrupted"), b"partial").unwrap();
            super::std::env::KIND.set(Some(kind));
            run(dir, &source, "space-retire", &["compact".into()]);
            super::std::env::KIND.set(None);
            assert_eq!(names(dir), [source.clone(), backup.clone()].into());
            assert_eq!(fs::read(source).unwrap(), b"original");
            assert_eq!(fs::read(backup).unwrap(), b"backup");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn ready_directory_allows_exchange_and_cleanup_without_capacity_pressure() {
        for mode in ["space-exchange", "space-cleanup"] {
            let scratch = Scratch::new("space-ready");
            let (phase, stage) = if mode == "space-cleanup" {
                ("cleanup", "cleanup")
            } else {
                ("exchange", "exchange-completed")
            };
            let pid = std::process::id();
            let (source, compacted) = pair(&scratch);
            super::std::env::KIND.set(Some("enospc"));
            run(
                &scratch.0,
                &source,
                mode,
                &["compact".into(), scratch.0.clone().into_os_string()],
            );
            super::std::env::KIND.set(None);
            let lines = super::STAGES.take();
            assert_eq!(lines.len(), 2);
            assert_eq!(lines[0], format!("ready {phase} {pid}"));
            assert!(lines[1].starts_with(&format!(
                r#"{{"stage":"{stage}","operation":"compact","pid":{pid},"#
            )));
            assert_eq!(fs::read(&source).unwrap(), compacted);
            assert_eq!(
                names(&scratch.0),
                [source, scratch.0.join("backup.wdb")].into()
            );
        }
    }
    use super::storage::{NativeIoDiagnostic, StorageFailure};

    // These cases exercise interpretation of reports, not native fault injection.
    // The controller sees real directory entries before and after the event.
    fn failure(
        kind: &'static str,
        op: &str,
        error: Error,
        native: (NativeIoOperation, NativeIoCategory, i32),
        outcome: super::storage::Outcome,
    ) {
        let scratch = Scratch::new(&format!("failure-{kind}-{op}"));
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        fs::write(&source, b"old").unwrap();
        let backup = dir.join("backup.wdb");
        fs::write(&backup, b"new").unwrap();
        let report = StorageFailure {
            error,
            native: Some(NativeIoDiagnostic {
                operation: native.0,
                category: native.1,
                raw_os_error: Some(native.2),
            }),
            verification: None,
        };
        let partial = dir.join(if op == "compact" {
            ".wdb-compact-copy".into()
        } else {
            format!("failed-{op}.wdb")
        });
        super::storage::arm(report, outcome, source.clone(), partial.clone());
        super::std::env::KIND.set(Some(kind));
        run(dir, &source, "space-fail", &[op.into()]);
        super::std::env::KIND.set(None);
        assert!(super::storage::consumed());
        assert_eq!(fs::read(backup).unwrap(), b"new");
        use super::storage::Outcome::*;
        let expected = if matches!(outcome, Installed | Exchanged) {
            b"new"
        } else {
            b"old"
        };
        assert_eq!(fs::read(source).unwrap(), expected);
        match outcome {
            Unchanged | Installed => assert!(!partial.exists()),
            Exchanged => assert_eq!(fs::read(partial).unwrap(), b"old"),
            Partial(n) => assert_eq!(fs::metadata(partial).unwrap().len(), n),
        }
    }

    #[test]
    fn copies_distinguish_no_inode_from_a_partial_write() {
        use super::storage::Outcome::*;
        use NativeIoCategory::{DiskFull, Quota};
        use NativeIoOperation::{Create, Write};
        failure(
            "inode-quota",
            "backup",
            Error::Io,
            (Create, Quota, 122),
            Unchanged,
        );
        failure(
            "inode-enospc",
            "restore",
            Error::Io,
            (Create, DiskFull, 28),
            Unchanged,
        );
        failure(
            "quota",
            "compact",
            Error::Io,
            (Write, Quota, 122),
            Partial(1_048_576),
        );
        failure(
            "enospc",
            "backup",
            Error::Io,
            (Write, DiskFull, 28),
            Partial(1_052_672),
        );
    }

    #[test]
    fn copy_metadata_sync_reports_uncertainty_only_for_a_named_copy() {
        use super::storage::Outcome::Partial;
        let sync = (NativeIoOperation::Sync, NativeIoCategory::Other, 5);
        for (kind, op, error) in [
            ("writeback-slot", "backup", Error::OutcomeUnknown),
            ("writeback-witness", "restore", Error::OutcomeUnknown),
            ("writeback-slot", "compact", Error::Io),
            ("writeback-file-metadata", "compact", Error::Io),
            ("writeback", "restore", Error::Io),
        ] {
            failure(kind, op, error, sync, Partial(63_074_304));
        }
    }

    #[test]
    fn published_compaction_reports_the_surviving_name_at_each_barrier() {
        use super::storage::Outcome::*;
        let sync = (NativeIoOperation::Sync, NativeIoCategory::Other, 5);
        for (kind, outcome) in [
            ("writeback-replacement-file", Exchanged),
            ("writeback-exchange-directory", Exchanged),
            ("writeback-cleanup-directory", Installed),
            ("writeback-cleanup-file", Installed),
        ] {
            failure(kind, "compact", Error::OutcomeUnknown, sync, outcome);
        }
    }

    #[cfg(target_os = "macos")]
    fn exchange_report(scratch: &Scratch, cleanup: bool) {
        let source = scratch.0.join("source.wdb");
        fs::write(&source, b"old").unwrap();
        let error = StorageFailure {
            error: Error::OutcomeUnknown,
            native: Some(NativeIoDiagnostic {
                operation: NativeIoOperation::Exchange,
                category: NativeIoCategory::DiskFull,
                raw_os_error: Some(28),
            }),
            verification: None,
        };
        super::storage::arm(
            error,
            super::storage::Outcome::Unchanged,
            source.clone(),
            scratch.0.join("unused"),
        );
        compact_at_capacity(&source, scratch.0.clone(), std::process::id(), cleanup);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn exchange_can_report_disk_full_before_replacement() {
        let scratch = Scratch::new("exchange-report");
        exchange_report(&scratch, false);
        assert!(super::storage::consumed());
        let pid = std::process::id();
        assert_eq!(
            super::STAGES.take(),
            [format!(
                r#"{{"stage":"exchange","operation":"compact","pid":{pid},"error":15,"native_operation":"Exchange","category":"DiskFull","raw":28}}"#
            )]
        );
        assert_eq!(fs::read(scratch.0.join("source.wdb")).unwrap(), b"old");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn cleanup_must_not_accept_exchange_failure() {
        let scratch = Scratch::new("cleanup-report");
        let result = std::panic::catch_unwind(|| exchange_report(&scratch, true));
        assert!(result.is_err());
        let message = result.unwrap_err();
        assert!(
            message
                .downcast_ref::<String>()
                .unwrap()
                .starts_with("expected APFS to retire the old image at capacity")
        );
        assert!(super::storage::consumed());
        assert_eq!(fs::read(scratch.0.join("source.wdb")).unwrap(), b"old");
    }

    #[test]
    fn unknown_operation_cannot_create_an_output() {
        let scratch = Scratch::new("invalid-op");
        let dir = &scratch.0;
        let source = dir.join("source.wdb");
        let dest = dir.join("output.wdb");
        let result = std::panic::catch_unwind(|| operation(dir, &source, "copy", &dest));
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().downcast_ref::<&str>(),
            Some(&"unknown maintenance operation")
        );
        assert!(names(dir).is_empty());
    }
}

// Feed the maintenance selector without changing the process environment.
// Delegate every other standard-library operation, including file I/O.
#[cfg(all(unix, test))]
mod std {
    pub use ::std::*;
    pub mod env {
        use ::std::cell::Cell;
        pub use ::std::env::*;
        ::std::thread_local! {
            pub(in super::super) static KIND: Cell<Option<&'static str>> = const { Cell::new(None) };
        }
        pub fn var(key: &str) -> Result<String, VarError> {
            if key == "WEEKEND_PRIVATE_MAINTENANCE"
                && let Some(value) = KIND.get()
            {
                return Ok(value.to_owned());
            }
            if key == "WEEKEND_PRIVATE_QUOTA_ERRNO" && KIND.get() == Some("ntfs-quota") {
                return Ok("1295".to_owned());
            }
            ::std::env::var(key)
        }
    }
}

// One-shot diagnostic transcript, local to the calling fixture. All ordinary
// operations (including retries and the earlier copy fixtures) use the engine.
#[cfg(all(unix, test))]
mod storage {
    use ::std::{cell::Cell, fs, path::PathBuf};
    pub use weekend_db::storage::*;
    #[derive(Clone, Copy)]
    pub(super) enum Outcome {
        Unchanged,
        Partial(u64),
        Installed,
        Exchanged,
    }
    struct Report(StorageFailure, Outcome, PathBuf, PathBuf);
    ::std::thread_local! {
        static NEXT: Cell<Option<Report>> = const { Cell::new(None) };
    }
    pub(super) fn arm(error: StorageFailure, outcome: Outcome, source: PathBuf, partial: PathBuf) {
        assert!(
            NEXT.replace(Some(Report(error, outcome, source, partial)))
                .is_none()
        );
    }
    pub(super) fn consumed() -> bool {
        NEXT.take().is_none()
    }
    pub(super) fn with_storage_diagnostics<T>(
        run: impl FnOnce() -> weekend_db::Result<T>,
    ) -> Result<T, StorageFailure> {
        let Some(Report(error, outcome, source, partial)) = NEXT.take() else {
            return weekend_db::storage::with_storage_diagnostics(run);
        };
        match outcome {
            Outcome::Unchanged => (),
            // Sparse length only. No payload and no disk-filling loop.
            Outcome::Partial(n) => fs::File::create_new(partial).unwrap().set_len(n).unwrap(),
            Outcome::Exchanged | Outcome::Installed => {
                if matches!(outcome, Outcome::Exchanged) {
                    fs::rename(&source, partial).unwrap();
                }
                fs::write(source, b"new").unwrap();
            }
        }
        Err(error)
    }
}

// Open the selected gate after a real failed stat, before its next poll.
// This avoids relying on a scheduler delay to race the first inspection.
#[cfg(all(test, target_os = "macos"))]
mod fs {
    pub use ::std::fs::*;
    use ::std::path::PathBuf;
    ::std::thread_local! {
        pub(super) static POLL_COUNT: ::std::cell::Cell<usize> = const { ::std::cell::Cell::new(0) };
        pub(super) static TERMINAL: ::std::cell::Cell<Option<PathBuf>>=const{::std::cell::Cell::new(None)};
        pub(super) static RETRY: ::std::cell::Cell<Option<PathBuf>>=const{::std::cell::Cell::new(None)};
        pub(super) static OPEN_AFTER_MISS: ::std::cell::Cell<Option<PathBuf>>=const{::std::cell::Cell::new(None)};
    }
    pub(super) fn symlink_metadata(path: &PathBuf) -> ::std::io::Result<Metadata> {
        POLL_COUNT.set(POLL_COUNT.get() + 1);
        // A gate whose parent was invalid may become readable by the next
        // poll. The first terminal error must still stop the exchange.
        if let Some(retry) = RETRY.take() {
            assert_eq!(path, &retry);
            return ::std::fs::symlink_metadata(path.parent().unwrap().parent().unwrap());
        }
        let result = ::std::fs::symlink_metadata(path);
        if let Some(bad) = TERMINAL.take() {
            assert_eq!(path, &bad);
            assert_ne!(
                result.as_ref().unwrap_err().kind(),
                ::std::io::ErrorKind::NotFound
            );
            RETRY.set(Some(bad));
        }
        if let Some(selected) = OPEN_AFTER_MISS.take() {
            assert_eq!(path, &selected);
            assert_eq!(
                result.as_ref().unwrap_err().kind(),
                ::std::io::ErrorKind::NotFound
            );
            create_dir(selected).unwrap();
        }
        result
    }
}

// Capture the controller's own ready and completion records. A successful
// compacted file by itself does not distinguish the two wait points.
#[cfg(all(test, target_os = "macos"))]
::std::thread_local! {
    static STAGES: ::std::cell::RefCell<Vec<String>> = const { ::std::cell::RefCell::new(Vec::new()) };
}
#[cfg(all(test, target_os = "macos"))]
macro_rules! emit_stage {
    ($($arg:tt)*) => {
        STAGES.with_borrow_mut(|log| log.push(format!($($arg)*)))
    };
}
#[cfg(all(test, target_os = "macos"))]
use emit_stage as println;

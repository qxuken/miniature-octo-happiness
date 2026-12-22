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
        let unsupported = std::panic::catch_unwind(|| first(&image, 6, &syncs));
        assert!(unsupported.is_err());
        let message = unsupported.err().unwrap();
        assert_eq!(
            message.downcast_ref::<&str>(),
            Some(&"internal error: entered unreachable code")
        );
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

#[cfg(test)]
use offline::{Answer, image_check, snapshot};

#[cfg(test)]
mod offline {
    use super::*;
    use std::{
        io,
        os::unix::{fs::PermissionsExt, process::ExitStatusExt},
        process::{ExitStatus, Output},
    };

    const OLD: u64 = 66_154_496;
    const NEW: u64 = 63_074_304;
    const ORPHAN: &str = ".wdb-compact-0123456789abcdef0123456789abcdef.tmp";

    // Keep the complete comparison, but avoid printing two 60+ MiB slices
    // when an intentional mutation chooses the wrong version.
    #[derive(PartialEq)]
    pub(super) struct Image(Vec<u8>);
    impl Image {
        pub(super) fn len(&self) -> usize {
            self.0.len()
        }
        pub(super) fn as_slice(&self) -> &Self {
            self
        }
    }
    impl PartialEq<&Image> for Image {
        fn eq(&self, other: &&Image) -> bool {
            self.0 == other.0
        }
    }
    impl std::fmt::Debug for Image {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "image({})", self.len())
        }
    }
    pub(super) fn snapshot(p: impl AsRef<Path>) -> io::Result<Image> {
        fs::read(p).map(Image)
    }

    pub(super) fn restore_image(path: &Path, _: Limits) -> io::Result<()> {
        let temp = path.with_file_name("new");
        fs::File::create_new(&temp)?.set_len(NEW)?;
        fs::rename(temp, path)
    }
    pub(super) fn image_check(case: &Path, path: &Path, label: &str, revision: u64, changed: bool) {
        assert_eq!(revision, 212);
        assert!(!changed);
        assert_eq!(path, case.join("store.wdb"));
        let expected = match label {
            "namespace_reopen_1" | "namespace_reopen_8" => OLD,
            _ => NEW,
        };
        assert_eq!(fs::metadata(path).unwrap().len(), expected);
        if label == "namespace_retry_1" && case.parent().unwrap().ends_with("late-short") {
            fs::OpenOptions::new()
                .write(true)
                .open(case.join(ORPHAN))
                .unwrap()
                .set_len(NEW - 1)
                .unwrap();
        }
        fs::File::create_new(case.parent().unwrap().join(label)).unwrap();
    }

    pub(super) trait Answer {
        fn answer(&self) -> io::Result<Output>;
    }
    impl Answer for Command {
        fn answer(&self) -> io::Result<Output> {
            let args: Vec<_> = self.get_args().collect();
            assert_eq!(args[2], "namespace-failure-child");
            let case = Path::new(args[0]);
            let image = Path::new(args[1]);
            let env: std::collections::BTreeMap<_, _> = self
                .get_envs()
                .filter_map(|(k, v)| Some((k.to_str()?, v?.to_str()?)))
                .collect();
            assert_eq!(case, Path::new(env["WDB_NAMESPACE_DIRECTORY"]));
            assert_eq!(image, case.join("store.wdb"));
            assert_eq!(fs::metadata(image)?.len(), OLD);
            let id = case.file_name().unwrap().to_str().unwrap();
            let mut status = 0;
            let (phase, code, raw, op, category) = match id {
                "control" => (0, "EIO", 0, "", ""),
                "disabled" => {
                    status = 101;
                    (0, "ENOSPC", 0, "", "")
                }
                "error-1" => (1, "ENOSPC", 28, "Exchange", "DiskFull"),
                "error-2" => (2, "EDQUOT", libc::EDQUOT, "Sync", "Quota"),
                "error-3" => (3, "EIO", 5, "Sync", "Other"),
                "error-4" => (4, "ENOSPC", 28, "Remove", "DiskFull"),
                "error-5" => (5, "EDQUOT", libc::EDQUOT, "Sync", "Quota"),
                "error-6" => (6, "EIO", 5, "Sync", "Other"),
                "error-7" => (7, "EIO", 5, "Exchange", "Other"),
                "error-8" => (1, "EACCES", 13, "Exchange", "Permission"),
                "error-9" => (4, "EACCES", 13, "Remove", "Permission"),
                _ => panic!("unexpected trial"),
            };
            assert_eq!(env["WDB_NAMESPACE_ERRNO"], code);
            assert_eq!(env["WDB_NAMESPACE_STEP"], phase.to_string());
            assert_eq!(
                args[3].to_str().unwrap(),
                if status == 101 {
                    "1".to_string()
                } else {
                    phase.to_string()
                }
            );
            if phase == 1 {
                let root = case.parent().unwrap();
                let name = if root.ends_with("bad-name") {
                    ".wdb-compact-01.tmp"
                } else {
                    ORPHAN
                };
                let len = if root.ends_with("early-short") {
                    NEW - 1
                } else {
                    NEW
                };
                fs::File::create_new(case.join(name))?.set_len(len)?;
            } else {
                if matches!(phase, 2 | 3 | 4 | 7) {
                    fs::hard_link(image, case.join(ORPHAN))?;
                }
                restore_image(image, limits(CORE))?;
            }
            let count = match phase {
                0 => 6,
                7 => 1,
                n => n,
            };
            let mut err: String = (1..=count)
                .map(|i| format!("namespace syscall {i}\n"))
                .collect();
            let out = if phase == 0 {
                if status != 0 {
                    err.push_str("expected namespace failure\n");
                }
                "namespace compaction completed\n".to_string()
            } else {
                let origin = if code == "EACCES" {
                    fs::set_permissions(case, fs::Permissions::from_mode(0o500))?;
                    "kernel"
                } else {
                    "fault"
                };
                err.push_str(&format!("namespace {origin} {phase} {raw}\n"));
                format!("OutcomeUnknown {op} {category} {raw}\n")
            };
            Ok(Output {
                status: ExitStatus::from_raw(status << 8),
                stdout: out.into_bytes(),
                stderr: err.into_bytes(),
            })
        }
    }

    #[cfg(test)]
    mod tests_local {
        use super::*;
        struct Writable<'a>(&'a Path);
        impl Drop for Writable<'_> {
            fn drop(&mut self) {
                for name in ["error-8", "error-9"] {
                    let _ =
                        fs::set_permissions(self.0.join(name), fs::Permissions::from_mode(0o700));
                }
            }
        }
        #[test]
        fn invalid_scratch_is_rejected_at_the_first_inconsistent_observation() {
            let tmp = crate::tests_local::Scratch::new("namespace-bad-orphan");
            let seed = tmp.0.join("seed");
            fs::File::create_new(&seed).unwrap().set_len(OLD).unwrap();
            for (case, retried) in [
                ("bad-name", false),
                ("early-short", false),
                ("late-short", true),
            ] {
                let dir = tmp.0.join(case);
                let _clean = Writable(&dir);
                let result =
                    std::panic::catch_unwind(|| native_failures(&dir, &seed, &tmp.0.join("inert")));
                assert!(result.is_err());
                let error = result.unwrap_err();
                let detail = error.downcast_ref::<String>().unwrap();
                let (left, right) = if case == "bad-name" {
                    ("2", "32")
                } else {
                    ("image(63074303)", "image(63074304)")
                };
                assert!(detail.contains(&format!("left: {left}")));
                assert!(detail.contains(&format!("right: {right}")));
                assert_eq!(dir.join("namespace_reopen_1").is_file(), retried);
                assert_eq!(dir.join("namespace_retry_1").is_file(), retried);
                assert!(!dir.join("error-2").exists());
                assert_eq!(fs::metadata(&seed).unwrap().len(), OLD);
            }
        }

        #[test]
        fn namespace_replies_preserve_original_or_orphan_and_retry_every_phase() {
            let tmp = crate::tests_local::Scratch::new("namespace-records");
            let root = tmp.0.join("trials");
            let _clean = Writable(&root);
            let seed = tmp.0.join("seed");
            fs::File::create_new(&seed).unwrap().set_len(OLD).unwrap();
            native_failures(&root, &seed, &tmp.0.join("inert"));
            assert_eq!(fs::metadata(seed).unwrap().len(), OLD);
            assert!(root.join("namespace_control").is_file());
            assert!(root.join("control/store.wdb").is_file());
            for i in 1..=9 {
                for kind in ["reopen", "retry"] {
                    assert!(root.join(format!("namespace_{kind}_{i}")).is_file());
                }
            }
            assert_eq!(fs::read_dir(&root).unwrap().count(), 20);
        }
    }
}

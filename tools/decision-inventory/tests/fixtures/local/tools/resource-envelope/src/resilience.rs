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

    thread_local! {
        static APPLE: std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(target_os = "macos")) };
        static ACCESS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    pub(super) fn apple() -> bool {
        APPLE.get()
    }
    pub(super) fn set_access(dir: &Path, permissions: fs::Permissions) -> io::Result<()> {
        assert_eq!(permissions.mode(), 0o700);
        fs::set_permissions(dir, permissions)?;
        ACCESS.with_borrow_mut(|log| log.push(dir.file_name().unwrap().to_str().unwrap().into()));
        Ok(())
    }
    pub(super) fn installed(
        result: Result<storage::CompactionStats, storage::StorageFailure>,
        path: &Path,
    ) {
        assert!(result.is_ok());
        let stats = result.expect("uninjected namespace compaction");
        assert_eq!(stats.after_bytes, fs::metadata(path).unwrap().len());
        assert!(stats.after_bytes < stats.before_bytes);
    }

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
    impl AsRef<[u8]> for Image {
        fn as_ref(&self) -> &[u8] {
            &self.0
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
            let (loader, quota, absent) = if APPLE.get() {
                ("DYLD_INSERT_LIBRARIES", 69, "LD_PRELOAD")
            } else {
                ("LD_PRELOAD", 122, "DYLD_INSERT_LIBRARIES")
            };
            assert_eq!(
                env.get(loader).map(Path::new),
                Some(
                    case.parent()
                        .unwrap()
                        .parent()
                        .unwrap()
                        .join("inert")
                        .as_path()
                )
            );
            assert!(!env.contains_key(absent));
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
                "error-2" => (2, "EDQUOT", quota, "Sync", "Quota"),
                "error-3" => (3, "EIO", 5, "Sync", "Other"),
                "error-4" => (4, "ENOSPC", 28, "Remove", "DiskFull"),
                "error-5" => (5, "EDQUOT", quota, "Sync", "Quota"),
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
            check_replies(cfg!(target_os = "macos"), "namespace-records");
        }
        #[test]
        fn alternate_loader_and_quota_number_follow_the_scripted_host() {
            check_replies(!cfg!(target_os = "macos"), "namespace-alternate");
        }
        fn check_replies(apple: bool, name: &str) {
            APPLE.set(apple);
            ACCESS.take();
            let tmp = crate::tests_local::Scratch::new(name);
            let root = tmp.0.join("trials");
            let _clean = Writable(&root);
            let seed = tmp.0.join("seed");
            fs::File::create_new(&seed).unwrap().set_len(OLD).unwrap();
            let receipts =
                super::super::v::collect(|| native_failures(&root, &seed, &tmp.0.join("inert")));
            // Seven failures leave an orphan. Check each name and payload
            // both before and after retry. Two permission cases inspect mode
            // at each of the same boundaries.
            receipts.expect("id.len(),32", 14);
            receipts.expect("snapshot(path).unwrap(),orphan_bytes.as_slice()", 14);
            receipts.expect("fs::metadata(&case).unwrap().mode()&0o7777,0o500", 4);
            assert_eq!(ACCESS.take(), ["error-8", "error-8", "error-9", "error-9"]);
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

// A small real image keeps repeated failures affordable. The driver still
// performs its own synchronization, fault injection, reopen and retry.
// Check the independent retained marker and the publication of the probe.
#[cfg(test)]
use small::{Interrupt, audit, cut, finished, narrow, opened, track};

#[cfg(test)]
mod small {
    use super::*;
    use std::cell::RefCell;

    thread_local! { static CHECKS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }

    pub(super) fn seed() -> Vec<u8> {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on(disk.clone(), *b"small-resilience", limits(CORE)).unwrap();
        let c = db.create_collection().unwrap();
        db.create_collection().unwrap();
        db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"marker", &db.unsigned(123).unwrap()).unwrap();
        assert_eq!(tx.commit(), Ok(4));
        drop(tx);
        assert_eq!(db.retain_snapshot(&db.snapshot()), Ok(1));
        for revision in 6..=212 {
            let mut tx = db.begin();
            tx.put(c, b"marker", &db.unsigned(revision).unwrap())
                .unwrap();
            assert_eq!(tx.commit(), Ok(revision));
        }
        drop(db);
        disk.durable_image().unwrap()
    }

    pub(super) fn narrow(cap: usize) -> Limits {
        // Scale only the explicit insufficient-budget case.
        limits(if cap == 40 * MIB { 1024 } else { cap })
    }

    pub(super) fn audit(db: &Database, revision: u64, rounds: u64, changed: bool, catalog: bool) {
        assert!(catalog);
        assert_eq!(rounds, 4);
        assert_eq!(db.snapshot().revision(), revision);
        assert_eq!(db.retained_ids().unwrap(), [1]);
        let old = db.retained_snapshot(1).unwrap();
        assert_eq!(old.revision(), 4);
        for (view, value) in [(old, 123), (db.snapshot(), 212)] {
            assert_eq!(
                view.get(db.collection_id(1), b"marker")
                    .unwrap()
                    .unwrap()
                    .as_u64(),
                Ok(value)
            );
        }
        let probe = db.snapshot().get(db.collection_id(3), &[0]).unwrap();
        assert_eq!(
            probe.map(|p| p.map_get(b"seq").unwrap().unwrap().as_u64().unwrap()),
            changed.then_some(5)
        );
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn track(
        name: &str,
        db: &Database,
        revision: u64,
        rounds: u64,
        changed: bool,
        _: u128,
        detail: &str,
        catalog: bool,
    ) {
        audit(db, revision, rounds, changed, catalog);
        assert!(!db.requires_recovery());
        assert!(detail.contains("\"repeat_error\":\"Io\""));
        CHECKS.with_borrow_mut(|log| log.push(name.into()));
    }
    pub(super) fn opened(_: &Path, file: &Path, name: &str, revision: u64, changed: bool) {
        let db = Database::open_file(file, limits(CORE)).unwrap();
        audit(&db, revision, 4, changed, true);
        CHECKS.with_borrow_mut(|log| log.push(name.into()));
    }
    // A synchronous interruption uses a private unwind payload, never a
    // kernel signal. Verify the engine actually stopped on the requested edge
    // before returning the controller's expected process transcript.
    use std::{io, os::unix::process::ExitStatusExt, process::ExitStatus};
    pub(super) fn record(counts: &Mutex<[usize; 17]>, index: usize, event: CompactionEvent) {
        assert!(!event.after);
        assert_eq!(STEPS[index], event.step);
        counts.lock().unwrap()[index] += 1;
    }
    pub(super) fn cut(event: CompactionEvent, hit: usize) {
        std::panic::resume_unwind(Box::new((event, hit)));
    }
    pub(super) trait Interrupt {
        fn trial(&self) -> io::Result<Reply>;
    }
    pub(super) struct Reply {
        pub(super) stdout: Option<io::Cursor<Vec<u8>>>,
        stopped: bool,
    }
    impl Reply {
        pub(super) fn kill(&mut self) -> io::Result<()> {
            assert!(self.stdout.is_none());
            assert!(!self.stopped);
            self.stopped = true;
            Ok(())
        }
        pub(super) fn wait(self) -> io::Result<ExitStatus> {
            assert!(self.stopped);
            Ok(ExitStatus::from_raw(9))
        }
    }
    impl Interrupt for Command {
        fn trial(&self) -> io::Result<Reply> {
            let args = self.get_args().collect::<Vec<_>>();
            assert_eq!(args.len(), 6);
            assert_eq!(args[2], "resilience-child");
            let image = Path::new(args[1]);
            assert_eq!(image, Path::new(args[0]).join("store.wdb"));
            let step = args[3].to_str().unwrap().parse::<usize>().unwrap();
            let occurrence = args[4].to_str().unwrap().parse::<usize>().unwrap();
            let after = args[5].to_str().unwrap().parse::<bool>().unwrap();
            let interruption =
                std::panic::catch_unwind(|| child(image, step, occurrence, after)).unwrap_err();
            let (event, hit) = *interruption
                .downcast::<(CompactionEvent, usize)>()
                .unwrap_or_else(|reason| std::panic::resume_unwind(reason));
            assert_eq!(hit, occurrence);
            assert_eq!(event.step, STEPS[step]);
            assert_eq!(event.after, after);
            let line = format!("READY {step} {occurrence} {after}\n");
            Ok(Reply {
                stdout: Some(io::Cursor::new(line.into_bytes())),
                stopped: false,
            })
        }
    }
    pub(super) fn finished(mode: &str) {
        CHECKS.with_borrow_mut(|log| log.push(mode.into()));
    }
    #[cfg(test)]
    mod tests_local {
        use super::*;
        #[test]
        fn interrupted_compaction_checks_each_exchange_side_and_retries_exact_bytes() {
            let scratch = crate::tests_local::Scratch::new("cut-copy");
            let source = scratch.0.join("source.wdb");
            let image = seed();
            fs::write(&source, &image).unwrap();
            for (publish, mode, cases) in [
                (true, "maintenance-publish", 16),
                (false, "maintenance-copy", 36),
            ] {
                let dir = scratch.0.join(mode);
                maintenance(&dir, &source, publish);
                let checks = CHECKS.take();
                assert_eq!(checks[0], "control");
                assert_eq!(checks.last().map(String::as_str), Some(mode));
                assert_eq!(checks.len(), 2 + cases * 2);
                let mut seen = std::collections::BTreeSet::new();
                for group in checks[1..checks.len() - 1].chunks_exact(2) {
                    let name = group[0].strip_prefix("killed_").unwrap();
                    assert_eq!(group[1], format!("retried_{name}"));
                    assert!(seen.insert(name));
                }
                let steps = if publish { 9..17 } else { 0..9 };
                for step in steps {
                    for side in ["before", "after"] {
                        assert!(seen.contains(format!("s{step}_n0_{side}").as_str()));
                    }
                }
                assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
                assert_eq!(fs::read(&source).unwrap(), image);
            }
        }
        #[test]
        fn replay_recovery_keeps_each_durable_head_and_its_retained_marker() {
            let scratch = crate::tests_local::Scratch::new("double-failure");
            let source = scratch.0.join("source.wdb");
            let image = seed();
            fs::write(&source, &image).unwrap();
            for initial in [2, 1, 3, 5] {
                let dir = scratch.0.join(initial.to_string());
                let checks = super::super::v::collect(|| recovery(&dir, &source, initial));
                // The eight I/O cuts have a known prefix on both crashes.
                // The allocation refusal has no I/O cut.
                checks.expect("disk.trace().unwrap(),trace[..=step]", 16);
                let log = CHECKS.take();
                let mut expected = vec![];
                for second in 0..9 {
                    for durability in ["drop", "persist"] {
                        for phase in ["recovered", "retried"] {
                            expected.push(format!("{phase}_i{initial}_f{second}_{durability}"));
                        }
                    }
                }
                assert_eq!(log, expected);
                assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
                assert_eq!(fs::read(&source).unwrap(), image);
            }
        }
    }
}

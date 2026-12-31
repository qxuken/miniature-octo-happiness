// Only the disposable controller compilation sees this selector. Scope a
// different OS to one test thread and restore even after a failed assertion.
// Host commands and native API imports retain their original compile gates.
#[cfg(unix)]
thread_local! {
    static TRANSCRIPT_OS:std::cell::Cell<&'static str>=const{std::cell::Cell::new(std::env::consts::OS)};
}
#[cfg(unix)]
pub(crate) fn with_host<T>(os: &'static str, run: impl FnOnce() -> T) -> T {
    struct Restore(&'static str);
    impl Drop for Restore {
        fn drop(&mut self) {
            TRANSCRIPT_OS.set(self.0);
        }
    }
    let _restore = Restore(TRANSCRIPT_OS.replace(os));
    run()
}
#[cfg(unix)]
pub(crate) fn os_is(os: &str) -> bool {
    TRANSCRIPT_OS.get() == os
}
#[cfg(unix)]
pub(crate) fn win_host() -> bool {
    os_is("windows")
}

#[cfg(unix)]
thread_local! {
    static FIXED_TICK: std::cell::Cell<Option<SystemTime>> = const { std::cell::Cell::new(None) };
    static DENIED_ONCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[cfg(unix)]
fn create_scratch(path: &Path) -> std::io::Result<()> {
    if DENIED_ONCE.replace(false) {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    fs::create_dir(path)
}
#[cfg(unix)]
fn scratch_time() -> SystemTime {
    FIXED_TICK.get().unwrap_or_else(SystemTime::now)
}

#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use std::os::unix::ffi::OsStringExt;

    #[test]
    fn host_rules_preserve_the_build_environment_with_case_sensitive_names_only_on_unix() {
        let native = Platform::host().unwrap();
        let values = BTreeMap::from([
            (path("RustFlags"), path("flag")),
            (path("RUSTFLAGS"), path("flag")),
            (path("rustup_home"), path("keep")),
        ]);
        for (os, platform) in [
            ("linux", Platform::Linux),
            ("macos", Platform::Mac),
            ("windows", Platform::Windows),
            ("other", Platform::Other),
        ] {
            with_host(os, || {
                assert_eq!(Platform::host().ok(), Some(platform));
                let clean = cargo_build_env(&values);
                assert_eq!(
                    clean.contains_key(&path("RustFlags")),
                    platform != Platform::Windows
                );
                assert!(!clean.contains_key(&path("RUSTFLAGS")));
                assert_eq!(clean[&path("rustup_home")], path("keep"));
            });
            assert_eq!(Platform::host().ok(), Some(native));
        }
    }
    #[test]
    fn a_non_collision_scratch_failure_does_not_retry() -> Result<()> {
        let root = Scratch::new(&env::temp_dir(), "scratch-denied")?;
        assert!(
            root.path()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("-0")
        );
        DENIED_ONCE.set(true);
        let result = Scratch::new(root.path(), "denied");
        assert_eq!(
            result
                .err()
                .and_then(|e| e.downcast::<std::io::Error>().ok())
                .map(|e| e.kind()),
            Some(std::io::ErrorKind::PermissionDenied)
        );
        assert_eq!(fs::read_dir(root.path())?.count(), 0);
        Ok(())
    }

    #[test]
    fn scratch_retries_preserve_collisions_and_stop_at_the_attempt_cap() -> Result<()> {
        let root = Scratch::new(&env::temp_dir(), "scratch-collisions")?;
        let parent = root.path();
        let name = |i| parent.join(format!(".weekend-same-{}-23-{i}", std::process::id()));
        for i in 0..100 {
            fs::write(name(i), i.to_string())?;
        }
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                FIXED_TICK.set(None);
            }
        }
        let _guard = Reset;
        let delta = std::time::Duration::from_nanos(23);
        FIXED_TICK.set(Some(UNIX_EPOCH + delta));
        let collision = Scratch::new(parent, "same");
        assert_eq!(
            collision.err().map(|e| e.to_string()).as_deref(),
            Some("could not create owned temporary directory")
        );
        fs::remove_file(name(1))?;
        let next = Scratch::new(parent, "same");
        assert!(next.is_ok());
        let next = next?;
        assert_eq!(next.path(), name(1));
        drop(next);
        assert!(!name(1).exists());
        for i in (0..100).filter(|&i| i != 1) {
            assert_eq!(fs::read_to_string(name(i))?, i.to_string());
        }
        let invalid = Scratch::new(parent, &"x".repeat(300));
        assert!(invalid.err().is_some_and(|e| e.is::<std::io::Error>()));
        FIXED_TICK.set(Some(UNIX_EPOCH - delta));
        let early = Scratch::new(parent, "clock");
        assert!(
            early
                .err()
                .is_some_and(|e| e.is::<std::time::SystemTimeError>())
        );
        Ok(())
    }

    #[test]
    fn qualification_inventory_prunes_nested_builds_and_only_exact_names() -> Result<()> {
        let tmp = Scratch::new(&env::temp_dir(), "skip-paths")?;
        let root = tmp.path();
        fs::create_dir_all(root.join("nested/cargo-target"))?;
        fs::write(root.join("nested/cargo-target/data"), "build")?;
        fs::write(root.join("nested/cargo-target-old"), "ordinary")?;
        let build = "nested/cargo-target/data";
        let other = "nested/cargo-target-old";
        for (skip, expected) in [
            (vec![], vec![build, other]),
            (vec!["cargo-target"], vec![other]),
            (vec!["nested/cargo-target"], vec![other]),
            (vec!["cargo-target-old"], vec![build, other]),
            (vec!["nested"], vec![]),
        ] {
            let inventory = qualification_inventory(root, &skip)?;
            let files: BTreeMap<_, _> = expected
                .into_iter()
                .map(|name| (name.to_owned(), sha(&root.join(name)).unwrap()))
                .collect();
            assert_eq!(inventory, files);
        }
        Ok(())
    }

    #[test]
    fn bounded_capture_accepts_utf8_values_without_recording_them() -> Result<()> {
        let tmp = Scratch::new(&env::temp_dir(), "capture-value")?;
        let mut run = Run::new(tmp.path().into());
        run.env = BTreeMap::from([(path("MESSAGE"), path("fixture ✓"))]);
        let result = run.bounded_capture(&cmd(["/bin/sh", "-c", r#"printf '%s' "$MESSAGE""#]), 5.);
        assert_eq!(result.ok().as_deref(), Some("fixture ✓"));
        assert_eq!(run.commands.len(), 1);
        assert!(
            !serde_json::json!(run.commands)
                .to_string()
                .contains("fixture")
        );
        Ok(())
    }

    #[test]
    fn bounded_capture_rejects_invalid_environment_and_output_at_distinct_boundaries() -> Result<()>
    {
        let tmp = Scratch::new(&env::temp_dir(), "bounded-encoding")?;
        let mut run = Run::new(tmp.path().into());
        run.log_dir = Some(tmp.path().into());
        let log = tmp.path().join("checks.log");
        let bad = OsString::from_vec(vec![0xff]);
        let command = cmd(["/bin/sh", "-c", r#"printf '\377'"#]);
        for (name, value, expected) in [
            (bad.clone(), path("ok"), "UTF-8 env name"),
            (path("key"), bad, "UTF-8 env value"),
        ] {
            run.env = BTreeMap::from([(name, value)]);
            assert_eq!(
                run.bounded_capture(&command, 5.).unwrap_err().to_string(),
                expected
            );
            assert!(!log.exists());
        }
        run.env.clear();
        let err = run.bounded_capture(&command, 5.).unwrap_err();
        assert!(err.is::<std::string::FromUtf8Error>());
        assert_eq!(fs::read(log)?, [0xff]);
        Ok(())
    }
    #[test]
    fn empty_scratch_cleanup_and_explicit_retention_are_idempotent() -> Result<()> {
        let tmp = Scratch::new(&env::temp_dir(), "scratch-contract")?;
        let mut inner = Scratch::new(tmp.path(), "inner")?;
        inner.close()?;
        inner.close()?;
        assert!(!inner.path().exists());
        let mut kept = Scratch::new(tmp.path(), "keep")?;
        let dir = kept.path().to_owned();
        kept.keep();
        kept.close()?;
        drop(kept);
        assert!(dir.is_dir());
        let file = tmp.path().join("file");
        fs::write(&file, "untouched")?;
        assert!(Scratch::new(&file, "invalid").is_err());
        assert_eq!(fs::read_to_string(file)?, "untouched");
        Ok(())
    }

    #[test]
    fn inventories_distinguish_nested_manifests_nonfiles_and_pruned_builds() -> Result<()> {
        // Keep the Unix socket address below sockaddr_un on both hosts.
        let tmp = Scratch::new(Path::new("/tmp"), "inventory")?;
        let root = tmp.path();
        fs::create_dir_all(root.join("docs/cargo-target"))?;
        for file in [
            "manifest.json",
            "docs/manifest.json",
            "docs/cargo-target/log",
            "cargo-target-copy",
        ] {
            fs::write(root.join(file), file)?;
        }
        let socket = root.join("channel");
        let listener = std::os::unix::net::UnixListener::bind(&socket)?;
        let hashed = hash_tree(root)?;
        assert_eq!(hashed.len(), 3);
        assert_eq!(
            hashed["docs/manifest.json"],
            sha(&root.join("docs/manifest.json"))?
        );
        assert!(!hashed.contains_key("channel") && !hashed.contains_key("manifest.json"));
        assert!(qualification_inventory(root, &[]).is_err());
        drop(listener);
        fs::remove_file(socket)?;
        for (skip, nested, pruned) in [
            (vec![], true, true),
            (vec!["docs"], false, false),
            (vec!["cargo-target"], true, false),
        ] {
            let inventory = qualification_inventory(root, &skip)?;
            assert_eq!(inventory.contains_key("docs/manifest.json"), nested);
            assert_eq!(inventory.contains_key("docs/cargo-target/log"), pruned);
            assert!(
                inventory.contains_key("cargo-target-copy")
                    && inventory.contains_key("manifest.json")
            );
        }
        let blocked = Scratch::new(root, "invalid\0name");
        assert!(blocked.is_err_and(|e| {
            e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::InvalidInput)
        }));
        Ok(())
    }
}

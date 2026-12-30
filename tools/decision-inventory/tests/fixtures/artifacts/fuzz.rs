#[cfg(all(test, unix))]
pub(crate) mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    thread_local! { static SCRIPTED_LINUX: std::cell::Cell<bool> = const {std::cell::Cell::new(false)}; }
    pub(super) fn linux() -> bool {
        SCRIPTED_LINUX.get() || cfg!(target_os = "linux")
    }

    #[test]
    fn offline_ext4_reports_bind_both_targets_to_the_retired_runtime_and_archive() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "runtime-source")?;
        let runtime = Scratch::new(&std::env::temp_dir(), "runtime-parent")?;
        let root = tmp.path();
        let mut driver = transcript(root)?;
        let bin = root.join("bin");
        script(
            &bin.join("git"),
            r#"case "$1" in
rev-parse) printf aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ;;
status) : ;;
ls-tree) printf '100644 blob fixture' ;;
-c) test "$7" = --output; printf archive > "$8" ;;
*) exit 5 ;;
esac"#,
        )?;
        script(
            &bin.join("tar"),
            r#"test "$1" = -xf; test "$3" = -C
exec /bin/cp -R "$FIXTURE/src" "$FIXTURE/tools" "$FIXTURE/fuzz" "$FIXTURE/Cargo.toml" "$4""#,
        )?;
        script(
            &bin.join("findmnt"),
            r#"test "$1 $2" = '--json --target'
test -d "$3"
printf '{"filesystems":[{"source":"fixture","target":"/","fstype":"ext4","options":"rw"}]}'"#,
        )?;
        let source = "a".repeat(40);
        let out = root.join("receipt");
        let mut opts = options(&out, &[]);
        opts.linux_ext4_runtime = Some(runtime.path().into());
        SCRIPTED_LINUX.set(true);
        let status = run(&driver, opts);
        SCRIPTED_LINUX.set(false);
        assert!(status.is_ok(), "{status:?}");
        let evidence: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(evidence["runtime"]["admitted"], true);
        assert_eq!(evidence["runtime"]["cleanup_verified"], true);
        assert_eq!(fs::read_dir(runtime.path())?.count(), 0);
        let directory = evidence["runtime"]["directory"].as_str().unwrap();
        assert!(Path::new(directory).starts_with(runtime.path()));
        assert_eq!(evidence["targets"].as_array().unwrap().len(), 2);
        for row in evidence["targets"].as_array().unwrap() {
            assert_eq!(row["command"][0], "/usr/bin/env");
            assert_eq!(row["command"][1], format!("TMPDIR={directory}"));
        }
        let archive = verify_campaign(&mut driver, &source, &out);
        assert!(archive.is_ok(), "{archive:?}");
        let tree = Path::new(driver.commands.last().unwrap()[4].as_str().unwrap());
        assert!(!tree.parent().unwrap().exists());
        fs::write(out.join("dirty.stdout.log"), "x")?;
        assert!(verify(&out, &source, root).is_err());
        Ok(())
    }

    #[test]
    fn failed_command_with_a_positive_run_count_is_still_rejected() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "failed-command")?;
        let root = temp.path();
        let driver = transcript(root)?;
        script(
            &root.join("bin/cargo"),
            r#"if [ "$1" = fuzz ]; then printf fixture; exit; fi
printf 'Done 4 runs in 1 second(s)\n'
exit 7"#,
        )?;
        let out = root.join("proof");
        assert!(run(&driver, options(&out, &["b"])).is_err());
        let evidence: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        let row = &evidence["targets"][0];
        assert_eq!(row["status"], 7);
        assert_eq!(row["completed_runs"], 4);
        assert_eq!(row["artifacts_empty"], true);
        assert_eq!(row["passed"], false);
        Ok(())
    }

    fn options(output: &Path, targets: &[&str]) -> Options {
        Options {
            targets: targets.iter().map(|t| t.to_string()).collect(),
            runs: 12,
            seconds: 2,
            rss_mb: 64,
            max_len: 40,
            seed: 123,
            toolchain: "fixture".into(),
            output: Some(output.into()),
            build_directory: "target/build".into(),
            linux_ext4_runtime: None,
        }
    }
    // Both transcripts are bound to the same input tree. No native benchmark
    // or diagnostic target is launched by the delivery or bundle fixtures.
    pub(crate) fn receipts(root: &Path) -> Result<(Run, String)> {
        let driver = transcript(root)?;
        fs::write(root.join("Cargo.toml"), "[package]\nrust-version='1.100'\n")?;
        fs::write(root.join("Cargo.lock"), "locked")?;
        fs::write(root.join("tools/benchmark.rs"), "benchmark")?;
        let revision = "a".repeat(40);
        script(
            &root.join("bin/git"),
            r#"case "$1" in
rev-parse) printf aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ;;
status) : ;;
ls-tree) printf '100644 blob fixture' ;;
-c) test "$7" = --output; printf archive > "$8" ;;
*) exit 5 ;;
esac"#,
        )?;
        script(
            &root.join("bin/tar"),
            r#"test "$1" = -xf; test "$3" = -C
exec /bin/cp -R "$FIXTURE/src" "$FIXTURE/tools" "$FIXTURE/fuzz" "$FIXTURE/Cargo.toml" "$FIXTURE/Cargo.lock" "$4""#,
        )?;
        let receipts = root.join("receipts");
        run(&driver, options(&receipts.join("fuzz"), &[]))?;
        crate::benchmark::tests_workloads::compact_receipt(
            &receipts.join("benchmark"),
            root,
            &revision,
        )?;
        Ok((driver, revision))
    }

    fn transcript(root: &Path) -> Result<Run> {
        let driver = fixture(root)?;
        fs::create_dir_all(root.join("fuzz/seeds/a"))?;
        fs::write(root.join("fuzz/seeds/a/seed"), "example")?;
        fs::write(root.join("fuzz/Cargo.lock"), "lock")?;
        fs::write(
            root.join("fuzz/Cargo.toml"),
            "[[bin]]\nname='a'\n[[bin]]\nname='b'\n",
        )?;
        script(
            &root.join("bin/cargo"),
            r#"if [ "$1" = fuzz ]; then test "$2" = --version; printf fixture;exit;fi
test "$1 $2 $3 $4 $5 $6" = '+fixture fuzz run --sanitizer address --target-dir'
test "$7" = "$FIXTURE/target/build"
test -d "$9"
case "$8" in
a) test -f "${10}/seed";printf 'Done 4 runs in 1 second(s)\n';shift ;;
b) printf 'Done 5 runs in 1 second(s)\n' >&2 ;;
*) exit 1 ;;
esac
shift 9
test "$1 $2 $3 $4 $5 $6 $7" = '-- -runs=12 -max_total_time=2 -rss_limit_mb=64 -max_len=40 -seed=123 -timeout=10'"#,
        )?;
        Ok(driver)
    }

    #[test]
    fn synthetic_target_transcripts_distinguish_requested_and_completed_runs() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "target-counts")?;
        let root = tmp.path();
        let driver = transcript(root)?;
        let out = root.join("receipt");
        for targets in [&["a", "a"][..], &["unknown"]] {
            assert_eq!(
                run(&driver, options(&out, targets))
                    .unwrap_err()
                    .to_string(),
                "unknown or duplicate target"
            );
            assert!(!out.exists());
        }
        run(&driver, options(&out, &[]))?;
        let report: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(report["passed"], true);
        let rows = report["targets"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for (row, (name, count)) in rows.iter().zip([("a", 4), ("b", 5)]) {
            assert_eq!(row["name"], name);
            assert_eq!(row["completed_runs"], count);
            assert_eq!(row["artifacts_empty"], true);
            assert_eq!(row["passed"], true);
            assert_eq!(
                fs::read_to_string(out.join(name).join("run.log"))?,
                format!("Done {count} runs in 1 second(s)\n")
            );
        }
        Ok(())
    }

    #[test]
    fn input_drift_invalidates_an_otherwise_successful_target() -> Result<()> {
        for (file, source, seeds, lock) in [
            ("src/lib.rs", true, false, false),
            ("fuzz/seeds/a/seed", false, true, false),
            // The source inventory includes Cargo.lock independently of the explicit pin.
            ("fuzz/Cargo.lock", true, false, true),
        ] {
            let tmp = Scratch::new(&std::env::temp_dir(), "target-drift")?;
            let root = tmp.path();
            let driver = transcript(root)?;
            script(
                &root.join("bin/cargo"),
                &format!(
                    r#"if [ "$1" = fuzz ]; then printf fixture;exit;fi
printf changed > "$FIXTURE/{file}"
printf 'Done 4 runs in 1 second(s)\n'"#
                ),
            )?;
            let out = root.join("receipt");
            assert!(run(&driver, options(&out, &["a"])).is_err());
            let report: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
            let row = &report["targets"][0];
            assert_eq!(row["status"], 0);
            assert_eq!(row["completed_runs"], 4);
            assert_eq!(row["artifacts_empty"], true);
            assert_eq!(row["source_changed"], source);
            assert_eq!(row["seeds_changed"], seeds);
            assert_eq!(row["lockfile_changed"], lock);
            assert_eq!(row["passed"], false);
            assert_eq!(report["passed"], false);
        }
        Ok(())
    }

    #[test]
    fn clean_exit_cannot_hide_an_artifact_or_zero_completed_runs() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "target-failure")?;
        let root = tmp.path();
        let driver = transcript(root)?;
        let out = root.join("receipt");
        script(
            &root.join("bin/cargo"),
            r#"if [ "$1" = fuzz ]; then printf fixture;exit;fi
case "$8" in
a) printf 'Done 0 runs in 1 second(s)\n' ;;
b) printf 'Done 2 runs in 1 second(s)\n'; printf residue > "$9/../artifacts/residue" ;;
esac"#,
        )?;
        let err = run(&driver, options(&out, &["b", "a"])).unwrap_err();
        assert!(
            err.to_string().contains("one or more fuzz targets failed"),
            "{err}"
        );
        let report: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(report["passed"], false);
        let rows = report["targets"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for (row, (name, count, empty)) in rows.iter().zip([("b", 2, false), ("a", 0, true)]) {
            assert_eq!(row["name"], name);
            assert_eq!(row["status"], 0);
            assert_eq!(row["completed_runs"], count);
            assert_eq!(row["artifacts_empty"], empty);
            assert_eq!(row["passed"], false);
        }
        Ok(())
    }

    #[test]
    fn a_replayed_campaign_requires_the_second_stream_dirty_log_and_last_target() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "fuzz-records")?;
        let tree = tmp.path();
        let (_, revision) = receipts(tree)?;
        let root = tree.join("receipts/fuzz");
        let evidence = crate::delivery::read_json(&root.join("evidence.json"))?;
        let commands = evidence["commands"].as_array().unwrap();
        let check = || successful_command(&root, commands, "source");
        assert_eq!(check()?["stderr"], "source.stderr.log");
        let stderr = root.join("source.stderr.log");
        fs::write(&stderr, "x")?;
        assert_eq!(
            check().err().map(|e| e.to_string()).as_deref(),
            Some("fuzz command transcript mismatch source")
        );
        fs::write(stderr, "")?;

        let replay = || verify(&root, &revision, tree);
        let result = replay()?;
        assert_eq!(result["targets"]["a"]["completed_runs"], 4);
        assert_eq!(result["targets"]["b"]["completed_runs"], 5);

        // Keep byte counts and the process report consistent. The identity
        // comparison must still reject a nonempty dirty transcript.
        let mut changed = evidence;
        let row = changed["commands"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|r| r["name"] == "dirty")
            .unwrap();
        row["supervision"]["stdout_bytes"] = json!(1);
        fs::write(
            root.join("dirty.process.json"),
            row["supervision"].to_string(),
        )?;
        fs::write(root.join("dirty.stdout.log"), "x")?;
        fs::write(root.join("evidence.json"), changed.to_string())?;
        assert_eq!(
            replay().err().map(|e| e.to_string()).as_deref(),
            Some("fuzz identity transcript mismatch")
        );
        Ok(())
    }

    #[test]
    fn offline_lock_drift_after_source_inventory_invalidates_a_complete_run() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "target-late-lock")?;
        let root = tmp.path();
        let driver = transcript(root)?;
        let out = root.join("receipt");
        let lock = root.join("fuzz/Cargo.lock");
        LATE_LOCK.set(Some(lock.clone()));
        let outcome = run(&driver, options(&out, &["a"]));
        assert_eq!(fs::read_to_string(lock)?, "changed after inventory");
        let report: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        let row = &report["targets"][0];
        assert_eq!(row["status"], 0);
        assert_eq!(row["completed_runs"], 4);
        assert_eq!(row["artifacts_empty"], true);
        assert_eq!(row["source_changed"], false);
        assert_eq!(row["seeds_changed"], false);
        assert_eq!(row["lockfile_changed"], true);
        assert_eq!(row["passed"], false);
        assert_eq!(report["passed"], false);
        assert!(outcome.is_err());
        Ok(())
    }
}

// A file can change between the source inventory and the separate lockfile
// read. Change only the scratch file registered by this exact fixture.
#[cfg(all(test, unix))]
thread_local! {
    static LATE_LOCK: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}
#[cfg(all(test, unix))]
fn pin(file: &Path) -> Result<String> {
    if let Some(expected) = LATE_LOCK.take() {
        assert_eq!(file, expected);
        fs::write(file, "changed after inventory")?;
    }
    sha(file)
}

#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};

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
}

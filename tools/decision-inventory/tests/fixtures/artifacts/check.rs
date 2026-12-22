#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use serde_json::json;
    // Resolve the ABI command from this fixture's private PATH instead of
    // spawning the test runner recursively.
    pub(super) fn tool() -> std::io::Result<std::path::PathBuf> {
        Ok("check-abi".into())
    }

    #[test]
    fn both_profiles_run_all_examples_and_retire_distinct_scratch_paths() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "check-complete")?;
        let root = tmp.path();
        let mut runner = fixture(root)?;
        script(
            &root.join("bin/cargo"),
            r#"case "$1" in
fmt|clippy|test|build|run) : ;;
*) exit 1 ;;
esac"#,
        )?;
        script(
            &root.join("bin/check-abi"),
            r#"test "$1" = abi-smoke
printf '%s\n' "$2" >>"$FIXTURE/libraries""#,
        )?;
        let status = run(&mut runner, Platform::Windows, true, false);
        assert!(status.is_ok(), "{status:?}");
        let rows = &runner.commands;
        assert_eq!(rows.len(), 24);
        assert_eq!(rows[0][1], "fmt");
        assert_eq!(rows[1][1], "clippy");
        let libraries = std::fs::read_to_string(root.join("libraries"))?;
        let mut paths = Vec::new();
        for (i, mode) in ["debug", "release"].into_iter().enumerate() {
            let start = 2 + i * 11;
            let commands = &rows[start..start + 11];
            assert_eq!(commands[0][1], "test");
            assert_eq!(commands[1].as_array().unwrap().last().unwrap(), "demo");
            assert_eq!(commands[2][3], "--manifest-path");
            for (idx, example) in ["memory", "raw_tasks", "simulated", "typed"]
                .into_iter()
                .enumerate()
            {
                assert_eq!(commands[idx + 3][4], example);
            }
            assert_eq!(commands[7][1], "build");
            let library = root.join("target").join(mode).join("weekend_db.dll");
            assert_eq!(commands[8], json!(["check-abi", "abi-smoke", library]));
            assert_eq!(libraries.lines().nth(i), library.to_str());
            for (k, row) in commands.iter().enumerate().filter(|(k, _)| *k != 8) {
                assert_eq!(
                    row.as_array().unwrap().contains(&json!("--release")),
                    i == 1,
                    "{mode} {k}"
                );
            }
            for (k, name) in ["rust.db", "typed.db"].into_iter().enumerate() {
                let arg = commands[k + 9].as_array().unwrap().last().unwrap();
                let path = Path::new(arg.as_str().unwrap());
                assert_eq!(path.file_name(), Some(OsStr::new(name)));
                let parent = path.parent().unwrap();
                assert!(!parent.exists());
                paths.push(parent);
            }
        }
        assert_eq!(paths[0], paths[1]);
        assert_eq!(paths[2], paths[3]);
        assert_ne!(paths[1], paths[2]);
        Ok(())
    }

    #[test]
    fn relative_paths_preserve_every_parent_and_destination_component() {
        assert_eq!(
            relative(
                Path::new("/src/examples/odin"),
                Path::new("/src/build/debug/lib.dylib")
            ),
            OsStr::new("../../build/debug/lib.dylib")
        );
    }
    #[test]
    fn failed_prelude_or_first_profile_prevents_further_checks() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "check-stop")?;
        let root = tmp.path();
        let mut driver = fixture(root)?;
        script(
            &root.join("bin/cargo"),
            // If a mutation skips the requested stop, fail at the very
            // next command. Never reach the self-executing ABI check.
            r#"case "$STOP:$1" in
    "$1:$1") exit 17 ;;
    clippy:fmt|test:fmt|test:clippy|run:fmt|run:clippy|run:test) exit 0 ;;
    *) exit 18 ;;
esac"#,
        )?;
        let expected = [
            json!(["cargo", "fmt", "--all", "--check"]),
            json!([
                "cargo",
                "clippy",
                "--offline",
                "--workspace",
                "--all-features",
                "--all-targets",
                "--",
                "-D",
                "warnings"
            ]),
            json!([
                "cargo",
                "test",
                "--offline",
                "--workspace",
                "--all-features"
            ]),
            json!([
                "cargo",
                "run",
                "--offline",
                "-p",
                "weekend-tasks",
                "--",
                "demo"
            ]),
        ];
        for (index, name) in ["fmt", "clippy", "test", "run"].into_iter().enumerate() {
            driver.commands.clear();
            driver.env.insert(path("STOP"), path(name));
            let err = run(&mut driver, Platform::Linux, true, false).unwrap_err();
            assert!(err.to_string().contains("exit status: 17"), "{err}");
            assert_eq!(driver.commands, expected[..=index]);
        }
        Ok(())
    }
}

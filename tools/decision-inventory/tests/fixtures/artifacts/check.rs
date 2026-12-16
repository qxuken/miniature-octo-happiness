#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use serde_json::json;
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

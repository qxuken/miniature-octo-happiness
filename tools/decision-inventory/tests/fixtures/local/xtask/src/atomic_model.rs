#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;

    #[test]
    fn default_model_tools_start_with_the_subcommand_and_no_override() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "model-default")?;
        let root = tmp.path();
        let mut driver = fixture(root)?;
        driver.env.remove(&path("MODEL_TOOLCHAIN"));
        script(
            &root.join("bin/rustc"),
            r#"test "$*" = '-vV'; printf default"#,
        )?;
        script(
            &root.join("bin/cargo"),
            r#"test "$*" = 'run --locked --manifest-path tools/atomic-model/Cargo.toml --bin weekend-atomic-model --'
exit 4"#,
        )?;
        let output = root.join("receipts");
        let result = run(
            &driver,
            Options {
                output: output.clone(),
                toolchain: None,
            },
        );
        assert!(result.is_err());
        let report: serde_json::Value =
            serde_json::from_slice(&std::fs::read(output.join("evidence.json"))?)?;
        assert_eq!(report["rustc"], "default");
        assert_eq!(report["passed"], false);
        let last = report["commands"].as_array().unwrap().last().unwrap();
        assert_eq!(last["name"], "weekend-atomic-model-baseline");
        assert_eq!(last["exit_code"], 4);
        Ok(())
    }
}

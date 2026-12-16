#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;
    use serde_json::{Value, json};
    use std::fs;

    // This transcript tests the controller. No model binary is run.
    #[test]
    fn both_models_require_their_own_failures_under_the_selected_toolchain() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "model-receipts")?;
        let root = tmp.path();
        let mut driver = fixture(root)?;
        let bin = root.join("bin");
        script(
            &bin.join("rustc"),
            r#"test "$1 $2" = '+local -vV'; printf local"#,
        )?;
        script(
            &bin.join("cargo"),
            r#"test "$1 $2 $3" = '+local run --locked'
test "$CARGO_INCREMENTAL" = 0
test "$6 $8" = '--bin --'
case "$7:${9-}" in
weekend-atomic-model:|weekend-atomic-model:--ffi-handles|budget:) exit 0 ;;
weekend-atomic-model:--broken-shared-release) echo "final owner must observe earlier owners' accesses" >&2 ;;
weekend-atomic-model:--broken-ffi-reservation|weekend-atomic-model:--broken-ffi-rollback)
    echo 'only successful handle reservations may survive quiescence' >&2 ;;
budget:--broken-admission) echo 'no released reservation may be forgotten' >&2 ;;
budget:--broken-sampling) echo 'observed peak must not decrease' >&2 ;;
*) exit 9 ;;
esac
exit 1"#,
        )?;
        driver.env.insert(path("MODEL_TOOLCHAIN"), path("local"));
        let output = root.join("receipts");
        let result = run(
            &driver,
            Options {
                output: output.clone(),
                toolchain: None,
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let report: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(report["passed"], true);
        assert_eq!(report["rustc"], "local");
        let rows = report["commands"].as_array().unwrap();
        assert_eq!(rows.len(), 11);
        assert_eq!(
            rows.iter()
                .skip(3)
                .map(|row| &row["exit_code"])
                .collect::<Vec<_>>(),
            json!([0, 1, 0, 1, 1, 0, 1, 1])
                .as_array()
                .unwrap()
                .iter()
                .collect::<Vec<_>>()
        );
        assert_eq!(
            rows.last().unwrap()["expected_assertion"],
            "observed peak must not decrease"
        );
        Ok(())
    }

    #[test]
    fn successful_exit_from_a_broken_model_stops_the_campaign() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "model-survivor")?;
        let root = tmp.path();
        let mut driver = fixture(root)?;
        driver.env.insert(path("MODEL_TOOLCHAIN"), path("unused"));
        script(
            &root.join("bin/rustc"),
            r#"test "$1" = +chosen; printf chosen"#,
        )?;
        script(&root.join("bin/cargo"), "exit 0")?;
        let output = root.join("receipts");
        assert!(
            run(
                &driver,
                Options {
                    output: output.clone(),
                    toolchain: Some("chosen".into())
                }
            )
            .is_err()
        );
        let report: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(report["passed"], false);
        let last = report["commands"].as_array().unwrap().last().unwrap();
        assert_eq!(last["name"], "weekend-atomic-model-broken-shared-release");
        assert_eq!(last["exit_code"], 0);
        assert_eq!(last["passed"], false);
        Ok(())
    }
}

#[cfg(test)]
mod tests_artifacts {
    use super::*;

    #[test]
    fn compiler_messages_and_libtest_must_agree_on_the_selected_binary() -> Result<()> {
        let case = windows_cases()?.cases.remove(0);
        let test = &case.test;
        let ok = format!(
            "running 1 test\ntest {test} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 135 filtered out; finished in 0.00s"
        );
        let fail = format!(
            "running 1 test\ntest {test} ... FAILED\n{}\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 135 filtered out; finished in 0.00s",
            assertion(&case)?
        );
        let pass = Report {
            exit: Some(0),
            cleanup_verified: true,
            ..Default::default()
        };
        let rejected = Report {
            exit: Some(101),
            cleanup_verified: true,
            ..Default::default()
        };
        for (stdout, report, changed) in [(&ok, &pass, false), (&fail, &rejected, true)] {
            let clean = r#"{"reason":"compiler-message","message":{"level":"warning"}}
{"reason":"build-finished","success":true}"#;
            assert!(qualifies(report, stdout, clean, &case, changed));
            for diagnostic in [
                "running 0 tests",
                "error: failed to compile",
                "error[E0425]: missing item",
                r#"{"reason":"compiler-message","message":{"level":"error"}}"#,
                r#"{"reason":"build-finished","success":false}"#,
            ] {
                assert!(
                    !qualifies(report, stdout, diagnostic, &case, changed),
                    "{diagnostic}"
                );
                assert!(!verdict(
                    &format!("{diagnostic}\n{stdout}"),
                    "",
                    &case,
                    changed
                ));
            }
            assert!(!qualifies(report, stdout, clean, &case, !changed));
        }
        assert!(verdict(
            &fail,
            "error: test failed, to rerun pass --lib",
            &case,
            true
        ));
        assert!(!verdict(
            &format!("{}\n{fail}", assertion(&case)?),
            "",
            &case,
            true
        ));
        Ok(())
    }

    #[test]
    fn cargo_selection_needs_one_test_executable_with_the_right_target_kind() -> Result<()> {
        let lib = windows_cases()?.cases.remove(0);
        let bin = coordinator_cases()?.cases.remove(0);
        for (case, name, kind) in [
            (&lib, "weekend_db", json!(["rlib", "cdylib"])),
            (&bin, bin.test.as_str(), json!(["bin"])),
        ] {
            let selected = json!({"reason":"compiler-artifact","profile":{"test":true},
                "target":{"name":name,"kind":kind},"executable":"selected.exe"});
            let mut candidates = vec!["not JSON".to_owned()];
            for (key, value) in [
                ("profile", json!({"test":false})),
                ("reason", json!("build-finished")),
                ("target", json!({"name":name,"kind":["example"]})),
                ("target", json!({"name":"another","kind":kind})),
                ("executable", Value::Null),
            ] {
                let mut other = selected.clone();
                other["executable"] = json!("ignored.exe");
                other[key] = value;
                candidates.push(other.to_string());
            }
            assert!(artifact_path(&candidates.join("\n"), case).is_err());
            candidates.push(selected.to_string());
            let picked = artifact_path(&candidates.join("\n"), case);
            assert_eq!(picked.as_deref().ok(), Some(Path::new("selected.exe")));
            let mut duplicate = selected.clone();
            duplicate["executable"] = json!("duplicate.exe");
            candidates.push(duplicate.to_string());
            assert!(artifact_path(&candidates.join("\n"), case).is_err());
        }
        Ok(())
    }
}

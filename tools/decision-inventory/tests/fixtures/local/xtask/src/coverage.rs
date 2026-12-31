#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn each_mode_and_calibration_case_has_its_own_contract() {
        for (mode, name, metric) in [
            (Mode::Line, "line", "lines"),
            (Mode::Branch, "branch", "branches"),
            (Mode::Condition, "condition", "branches"),
            (Mode::Mcdc, "mcdc", "mcdc"),
        ] {
            assert_eq!(mode.name(), name);
            assert_eq!(mode.metric(), metric);
        }
        for (case, branches, expected) in [
            ("partial", 2, 0),
            ("branch-complete", 6, 2),
            ("complete", 6, 3),
        ] {
            for covered in 0..=3 {
                let totals = json!({"branches":{"count":6,"covered":branches},"mcdc":{"count":3,"covered":covered}});
                assert_eq!(
                    validate_calibration(&totals, Mode::Mcdc, case).is_ok(),
                    covered == expected
                );
            }
        }
    }
    #[cfg(unix)]
    #[test]
    fn failed_calibration_restores_or_removes_the_private_profile_path() -> Result<()> {
        use crate::coverage::tests_artifacts::{fixture, script};
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "profile-restore")?;
        let root = tmp.path();
        let run = fixture(root)?;
        script(&root.join("bin/calibration"), "exit 17")?;
        for (dir, old) in [("new", None), ("existing", Some(path("inherited.profraw")))] {
            let mut c = Campaign::detached(&run, &root.join(dir), "offline calibration")?;
            let key = path("LLVM_PROFILE_FILE");
            c.env.remove(&key);
            if let Some(v) = &old {
                c.env.insert(key.clone(), v.clone());
            }
            let unreachable = root.join("unused");
            let result = calibrate(
                &mut c,
                &cmd(["rustc"]),
                &[],
                &unreachable,
                &unreachable,
                Mode::Branch,
            );
            assert!(result.is_err());
            let last = c.evidence["commands"].as_array().unwrap().last().unwrap();
            assert_eq!(last["name"], "calibration-partial");
            assert_eq!(last["exit_code"], 17);
            assert_eq!(c.env.get(&key), old.as_ref());
        }
        Ok(())
    }
}

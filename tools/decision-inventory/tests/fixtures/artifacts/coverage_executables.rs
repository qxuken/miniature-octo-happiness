#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::{coverage::tests_artifacts::fixture, support::Scratch};

    #[test]
    fn only_selected_test_binaries_contribute_a_parent_profile() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "executable-inventory")?;
        let root = temp.path();
        let driver = fixture(root)?;
        run(
            &driver,
            Options {
                output: "proof".into(),
                toolchain: "fixture".into(),
                mode: BranchMode::Condition,
                select: vec!["sample::driver".to_owned()],
                timeout: 5,
            },
        )?;
        let proof: Value = serde_json::from_slice(&fs::read(root.join("proof/evidence.json"))?)?;
        assert_eq!(proof["status"], "completed-separated-reports");
        assert_eq!(proof["artifacts"].as_array().unwrap().len(), 2);
        assert_eq!(proof["artifacts"][0]["selected"], false);
        assert_eq!(
            proof["artifacts"][0]["unqualified_reason"],
            "not an eligible libtest artifact"
        );
        assert_eq!(proof["artifacts"][1]["selected"], true);
        assert_eq!(proof["results"].as_array().unwrap().len(), 1);
        let result = &proof["results"][0];
        assert_eq!(result["status"], "measured-parent-object");
        assert_eq!(result["tests_passed"], 2);
        assert_eq!(result["measured_files"], json!(["src/lib.rs"]));
        assert_eq!(result["parent_profiles"][0]["pid"], result["pid"]);
        assert_eq!(result["child_profiles_unqualified"], json!([]));
        assert_eq!(
            result["totals_for_this_object_only"]["branches"]["covered"],
            4
        );
        assert_eq!(
            result["profile_sha256"],
            sha(&root.join("proof/object-000/parent.profdata"))?
        );
        assert_eq!(proof["build_profiles_unqualified"], json!([]));
        Ok(())
    }

    #[test]
    fn empty_profiles_remain_unqualified_and_child_launches_stay_separate() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "profile-selection")?;
        let root = temp.path();
        let driver = fixture(root)?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "synthetic coverage")?;
        let object = root.join("bin/driver");
        let item = json!({"object":object,"object_sha256":sha(&object)?,"cwd":root,"label":"xtask::commands"});
        let llvm = root.join("lib/rustlib/fixture/bin");
        c.evidence["exclusions"] = json!("");
        c.env.insert(path(child_coverage::ENV), path("saved"));
        c.env.insert(path("LLVM_PROFILE_FILE"), path("original"));
        c.env.insert(path("LAUNCH"), path("yes"));
        let row = execute(&mut c, &item, 0, &llvm, 5)?;
        assert_eq!(row["status"], "measured-parent-object");
        assert_eq!(row["direct_launches"], json!({"1":"worker"}));
        assert_eq!(row["child_profiles_unqualified"][0]["pid"], 1);
        assert_eq!(row["child_profiles_qualified"], false);
        assert_eq!(row["parent_profiles"].as_array().unwrap().len(), 1);
        assert_eq!(row["all_raw_profiles"].as_array().unwrap().len(), 2);
        let report = fs::read_to_string(c.output.join("object-000/report.txt"))?;
        assert!(report.contains("--show-branch-summary"));
        assert_eq!(c.env[&path(child_coverage::ENV)], path("saved"));
        assert_eq!(c.env[&path("LLVM_PROFILE_FILE")], path("original"));
        c.env.insert(path("PASSED"), path("0"));
        let zero = execute(&mut c, &item, 1, &llvm, 5)?;
        assert_eq!(zero["status"], "unqualified-empty-tests");
        assert!(zero.get("profile_sha256").is_none());
        Ok(())
    }

    #[test]
    fn empty_scope_and_changed_binaries_cannot_be_measured() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "empty-production")?;
        let root = temp.path();
        let driver = fixture(root)?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "empty scope")?;
        c.evidence["exclusions"] = json!("");
        let object = root.join("bin/driver");
        let item = json!({"object":object,"object_sha256":sha(&object)?,"cwd":root,"label":"sample::driver"});
        let llvm = root.join("lib/rustlib/fixture/bin");
        fs::write(
            root.join("export"),
            r#"{"data":[{"totals":{"branches":{"count":0,"covered":0}}}]}"#,
        )?;
        let row = execute(&mut c, &item, 0, &llvm, 5)?;
        assert_eq!(row["status"], "unqualified-empty-production-scope");
        assert!(row.get("measured_files").is_none());
        let prior = c.evidence["commands"].clone();
        fs::write(&object, "altered")?;
        let rejected = execute(&mut c, &item, 1, &llvm, 5)?;
        assert_eq!(rejected["status"], "rejected");
        assert_eq!(rejected["error"], "Executable changed before execution");
        assert_eq!(c.evidence["commands"], prior);
        assert!(!c.env.contains_key(&path("LLVM_PROFILE_FILE")));
        Ok(())
    }
}

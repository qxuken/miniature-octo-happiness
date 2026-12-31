#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::{coverage::tests_artifacts::fixture, support::Scratch};

    #[test]
    fn apple_loader_leaves_ld_library_path_unchanged_and_rejects_a_malformed_search_path()
    -> Result<()> {
        use crate::coverage::tests_artifacts::script;
        for malformed in [false, true] {
            let tmp = Scratch::new(&std::env::temp_dir(), "apple-coverage")?;
            let root = tmp.path();
            let mut driver = fixture(root)?;
            driver
                .env
                .insert(path("LD_LIBRARY_PATH"), path(root.join("inherited")));
            let host = if malformed {
                "aarch64-apple-darwin:bad"
            } else {
                "aarch64-apple-darwin"
            };
            let bin = root.join("bin");
            let rustc = bin.join("rustc");
            let original = fs::read_to_string(&rustc)?;
            assert!(original.contains("host: fixture"));
            fs::write(
                &rustc,
                original.replace("host: fixture", &format!("host: {host}")),
            )?;
            fs::rename(
                root.join("lib/rustlib/fixture"),
                root.join("lib/rustlib").join(host),
            )?;
            let launcher = bin.join("inspect");
            script(
                &launcher,
                r#"printf '%s' "$LD_LIBRARY_PATH" > "$FIXTURE/loader"
exec "$FIXTURE/bin/driver""#,
            )?;
            let object = json!({"reason":"compiler-artifact","executable":launcher,"profile":{"test":true},"target":{"name":"inspect","kind":["bin"]},"package_id":"example"});
            fs::write(
                root.join("build"),
                format!("{object}\n{{\"reason\":\"build-finished\",\"success\":true}}"),
            )?;
            let result = run(
                &driver,
                Options {
                    output: "proof".into(),
                    toolchain: "fixture".into(),
                    mode: BranchMode::Branch,
                    select: vec![],
                    timeout: 5,
                },
            );
            if malformed {
                assert!(result.is_err());
                assert!(!root.join("proof/build-profiles").exists());
            } else {
                assert!(result.is_ok());
                assert_eq!(
                    PathBuf::from(fs::read_to_string(root.join("loader"))?),
                    root.join("inherited")
                );
            }
        }
        Ok(())
    }

    #[test]
    fn all_eligible_objects_receive_separate_reports_and_preserve_loader_search_order() -> Result<()>
    {
        use crate::coverage::tests_artifacts::script;
        let tmp = Scratch::new(&std::env::temp_dir(), "all-reports")?;
        let root = tmp.path();
        let mut driver = fixture(root)?;
        let original = root.join("inherited");
        driver.env.insert(path("LD_LIBRARY_PATH"), path(&original));
        let bin = root.join("bin");
        for name in ["first", "last"] {
            script(
                &bin.join(name),
                r#"printf '%s' "$LD_LIBRARY_PATH" > "$FIXTURE/search"
exec "$FIXTURE/bin/driver""#,
            )?;
        }
        let object = |name: &str| json!({"reason":"compiler-artifact","executable":bin.join(name),"profile":{"test":true},"target":{"name":name,"kind":["bin"]},"package_id":"example"});
        fs::write(
            root.join("build"),
            format!(
                "{}\n{}\n{{\"reason\":\"build-finished\",\"success\":true}}",
                object("last"),
                object("first")
            ),
        )?;
        let status = run(
            &driver,
            Options {
                output: "proof".into(),
                toolchain: "fixture".into(),
                mode: BranchMode::Branch,
                select: vec![],
                timeout: 5,
            },
        );
        assert!(status.is_ok(), "{status:?}");
        let summary: Value = serde_json::from_slice(&fs::read(root.join("proof/evidence.json"))?)?;
        assert_eq!(
            summary["flags"],
            json!(["-C", "instrument-coverage", "-Z", "coverage-options=branch"])
        );
        assert_eq!(summary["results"].as_array().unwrap().len(), 2);
        for (i, name) in ["first", "last"].into_iter().enumerate() {
            let row = &summary["results"][i];
            assert_eq!(row["label"], format!("sample::{name}"));
            assert_eq!(row["status"], "measured-parent-object");
            assert_eq!(row["parent_profiles"][0]["pid"], row["pid"]);
            let receipt: Value = serde_json::from_slice(&fs::read(
                root.join(format!("proof/object-{i:03}/evidence.json")),
            )?)?;
            assert_eq!(row, &receipt);
        }
        assert_eq!(
            std::env::split_paths(&fs::read_to_string(root.join("search"))?).collect::<Vec<_>>(),
            [
                root.join("lib/rustlib/fixture/lib"),
                root.join("proof/build/debug/deps"),
                original
            ]
        );
        Ok(())
    }
    #[test]
    fn both_branch_modes_reach_the_corresponding_coverage_mode() {
        assert!(matches!(BranchMode::Branch.mode(), Mode::Branch));
        assert!(matches!(BranchMode::Condition.mode(), Mode::Condition));
    }
    #[test]
    fn selected_label_skips_other_valid_harnesses() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "selected-report")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let build = root.join("build");
        let bytes = fs::read_to_string(&build)?.replace("\"test\":false", "\"test\":true");
        fs::write(build, bytes)?;
        let status = run(
            &driver,
            Options {
                output: "proof".into(),
                toolchain: "fixture".into(),
                mode: BranchMode::Condition,
                select: vec!["sample::driver".into()],
                timeout: 5,
            },
        );
        assert!(status.is_ok(), "{status:?}");
        let report: Value = serde_json::from_slice(&fs::read(root.join("proof/evidence.json"))?)?;
        assert_eq!(report["artifacts"][0]["eligible"], true);
        assert_eq!(report["artifacts"][0]["selected"], false);
        assert_eq!(report["artifacts"][0]["unqualified_reason"], "not selected");
        assert_eq!(report["results"].as_array().unwrap().len(), 1);
        assert_eq!(report["results"][0]["label"], "sample::driver");
        Ok(())
    }

    #[test]
    fn zero_denominator_with_a_covered_branch_is_rejected() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "bad-branches")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "impossible branch count")?;
        let binary = root.join("bin/driver");
        c.evidence["exclusions"] = json!("");
        fs::write(
            root.join("export"),
            r#"{"data":[{"totals":{"branches":{"count":0,"covered":1}}}]}"#,
        )?;
        let item = json!({"object":binary,"object_sha256":sha(&binary)?,"cwd":root,"label":"sample::driver"});
        let result = execute(&mut c, &item, 0, &root.join("lib/rustlib/fixture/bin"), 5)?;
        assert_eq!(result["status"], "rejected");
        assert!(result.get("measured_files").is_none());
        Ok(())
    }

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
        let profiles = row["all_raw_profiles"].as_array();
        assert_eq!(profiles.map(Vec::len), Some(2));
        for scope in ["parent_profiles", "child_profiles_unqualified"] {
            assert!(profiles.is_some_and(|raw| raw.contains(&row[scope][0])));
        }
        let report = fs::read_to_string(c.output.join("object-000/report.txt"))?;
        assert!(report.contains("--show-branch-summary"));
        assert_eq!(c.env.get(&path(child_coverage::ENV)), Some(&path("saved")));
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

    #[test]
    fn an_unreadable_raw_profile_inventory_rejects_an_otherwise_empty_run() -> Result<()> {
        use crate::coverage::tests_artifacts::script;
        let temp = Scratch::new(&std::env::temp_dir(), "raw-inventory")?;
        let root = temp.path();
        let driver = fixture(root)?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "profile inventory")?;
        let object = root.join("bin/driver");
        script(
            &object,
            r#"/bin/rmdir "${LLVM_PROFILE_FILE%/*}"
printf 'test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n'"#,
        )?;
        let item = json!({"object":object,"object_sha256":sha(&object)?,"cwd":root,"label":"sample::driver"});
        let result = execute(&mut c, &item, 0, &root.join("lib/rustlib/fixture/bin"), 5)?;
        assert_eq!(result["status"], "rejected");
        assert_eq!(result["test_exit"], 0);
        assert!(result.get("error").is_none());
        let missing = fs::read_dir(c.output.join("object-000/profiles")).unwrap_err();
        assert_eq!(missing.kind(), std::io::ErrorKind::NotFound);
        assert_eq!(result["all_raw_profiles_error"], missing.to_string());
        assert_eq!(
            crate::delivery::read_json(&c.output.join("object-000/evidence.json"))?,
            result
        );
        Ok(())
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn full_candidate_classifies_unsupplied_and_unreadable_evidence() {
        let tmp = Scratch::new(&std::env::temp_dir(), "candidate-gaps").unwrap();
        let src = tmp.path().join("src");
        std::fs::create_dir(&src).unwrap();
        std::fs::write(src.join("Cargo.toml"), "[package]\nrust-version='1.100'\n").unwrap();
        let mut pins = Pins {
            revision: "a".repeat(40),
            plan_sha256: "b".repeat(64),
            receipts: BTreeMap::from([("soak".to_string(), "c".repeat(64))]),
        };
        let mut index = Index::default();
        let mut manifest = json!({"base":null,"r1":{"full":true,"windows_publication":{"required":true}},"coverage":{"required":true}});
        candidate::check(&mut index, &mut pins, tmp.path(), &src, &manifest).unwrap();
        assert!(index.rejected.contains_key("soak"));
        for key in ["fuzz", "benchmark", "resource"] {
            assert!(index.missing.contains(&key));
        }
        assert!(pins.receipts.is_empty());
        assert!(!index.complete());
        manifest["base"] = json!("other");
        assert!(candidate::check(&mut index, &mut pins, tmp.path(), &src, &manifest).is_err());
    }

    #[test]
    fn delivery_requirements_follow_the_archived_plan_and_hosted_pins() -> Result<()> {
        use std::fs;
        let tmp = Scratch::new(&std::env::temp_dir(), "candidate-review")?;
        let tree = tmp.path().join("tree");
        super::super::tests_planning::tree(&tree, false);
        let commit = || -> Result<String> {
            super::super::git(&tree, &["add", "-f", "."])?;
            super::super::git(
                &tree,
                &[
                    "-c",
                    "user.email=t@localhost",
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "commit.gpgSign=false",
                    "commit",
                    "-qm",
                    "select",
                ],
            )?;
            Ok(super::super::git(&tree, &["rev-parse", "HEAD"])?
                .trim()
                .to_owned())
        };
        fs::write(tree.join("Cargo.toml"), "[package]\nrust-version='1.100'\n")?;
        let base = commit()?;
        fs::write(
            tree.join("xtask/tests/mutations.json"),
            r#"{"cases":[{"name":"r1-linux-only","file":"src/lib.rs","os":"linux"}]}"#,
        )?;
        let revision = commit()?;
        let driver = Run::new(tree.clone());
        for full in [false, true] {
            let candidate = Candidate {
                revision: revision.clone(),
                base: (!full).then(|| base.clone()),
            };
            let files = plan_for(&tree, &candidate, true)?;
            let scope = tmp.path().join(if full { "full" } else { "diff" });
            let plan = scope.join("plan");
            let input = scope.join("inputs");
            let output = scope.join("result");
            fs::create_dir_all(input.join("unix"))?;
            super::super::save(&plan, &files)?;
            let plan_sha256 = super::super::digest(&files[MANIFEST]);
            let pins=json!({"revision":revision,"plan_sha256":plan_sha256,"receipts":{"hosted_linux":"missing"}}).to_string();
            fs::write(input.join("pins.json"), &pins)?;
            let opts = Options {
                candidate,
                plan,
                plan_sha256,
                input,
                output: output.clone(),
                pins_sha256: super::super::digest(pins.as_bytes()),
                candidate_evidence: full,
            };
            let result = run(&driver, opts);
            assert!(
                matches!(&result,Err(e) if e.to_string()=="incomplete scheduled evidence"),
                "{result:?}"
            );
            let evidence = delivery::read_json(&output.join("evidence.json"))?;
            let replay = &evidence["replay"];
            assert_eq!(evidence["passed"], false);
            assert_eq!(replay["complete"], false);
            assert_eq!(replay["coverage_required"], full);
            assert_eq!(replay["publication_required"], full);
            assert_eq!(replay["candidate_evidence"] == true, full);
            assert!(replay["rejected"]["linux"].is_string());
            let missing = replay["missing"].as_array().unwrap();
            for key in [
                "coverage_mac",
                "coverage_linux",
                "publication",
                "benchmark",
                "resource",
                "fuzz",
                "soak",
                "windows-x64",
            ] {
                assert_eq!(missing.contains(&json!(key)), full, "{key}: {missing:?}");
            }
            if !full {
                assert!(missing.is_empty());
            }
        }
        Ok(())
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn candidate_replays_the_pinned_soak_before_binding_the_archived_revision() -> Result<()> {
        use crate::support::sha;
        let tmp = Scratch::new(&std::env::temp_dir(), "candidate-soak")?;
        let root = tmp.path();
        let repo = root.join("repo");
        std::fs::create_dir(&repo)?;
        let soak = root.join("soak");
        crate::soak::tests_local::archived_driver(&repo, &soak, true)?;
        let evidence = soak.join("evidence.json");
        let report = delivery::read_json(&evidence)?;
        let revision = report["engine_revision"].as_str().unwrap();
        let digest = sha(&evidence)?;
        let manifest = json!({"base":null,"r1":{"full":true,"windows_publication":{"required":true}},"coverage":{"required":true}});
        for (rev, pin, expected) in [
            (revision, digest.as_str(), None),
            (revision, "wrong", Some("soak evidence pin mismatch")),
            (
                "other",
                digest.as_str(),
                Some("workload engine or driver differs from the candidate"),
            ),
        ] {
            let mut pins = Pins {
                revision: rev.to_owned(),
                plan_sha256: "b".repeat(64),
                receipts: BTreeMap::from([("soak".to_owned(), pin.to_owned())]),
            };
            let mut index = Index::default();
            candidate::check(&mut index, &mut pins, root, &soak.join("source"), &manifest)?;
            assert_eq!(index.rejected.get("soak").map(String::as_str), expected);
            assert_eq!(index.rows.contains_key("soak"), expected.is_none());
            if expected.is_none() {
                assert_eq!(index.rows["soak"]["evidence_sha256"], digest);
                assert_eq!(index.rows["soak"]["summary"]["engine_revision"], revision);
            }
        }
        Ok(())
    }

    #[test]
    fn candidate_receipts_require_both_the_archived_tree_and_their_own_pins() -> Result<()> {
        use crate::support::sha;
        let tmp = Scratch::new(&std::env::temp_dir(), "candidate-pins")?;
        let src = tmp.path();
        let (_, revision) = crate::fuzz::tests_artifacts::receipts(src)?;
        let root = src.join("receipts");
        let manifest = json!({"base":null,"r1":{"full":true,"windows_publication":{"required":true}},"coverage":{"required":true}});
        let keys = ["benchmark", "fuzz"];
        let mut pins = Pins {
            revision,
            plan_sha256: "b".repeat(64),
            receipts: BTreeMap::new(),
        };
        for valid in [true, false] {
            let mut index = Index::default();
            for key in keys {
                let pin = sha(&root.join(key).join("evidence.json"))?;
                pins.receipts
                    .insert(key.into(), if valid { pin } else { "0".repeat(64) });
            }
            candidate::check(&mut index, &mut pins, &root, src, &manifest)?;
            assert!(pins.receipts.is_empty());
            for key in keys {
                if valid {
                    assert!(index.rows.contains_key(key), "{:?}", index.rejected);
                    assert_eq!(
                        index.rows[key]["evidence_sha256"],
                        sha(&root.join(key).join("evidence.json"))?
                    );
                } else {
                    assert_eq!(
                        index.rejected.get(key).map(String::as_str),
                        Some("campaign pin mismatch")
                    );
                }
            }
            assert!(!index.complete());
        }
        Ok(())
    }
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
            fs::create_dir_all(input.join("unix/linux"))?;
            fs::write(input.join("unix/linux/hosted.json"), "{}")?;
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
            assert_eq!(
                replay["rejected"]["linux"],
                "hosted descriptor pin mismatch"
            );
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

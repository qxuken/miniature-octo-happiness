#[cfg(all(test, target_os = "macos"))]
mod tests_workloads {
    use super::*;
    use crate::support::Scratch;
    use std::os::unix::fs::PermissionsExt;

    fn script(root: &Path, body: &str) -> PathBuf {
        let file = root.join("fixture.sh");
        fs::write(&file, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
        file
    }

    fn runner<'a>(
        binary: &'a Path,
        runs: &'a Path,
        output: &'a Path,
        source: &'a str,
    ) -> Fixture<'a> {
        Fixture {
            binary,
            runs,
            output,
            source,
            env: BTreeMap::new(),
            processes: BTreeSet::new(),
            profile: Profile::Apfs,
        }
    }

    #[test]
    fn partial_selection_requires_one_scratch_and_exact_copy_length() {
        let scratch = Scratch::new(&std::env::temp_dir(), "copy-lookup").unwrap();
        let root = scratch.path();
        let source = root.join("source.wdb");
        let target = root.join("backup.wdb");
        fs::write(&source, b"complete").unwrap();
        assert!(verified_copy(&source, &target, 9).is_err());
        assert!(!target.exists());
        assert_eq!(
            verified_copy(&source, &target, 8).unwrap(),
            sha(&source).unwrap()
        );
        assert_eq!(fs::read(&target).unwrap(), b"complete");
        for label in ["backup", "restore"] {
            assert_eq!(
                partial_path(root, label).unwrap(),
                root.join(format!("failed-{label}.wdb"))
            );
        }
        assert!(partial_path(root, "compact").is_err());
        let first = root.join(".wdb-compact-one");
        fs::write(&first, b"partial").unwrap();
        assert_eq!(partial_path(root, "compact").unwrap(), first);
        fs::write(root.join(".wdb-compact-two"), b"different").unwrap();
        assert!(partial_path(root, "compact").is_err());
        assert_eq!(fs::read(&first).unwrap(), b"partial");
    }

    #[test]
    fn phase_evidence_requires_complete_state_and_a_new_process() {
        let scratch = Scratch::new(&std::env::temp_dir(), "phase-rows").unwrap();
        let root = scratch.path();
        let runs = root.join("runs");
        fs::create_dir(&runs).unwrap();
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/resource-oracles.json")).unwrap();
        let source = fixture["source"].as_str().unwrap();
        let mut advanced = fixture["compound"]["faults"][0].clone();
        advanced["phase"] = json!("space_advanced-source");
        advanced["detail"] = json!({"fresh_process":true});
        let completion = oracle::completion("space-check", source);
        let binary = script(
            root,
            &format!(
                r#"
case "$4" in
 advanced-source) test "$5" = changed ;;
 initial-source) test "$#" = 4 ;;
 *) exit 1 ;;
esac
printf '%s\n' '{advanced}' '{completion}'
"#
            ),
        );
        let mut f = runner(&binary, &runs, root, source);
        let mut proof = json!({"commands":[],"maintenance_records":[]});
        let source_image = root.join("source.wdb");
        let first = f
            .phase(
                &mut proof,
                root,
                &source_image,
                "space-check",
                "advanced-source",
            )
            .unwrap();
        assert_eq!(first["observation"], advanced);
        assert!(first["pid"].as_u64().unwrap() > 0);
        assert_eq!(first["label"], "advanced-source");
        assert_eq!(first["mode"], "space-check");
        assert_eq!(
            delivery::read_json(&root.join("evidence.json")).unwrap(),
            proof
        );
        // The driver emits an advanced image even for a request for the old one.
        assert!(
            f.phase(
                &mut proof,
                root,
                &source_image,
                "space-check",
                "initial-source"
            )
            .is_err()
        );
        assert_eq!(proof["commands"].as_array().unwrap().len(), 2);
        assert_eq!(f.processes.len(), 2);
        assert_eq!(proof["maintenance_records"], json!([first]));
        let broken = root.join("broken.jsonl");
        fs::write(&broken, b"{}\n{\n").unwrap();
        assert!(rows(&broken).is_err());
    }

    #[test]
    fn interrupted_copy_requires_the_expected_compaction_diagnostic() {
        let scratch = Scratch::new(&std::env::temp_dir(), "copy-diagnostic").unwrap();
        let root = scratch.path();
        let runs = root.join("runs");
        fs::create_dir(&runs).unwrap();
        let binary = script(root, "printf '%s\\n' \"$1\" >&2; exit 101");
        let mut f = runner(&binary, &runs, root, "fixture");
        let mut proof = json!({"commands":[]});
        for (label, text, accepted) in [
            ("wrong", "Result::unwrap_err()", false),
            ("right", "Result::unwrap_err() CompactionStats", true),
        ] {
            assert_eq!(
                f.command(&mut proof, vec![text.into()], label, true)
                    .is_ok(),
                accepted
            );
        }
        assert_eq!(proof["commands"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn incomplete_seed_is_recorded_before_native_qualification() {
        let scratch = Scratch::new(&std::env::temp_dir(), "seed-rejection").unwrap();
        let root = scratch.path();
        let binary = script(root, "printf '%s\\n' 'incomplete'; exit 2");
        let source = "c".repeat(40);
        let inputs = root.join("tools/resource-envelope");
        fs::create_dir_all(inputs.join("src")).unwrap();
        for name in [
            "src/compound.rs",
            "src/space.rs",
            "Cargo.toml",
            "Cargo.lock",
        ] {
            fs::write(inputs.join(name), name).unwrap();
        }
        let output = root.join("result");
        let options = |source: String| Options {
            fixture: binary.clone(),
            source,
            output: output.clone(),
            namespace_enospc: false,
            cleanup_enospc: false,
        };
        let r = Run::new(root.into());
        assert!(run(&r, options("C".repeat(40))).is_err());
        assert!(!output.exists());
        assert!(run(&r, options(source.clone())).is_err());
        let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["source_id"], source);
        assert_eq!(proof["fixture_sha256"], sha(&binary).unwrap());
        assert_eq!(proof["fixture_inputs_sha256"].as_object().unwrap().len(), 4);
        assert_eq!(proof["commands"].as_array().unwrap().len(), 1);
        assert!(proof["failure"].is_string());
        assert!(proof.get("seed").is_none());
        assert!(!output.join("volume").exists());
        assert!(run(&r, options(source)).is_err());
    }
}

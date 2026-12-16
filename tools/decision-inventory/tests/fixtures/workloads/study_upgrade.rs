#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn generated_scenario_and_source_locks_detect_drift_before_execution() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "study-sources").unwrap();
        let root = temp.path();
        let scenario = root.join(FIXTURE);
        let helper = root.join("apps/study-peer/tests/credential_rotation.rs");
        fs::create_dir_all(helper.parent().unwrap()).unwrap();
        let content = include_str!("../../apps/study-peer/tests/credential_rotation.rs");
        assert!(generate(root, &scenario).is_err());
        fs::write(&helper, content).unwrap();
        assert!(generate(root, &scenario).is_err());
        fs::write(&scenario, "fn rehearsal() {}\r\n").unwrap();
        let result = generate(root, &scenario).unwrap();
        assert!(result.ends_with("fn rehearsal() {}\n"));
        assert_eq!(result.matches("Command::new(binary)").count(), 1);
        assert!(!result.contains("Command::new(BIN)"));
        fs::write(&helper, content.repeat(2)).unwrap();
        assert!(generate(root, &scenario).is_err());
        let paths = [
            "examples/support/study.rs",
            "src/crdt.rs",
            PROTOCOL_SOURCE,
            "src/crdt/multi_value_register.rs",
            "src/crdt/decisions.rs",
        ];
        for endpoint in LABELS {
            for relative in paths {
                let p = root.join(endpoint).join(relative);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(p, relative).unwrap();
            }
        }
        assert!(source_locks(root).is_ok());
        for relative in paths {
            let p = root.join("new").join(relative);
            fs::write(&p, "unreviewed").unwrap();
            assert_eq!(
                source_locks(root).is_ok(),
                relative.ends_with("/decisions.rs"),
                "{relative}"
            );
            fs::write(&p, relative).unwrap();
        }
        assert!(source_locks(root).is_ok());
        let deps = r"bin: source\src\crdt.rs source\src\crdt\multi_value_register.rs";
        assert!(verify_crdt_inputs(deps).is_ok());
        assert!(verify_crdt_inputs(&format!("{deps} source/src/crdt/decisions.rs")).is_err());
    }
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    #[test]
    fn worker_keeps_distinct_endpoint_receipts_and_retires_generated_inputs() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "study-mixed").unwrap();
        let root = tmp.path();
        let context = crate::serialization_scale::offline_tools::setup(
            root,
            r#"
case $1 in
-V) echo cargo-fixture ;;
build)
    while test "$1" != --target-dir;do shift; done
    mkdir -p "$2/release"
    echo "$WEEKEND_DB_SOURCE_ID" >"$2/release/study-peer"
    echo 'bin: source/src/crdt.rs source/src/crdt/multi_value_register.rs' >"$2/release/study-peer.d"
    ;;
test)
    test -s "$STUDY_OLD_BINARY"
    test -s "$STUDY_NEW_BINARY"
    test -s apps/study-peer/tests/cli_upgrade.rs
    mkdir "$STUDY_UPGRADE_EVIDENCE"
    printf '%s\n' 'PASS old-old' 'PASS reachable mixed-version ALPN' 'PASS complete causal records' > "$STUDY_UPGRADE_EVIDENCE/events.log"
    ;;
clippy) test -s apps/study-peer/tests/cli_upgrade.rs ;;
*) exit 1 ;;
esac
"#,
        );
        let seed = root.join("seed");
        for endpoint in ["old", "new"] {
            let dir = seed.join(endpoint);
            fs::create_dir_all(dir.join("apps/study-peer/tests")).unwrap();
            fs::write(dir.join("Cargo.lock"), endpoint).unwrap();
        }
        fs::write(
            seed.join("new/apps/study-peer/tests/credential_rotation.rs"),
            include_str!("../../apps/study-peer/tests/credential_rotation.rs"),
        )
        .unwrap();
        fs::write(seed.join(FIXTURE), "fn rehearsal() {}\n").unwrap();
        fs::write(
            seed.join("identities.json"),
            json!({"old":HISTORICAL,"new":CURRENT}).to_string(),
        )
        .unwrap();
        let work = root.join("work");
        let result = run(
            &context,
            Options {
                worker: Some(seed),
                output: work.clone(),
                new: CURRENT.to_owned(),
                docker_image: None,
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let out = work.join("result");
        let receipt = delivery::read_json(&out.join("evidence.json")).unwrap();
        assert_eq!(receipt["verified"], true);
        assert_eq!(receipt["runtime_removed"], true);
        assert!(!work.join("runtime").exists());
        assert!(
            !work
                .join("new/apps/study-peer/tests/cli_upgrade.rs")
                .exists()
        );
        assert_eq!(
            receipt["fixture_sha256"],
            sha(&out.join("generated-cli-upgrade.rs")).unwrap()
        );
        for (name, id) in [("old", HISTORICAL), ("new", CURRENT)] {
            assert_eq!(receipt["sources"][name]["revision"], id);
            assert_eq!(
                fs::read_to_string(out.join(format!("{name}-study-peer")))
                    .unwrap()
                    .trim(),
                id
            );
        }
    }
}

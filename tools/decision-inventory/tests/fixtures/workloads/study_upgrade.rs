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

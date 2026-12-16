#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn all_three_hosts_keep_both_profiles_for_their_first_shard() {
        let registry = Registry {
            cases: vec![
                json!({"name":"r1-coordinator-one"}),
                json!({"name":"r1-unix","os":"linux"}),
                json!({"name":"r1-darwin","os":"macos"}),
            ],
        };
        let ledger = Ledger {
            native_macos_on_diff: true,
            controls: vec![],
            reference_files: BTreeMap::new(),
        };
        let selection = Selection {
            full: true,
            all_macos: true,
            names: BTreeSet::new(),
        };
        let files = render(&registry, &ledger, &selection).unwrap();
        let matrix: Value = serde_json::from_slice(&files["matrix.json"]).unwrap();
        let jobs = matrix["include"].as_array().unwrap();
        assert_eq!(jobs.len(), 6);
        for (host, list) in [
            ("ubuntu-latest", "r1-coordinator-one\nr1-unix\n"),
            ("macos-latest", "r1-coordinator-one\nr1-darwin\n"),
            ("windows-latest", "r1-coordinator-one\n"),
        ] {
            let name = format!("{host}-0.txt");
            assert_eq!(files.get(&name).map(Vec::as_slice), Some(list.as_bytes()));
            for profile in ["debug", "release"] {
                assert!(jobs.contains(&json!({"os":host,"shard":0,"profile":profile,"list":name})));
            }
        }
    }
}

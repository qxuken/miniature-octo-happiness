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

    #[test]
    fn adjacent_shards_preserve_the_exact_stripe_and_both_profiles() {
        let registry = Registry {
            cases: (0..=128)
                .map(|i| json!({"name":format!("r1-unix-{i}"),"os":"linux"}))
                .collect(),
        };
        let ledger = Ledger {
            native_macos_on_diff: true,
            controls: vec![],
            reference_files: BTreeMap::new(),
        };
        let selection = Selection {
            full: true,
            all_macos: false,
            names: BTreeSet::new(),
        };
        let files = render(&registry, &ledger, &selection).unwrap();
        let matrix: Value = serde_json::from_slice(&files["matrix.json"]).unwrap();
        let jobs = matrix["include"].as_array().unwrap();
        assert_eq!(jobs.len(), 4);
        for shard in 0..2 {
            let list = format!("ubuntu-latest-{shard}.txt");
            let expected: String = (shard..=128)
                .step_by(2)
                .map(|i| format!("r1-unix-{i}\n"))
                .collect();
            assert_eq!(files.get(&list), Some(&expected.into_bytes()));
            for p in ["debug", "release"] {
                assert!(jobs.contains(
                    &json!({"list":list,"os":"ubuntu-latest","shard":shard,"profile":p})
                ));
            }
        }
    }

    #[test]
    fn second_test_selects_both_historical_controls_for_the_campaign() -> Result<()> {
        let registry = Registry {
            cases: ["older-a", "older-b", "unbound"]
                .map(|n| json!({"name":n,"file":"src/library.rs"}))
                .to_vec(),
        };
        let ledger = Ledger {
            native_macos_on_diff: true,
            controls: vec![json!({
                "name":"history",
                "tests":[{"file":"tests/first.rs"},{"file":"tests/second.rs"}],
                "mutations":["older-a","older-b"]
            })],
            reference_files: BTreeMap::new(),
        };
        let selection = affected(
            &registry,
            &ledger,
            &registry,
            &ledger,
            &BTreeSet::from(["tests/second.rs"]),
        )?;
        assert!(!selection.full);
        assert_eq!(
            selection.names,
            BTreeSet::from(["older-a".to_owned(), "older-b".to_owned()])
        );
        let cases = campaign_cases(&registry, &ledger, &selection)?;
        assert_eq!(
            cases.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
            ["older-a", "older-b"]
        );
        Ok(())
    }

    #[test]
    fn full_plan_writes_each_platform_list_and_both_profiles() -> Result<()> {
        let scratch = crate::support::Scratch::new(&std::env::temp_dir(), "plan-files")?;
        let root = scratch.path();
        let driver = Run::new(root.to_owned());
        let file = |relative: &str, body: Value| -> Result<()> {
            let file = root.join(relative);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, body.to_string())?;
            Ok(())
        };
        file(REGISTRY, json!({"cases":[{"name":"r1-coordinator-only"}]}))?;
        file(LEDGER, json!({"controls":[],"reference_files":{}}))?;
        let output = root.join("out");
        let status = run(
            &driver,
            Options {
                base: None,
                output: output.clone(),
            },
        );
        assert!(status.is_ok(), "{status:?}");
        let names = fs::read_dir(&output)?
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect::<BTreeSet<_>>();
        let hosts = ["ubuntu-latest", "macos-latest", "windows-latest"];
        let mut expected = BTreeSet::from(["matrix.json".to_owned()]);
        for host in hosts {
            expected.insert(format!("{host}-0.txt"));
        }
        assert_eq!(names, expected);
        let matrix: Value = serde_json::from_slice(&fs::read(output.join("matrix.json"))?)?;
        let jobs = matrix["include"].as_array().unwrap();
        assert_eq!(jobs.len(), 6);
        for host in hosts {
            let name = format!("{host}-0.txt");
            assert_eq!(
                fs::read_to_string(output.join(&name))?,
                "r1-coordinator-only\n"
            );
            for profile in ["debug", "release"] {
                assert!(jobs.contains(&json!({"os":host,"shard":0,"profile":profile,"list":name})));
            }
        }
        Ok(())
    }
}

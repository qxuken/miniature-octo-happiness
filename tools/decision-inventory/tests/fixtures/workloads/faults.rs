#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn relocation_rejects_nonregular_fixture_before_running_any_external_step() {
        let temp =
            crate::support::Scratch::new(&std::env::temp_dir(), "incomplete-fixtures").unwrap();
        let root = temp.path();
        let run = Run::new(root.into());
        let package = root.join("package");
        let inputs = root.join("fixtures");
        fs::create_dir(&package).unwrap();
        fs::create_dir(&inputs).unwrap();
        // The library is only a fingerprinted payload. A directory at the
        // mandatory source path prevents compilation and command dispatch.
        let library = package.join("libweekend_db.so");
        fs::write(&library, b"payload").unwrap();
        let source = "b".repeat(40);
        let manifest = json!({"verified":true,"source":source,"source_id":source,"features":"crdt,replication","sha256":crate::delivery::inventory(&package).unwrap()});
        fs::write(package.join("manifest.json"), manifest.to_string()).unwrap();
        let before = inventory(&package).unwrap();
        assert_eq!(before.len(), 2);
        fs::create_dir(inputs.join("faults.c")).unwrap();
        for name in ["consumer.c", "consumer.odin", "consumer_posix.odin"] {
            fs::write(inputs.join(name), name).unwrap();
        }
        for (name, odin) in [("c", None), ("odin", Some(root))] {
            let output = fresh(&root.join(name)).unwrap();
            let rejected =
                exercise_package(&run, output.clone(), &package, &inputs, false, false, odin)
                    .unwrap_err();
            assert!(
                rejected.to_string().contains("nonregular fault fixture"),
                "{rejected}"
            );
            assert_eq!(
                inventory(&output.join("relocated-package")).unwrap(),
                before
            );
            assert_eq!(inventory(&package).unwrap(), before);
            for f in fixture_sources(odin.is_some()) {
                if *f != "faults.c" {
                    assert_eq!(
                        fs::read_to_string(output.join("inputs").join(f)).unwrap(),
                        *f
                    );
                }
            }
            let record = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(record["verified"], false);
            assert_eq!(record["commands"], json!([]));
            assert_eq!(record["owned_resources_absent"], true);
        }
    }
    #[test]
    fn phase_log_requires_one_complete_observation() {
        let row = r#"{"reopened":4,"retained_revision":2}"#;
        assert_eq!(
            phase_observation(&format!("library ready\n{row}\nfinished")).unwrap(),
            json!({"reopened":4,"retained_revision":2})
        );
        for bad in [
            "library ready".to_string(),
            format!("{row}\n{row}"),
            "{".into(),
        ] {
            assert!(phase_observation(&bad).is_err());
        }
    }
}

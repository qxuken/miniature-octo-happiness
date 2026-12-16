#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn discovered_suites_bind_every_test_executable_to_its_actual_source() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "helper-registry").unwrap();
        let root = temp.path();
        let target = root.join("build");
        let manifest = root.join("xtask/Cargo.toml");
        fs::create_dir(&target).unwrap();
        let mut rows = Vec::new();
        let mut expected = BTreeMap::new();
        for suite in XTASK {
            let source = root.join(suite.source);
            let executable = target.join(suite.name);
            fs::create_dir_all(source.parent().unwrap()).unwrap();
            fs::write(&source, suite.name).unwrap();
            fs::write(&executable, suite.name).unwrap();
            rows.push(json!({"reason":"compiler-artifact","profile":{"test":true,"opt_level":"0","overflow_checks":true,"debug_assertions":true,"debuginfo":0},
                "target":{"src_path":source,"name":suite.name},"executable":executable,"manifest_path":manifest}));
            expected.insert(suite.name, executable);
        }
        fs::write(&manifest, "fixture").unwrap();
        integration_registry(root).unwrap();
        let check = |rows: &[Value], profile: &str| {
            let stdout = rows
                .iter()
                .map(Value::to_string)
                .chain([json!({"reason":"build-finished"}).to_string()])
                .collect::<Vec<_>>()
                .join("\n");
            discover(&stdout, root, &manifest, &target, &XTASK, profile)
        };
        assert_eq!(check(&rows, "debug").unwrap(), expected);
        assert!(check(&rows[..2], "debug").is_err());
        let mut duplicated = rows.clone();
        duplicated.push(rows[1].clone());
        assert!(check(&duplicated, "debug").is_err());
        for (field, replacement) in [
            ("/manifest_path", json!(root.join("other.toml"))),
            ("/profile/test", json!(false)),
            ("/profile/opt_level", json!("3")),
            ("/target/src_path", rows[1]["target"]["src_path"].clone()),
            ("/target/name", json!("unregistered")),
            ("/executable", json!(manifest)),
            ("/executable", json!(target.join("missing"))),
        ] {
            let mut bad = rows.clone();
            *bad[0].pointer_mut(field).unwrap() = replacement;
            assert!(check(&bad, "debug").is_err(), "{field}");
        }
        for row in &mut rows {
            row["profile"]["opt_level"] = json!("3");
        }
        assert_eq!(check(&rows, "release").unwrap(), expected);
        fs::write(root.join("xtask/tests/extra.rs"), "unregistered").unwrap();
        assert!(integration_registry(root).is_err());
    }

    // Exercise the real offline Cargo and libtest paths on a dependency-free
    // package. The ignored test must be declared to the controller too.
    #[test]
    fn one_real_helper_package_requires_the_exact_skip_inventory() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "libtest-registry").unwrap();
        let root = temp.path();
        let run = Run::new(root.into());
        fs::write(
            root.join("Cargo.toml"),
            r#"[package]
name="tiny"
version="0.1.0"
edition="2024"
[lib]
path="tiny.rs"
[workspace]
"#,
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::write(
            root.join("tiny.rs"),
            "#[test] fn included(){}\n#[test] #[ignore] fn omitted(){panic!()}\n",
        )
        .unwrap();
        let mut c = Campaign::detached(&run, &root.join("out"), "bound helper").unwrap();
        c.env = serialization_scale::clean_env(&c.env);
        c.env.insert("CARGO_TERM_COLOR".into(), "never".into());
        c.env.remove(OsStr::new("HELPER_PROCESS_JOURNAL"));
        let deadline = Instant::now() + Duration::from_secs(60);
        let suite = Suite {
            name: "tiny",
            source: "tiny.rs",
            ignores: &["omitted"],
        };
        let profile = if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        };
        let result = test_package(&mut c, "Cargo.toml", &[suite], &[], profile, deadline);
        assert!(result.is_ok(), "{result:?}");
        let key = format!("{profile}-tiny");
        let proof = &c.evidence["suites"][&key];
        assert_eq!(proof["verified"], true);
        assert_eq!(proof["result"]["passed"], 1);
        assert_eq!(proof["result"]["skipped"], json!(["omitted"]));
        let executable = PathBuf::from(proof["argv"][0].as_str().unwrap());
        let bad = Suite {
            ignores: &[],
            ..suite
        };
        let error =
            execute_suite(&mut c, bad, &executable, root, "no-skips", deadline).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("unexpected or missing registered skip"),
            "{error}"
        );
        assert_eq!(c.evidence["suites"]["no-skips-tiny"]["verified"], false);
    }
}

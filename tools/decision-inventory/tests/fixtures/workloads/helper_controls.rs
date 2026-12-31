#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[test]
    fn empty_helper_report_cannot_substitute_for_a_completed_test() {
        let empty = "running 0 tests\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
        assert_eq!(
            validate_with_filtered(empty, &BTreeSet::new(), &[], 0)
                .err()
                .map(|error| error.to_string())
                .as_deref(),
            Some("no helper test passed")
        );
        let complete = "running 1 test\ntest smoke ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
        let observed =
            validate_with_filtered(complete, &BTreeSet::from(["smoke".to_owned()]), &[], 0);
        assert_eq!(
            observed.ok(),
            Some(json!({"discovered":["smoke"],"observed":{"smoke":false},
                "tests":1,"passed":1,"skipped":[]}))
        );
    }

    #[test]
    fn optimized_helper_artifacts_require_a_release_selection() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "helper-optimized")?;
        let root = tmp.path();
        let suite = &XTASK[0];
        let source = root.join(suite.source);
        let manifest = root.join("xtask/Cargo.toml");
        let target = root.join("build");
        let binary = target.join(suite.name);
        fs::create_dir_all(source.parent().unwrap())?;
        fs::create_dir(&target)?;
        fs::write(&source, "helper")?;
        fs::write(&manifest, "fixture")?;
        fs::write(&binary, "fixture")?;
        let record=json!({"reason":"compiler-artifact","profile":{"test":true,"opt_level":"3","debug_assertions":false,"overflow_checks":false,"debuginfo":0},
            "target":{"src_path":source,"name":suite.name},"executable":binary,"manifest_path":manifest}).to_string();
        let inspect = |profile| {
            discover(
                &record,
                root,
                &manifest,
                &target,
                std::slice::from_ref(suite),
                profile,
            )
        };
        assert_eq!(
            inspect("release").ok(),
            Some(BTreeMap::from([(suite.name, binary)]))
        );
        assert!(inspect("debug").is_err());
        Ok(())
    }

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
        // Auxiliary files and a directory with a source-like name are
        // not additional Cargo suites. A regular .rs below must reject.
        fs::create_dir(root.join("xtask/tests/data.rs")).unwrap();
        fs::write(root.join("xtask/tests/README"), "fixture").unwrap();
        assert_eq!(
            integration_registry(root).err().map(|e| e.to_string()),
            None
        );
        for bad in ["./xtask", "../xtask", "xtask/../xtask"] {
            assert_eq!(
                regular(root, bad).unwrap_err().to_string(),
                "invalid helper input path"
            );
        }
        assert_eq!(
            regular(root, "").unwrap_err().to_string(),
            "missing helper input: "
        );
        let check = |rows: &[Value], profile: &str| {
            let stdout = rows
                .iter()
                .map(Value::to_string)
                .chain([json!({"reason":"build-finished"}).to_string()])
                .collect::<Vec<_>>()
                .join("\n");
            discover(&stdout, root, &manifest, &target, &XTASK, profile)
        };
        let mut mixed = rows.clone();
        for field in ["reason", "profile", "executable"] {
            let mut ignored = rows[0].clone();
            ignored[field] = Value::Null;
            mixed.insert(0, ignored);
        }
        assert_eq!(check(&mixed, "debug").ok().as_ref(), Some(&expected));
        assert!(check(&rows[..2], "debug").is_err());
        let mut duplicated = rows.clone();
        duplicated.push(rows[1].clone());
        assert!(check(&duplicated, "debug").is_err());
        for (field, replacement) in [
            ("/manifest_path", json!(root.join("other.toml"))),
            ("/profile/test", json!(false)),
            ("/executable", Value::Null),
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
        assert!(check(&rows, "debug").is_err());
        assert_eq!(check(&rows, "release").ok().as_ref(), Some(&expected));
        fs::write(root.join("xtask/tests/extra.rs"), "unregistered").unwrap();
        assert!(integration_registry(root).is_err());
    }

    #[test]
    fn progress_is_optional_and_cannot_substitute_for_a_terminal_result() {
        let names = BTreeSet::from(["slow".to_owned()]);
        let run = |rows: &str| {
            let log = format!(
                "running 1 test\n{rows}\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 60.3s"
            );
            validate_with_filtered(&log, &names, &[], 3)
        };
        let progress = "test slow has been running for over 60 seconds";
        let ok = "test slow ... ok";
        for body in [ok.to_string(), format!("{progress}\n{ok}")] {
            assert_eq!(run(&body).ok().map(|v| v["passed"].clone()), Some(json!(1)));
        }
        for (body, expected) in [
            (
                progress.into(),
                "incomplete or unexpected helper test execution",
            ),
            (
                format!("{progress}\n{progress}\n{ok}"),
                "invalid helper progress notice",
            ),
            (
                format!("{ok}\n{progress}"),
                "invalid helper progress notice",
            ),
            (format!("{ok}\nextra"), "unexpected libtest output"),
        ] {
            assert_eq!(run(&body).unwrap_err().to_string(), expected);
        }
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

    #[test]
    fn helper_campaign_records_both_profiles_and_only_approved_skips() {
        use crate::serialization_scale::offline_tools::{script, setup};
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "helper-coverage").unwrap();
        let root = tmp.path();
        let mut context = setup(
            root,
            r#"
test "$1" = test
while test "$1" != --manifest-path;do shift;done
manifest=$2
target=$4
mkdir -p "$target"
case "$manifest" in
*/xtask/Cargo.toml) names='xtask commands supervise' ;;
*/sqlite-baseline/Cargo.toml) names=sqlite-comparator ;;
*) exit 2;;
esac
for name in $names;do
  case "$name" in
    xtask) source=xtask/src/main.rs ;;
    sqlite-comparator) source=tools/sqlite-baseline/src/sqlite.rs ;;
    *) source="xtask/tests/$name.rs" ;;
  esac
  cp "$FIXTURES/$name" "$target/$name"
  printf '{"reason":"compiler-artifact","manifest_path":"%s","executable":"%s/%s","profile":{"test":true,"opt_level":"0","debug_assertions":true,"overflow_checks":true,"debuginfo":0},"target":{"name":"%s","src_path":"%s/%s"}}\n' "$manifest" "$target" "$name" "$name" "$PWD" "$source"
done
"#,
        );
        for name in OPTIONAL {
            context
                .env
                .insert(name.into(), "must-not-be-inherited".into());
        }
        for name in INPUTS
            .into_iter()
            .chain(["xtask/Cargo.toml", "tools/sqlite-baseline/Cargo.toml"])
            .chain(XTASK.into_iter().chain(SQLITE).map(|s| s.source))
        {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, name).unwrap();
        }
        for suite in XTASK.into_iter().chain(SQLITE) {
            let mut list = String::from("smoke: test\n");
            let ignored = suite.ignores.len();
            let mut transcript = format!("running {} tests\ntest smoke ... ok\n", ignored + 1);
            for test in suite.ignores {
                list.push_str(&format!("{test}: test\n"));
                transcript.push_str(&format!("test {test} ... ignored\n"));
            }
            transcript.push_str(&format!("test result: ok. 1 passed; 0 failed; {ignored} ignored; 0 measured; 0 filtered out; finished in 0.01s"));
            script(
                &root.join("transcripts").join(suite.name),
                &format!(
                    r#"
test -z "${{REPLICA_PROGRESS_BIN-}}"
test -z "${{REPLICA_PROGRESS_FIXTURE-}}"
case "$1" in
--list) printf '%s' '{list}' ;;
--test-threads=4) test -n "$HELPER_PROCESS_JOURNAL";printf '%s\n' '{transcript}' ;;
*) exit 2 ;;
esac
"#
                ),
            );
        }
        let output = root.join("proof");
        let result = run(
            &context,
            Options {
                output: output.clone(),
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(proof["verified"], true);
        assert_eq!(proof["suites"].as_object().unwrap().len(), 8);
        assert_eq!(
            proof["external_inputs"],
            json!(external(root, &INPUTS).unwrap())
        );
        for profile in ["debug", "release"] {
            for package in [XTASK[0].name, SQLITE[0].name] {
                let build = proof["commands"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|c| c["name"] == format!("{profile}-{package}-build"));
                assert!(build.is_some());
                let args = build.unwrap()["argv"].as_array().unwrap();
                assert_eq!(
                    args.iter().filter(|a| *a == "--release").count(),
                    usize::from(profile == "release")
                );
                assert_eq!(
                    args.iter().any(|a| a == "profile.test.debug=0"),
                    profile == "debug"
                );
            }
            for suite in XTASK.into_iter().chain(SQLITE) {
                let row = &proof["suites"][format!("{profile}-{}", suite.name)];
                assert_eq!(row["verified"], true);
                assert_eq!(row["result"]["passed"], 1);
                assert_eq!(
                    row["result"]["skipped"].as_array().unwrap().len(),
                    suite.ignores.len()
                );
                assert_eq!(
                    row["file_limit"],
                    if suite.name == "xtask" {
                        XTASK_UNIT_FILE_LIMIT
                    } else {
                        STREAM_LIMIT
                    }
                );
            }
        }
        fs::remove_file(root.join(INPUTS[1])).unwrap();
        let rejected = root.join("missing");
        assert!(
            run(
                &context,
                Options {
                    output: rejected.clone()
                }
            )
            .is_err()
        );
        let proof = delivery::read_json(&rejected.join("evidence.json")).unwrap();
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["suites"], json!({}));
    }

    #[test]
    fn a_nested_helper_requires_the_exact_file_and_every_path_component() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "nested-helper")?;
        let root = tmp.path();
        let helper = root.join("dir/selected.rs");
        fs::create_dir(root.join("dir"))?;
        fs::write(&helper, "selected")?;
        fs::write(root.join("selected.rs"), "shadow")?;
        assert_eq!(regular(root, "dir/selected.rs").ok(), Some(helper));
        assert_eq!(
            regular(root, "dir/../selected.rs")
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("invalid helper input path")
        );
        Ok(())
    }
}

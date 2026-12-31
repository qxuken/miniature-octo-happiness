#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use std::fs;
    thread_local! {
        static PRINTED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    }
    pub(super) fn pretty(report: &Value) -> serde_json::Result<String> {
        let output = serde_json::to_string_pretty(report)?;
        PRINTED.set(output.clone());
        Ok(output)
    }
    #[cfg(unix)]
    #[test]
    fn optional_workload_reports_are_bound_to_the_complete_delivery_matrix() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "matrix-receipts")?;
        let (mut driver, source) = crate::fuzz::tests_artifacts::receipts(tmp.path())?;
        let matrix = tmp.path().join("matrix");
        with_candidate(&mut driver, &source, |candidate, tree| {
            for lane in LANES {
                write_lane(tree, &matrix.join(lane.name), candidate, lane)?;
            }
            Ok(json!({"prepared":true}))
        })?;
        let root = tmp.path().join("receipts");
        for present in [false, true] {
            PRINTED.take();
            let result = run(
                &mut driver,
                Options {
                    source: source.clone(),
                    matrix: matrix.clone(),
                    benchmark: present.then(|| root.join("benchmark")),
                    fuzz: present.then(|| root.join("fuzz")),
                    require_isolated: true,
                },
            );
            assert!(result.is_ok(), "{result:?}");
            let report: Value = serde_json::from_str(&PRINTED.take())?;
            for name in ["benchmark", "fuzz"] {
                assert_eq!(report.get(name).is_some(), present);
                if present {
                    assert_eq!(
                        report[name]["evidence_sha256"],
                        sha(&root.join(name).join("evidence.json"))?
                    );
                }
            }
        }
        Ok(())
    }

    // Controller data for the verifier. No package is loaded and no recorded
    // command is executed. Every file, transcript and digest is reconstructed.
    fn command(root: &Path, label: &str) -> Result<Value> {
        let release = label == "release-1";
        let profile = if release { "release" } else { "test" };
        let mut argv = vec![
            "cargo",
            "test",
            "--locked",
            "--offline",
            "--workspace",
            "--all-features",
        ];
        if release {
            argv.push("--release");
        }
        let stdout = format!("{label}.stdout.log");
        let stderr = format!("{label}.stderr.log");
        let out = "running 1 test\ntest sample ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s";
        let err = format!("Finished `{profile}` profile [fixture]\nRunning unittests src/lib.rs");
        fs::write(root.join(&stdout), out)?;
        fs::write(root.join(&stderr), &err)?;
        let p = json!({"pid":9,"cleanup_verified":true,"timed_out":false,"stopped":false,"returncode":0,"cancelled":false,"failure":null,"stdout_bytes":out.len(),"stderr_bytes":err.len()});
        fs::write(root.join(format!("{label}.process.json")), p.to_string())?;
        Ok(
            json!({"name":label,"passed":true,"argv":argv,"supervision":p,"exit_code":0,"stdout":stdout,"stderr":stderr}),
        )
    }

    fn windows_record(
        trace: &Path,
        revision: &str,
        pin: &str,
        library: &str,
        compiler: &str,
    ) -> Result<Value> {
        let mut record = json!({"verified":true,"native_windows_verified":true,"manifest_sha256":pin,
            "engine_source_id":revision,"trace_cells":134,"trace_sha256":TRACE_SHA256,"expected_sha256":EXPECTED_SHA256,
            "odin":{"compiler_sha256":compiler},"commands":[{"report":{"cleanup_verified":true}}],"features":3});
        let mut outcomes = vec![];
        for lang in ["c", "cpp", "odin"] {
            record[lang]["dll_sha256"] = json!(library);
            for (n, name) in WINDOWS_CASES.iter().enumerate() {
                let dir = trace.join(lang).join(name);
                fs::create_dir_all(&dir)?;
                let stdout = dir.join("run.stdout");
                if n < 5 {
                    if *name == "full-v2" {
                        fs::copy(trace.join("trace.bin"), dir.join("trace.bin"))?;
                        fs::copy(trace.join("expected.txt"), &stdout)?;
                    } else {
                        fs::write(&stdout, name)?;
                    }
                    fs::copy(&stdout, dir.join("expected.txt"))?;
                } else {
                    fs::write(&stdout, [])?;
                    if matches!(*name, "invalid-mode" | "unknown-version") {
                        fs::write(dir.join("before.json"), "{}")?;
                    }
                }
                outcomes.push(json!({"language":lang,"case":name,"verified":true,"exit":u32::from(n>=5),"stdout_sha256":sha(&stdout)?}));
            }
        }
        record["outcomes"] = json!(outcomes);
        record["artifact_sha256"] = json!(qualification_inventory(trace, &[])?);
        Ok(record)
    }

    fn write_lane(source: &Path, root: &Path, candidate: &Candidate, lane: Lane) -> Result<Value> {
        let package = root.join("package");
        let trace = root.join("trace");
        let revision = &candidate.source;
        let lib = lane.platform.library();
        let compiler = format!("rustc 1.100.0\nhost: {}\nrelease: 1.100.0", lane.host);
        let odin = "b".repeat(64);
        fs::create_dir_all(package.join("rust-source"))?;
        for file in candidate.files.as_object().unwrap().keys() {
            let out = package.join("rust-source").join(file);
            fs::create_dir_all(out.parent().unwrap())?;
            fs::copy(source.join(file), out)?;
        }
        fs::write(package.join(lib), "combined library")?;
        let lib_hash = sha(&package.join(lib))?;
        let manifest = json!({"source":revision,"source_id":revision,"dirty_status":"","toolchain":compiler,"cargo":"cargo 1.100.0","source_files_sha256":candidate.files,
            "lockfile_sha256":candidate.locks["Cargo.lock"],"sha256":qualification_inventory(&package,&[])?,
            "verified":true,"candidate_eligible":true,"relocation_verified":true,"attribution_inputs_complete":true,"panic_strategy":"unwind",
            "cargo_feature_mask":3,"runtime_feature_mask":3,"requested_profiles":{"odin":true},"odin":{"verified":true,"compiler_sha256":odin},
            "rust_source":{"source_files_sha256":candidate.files,"native_compile_verified":true}});
        fs::write(package.join("manifest.json"), manifest.to_string())?;
        let pin = sha(&package.join("manifest.json"))?;
        for name in ["relocated-package", "relocated-source"] {
            if lane.platform == Platform::Windows && name == "relocated-source" {
                continue;
            }
            let copy = trace.join(name);
            fs::create_dir_all(&copy)?;
            for file in ["manifest.json", lib] {
                fs::copy(package.join(file), copy.join(file))?;
            }
        }
        let oracle = crate::trace_model::fixed(2)?;
        fs::write(trace.join("trace.bin"), oracle.encode()?)?;
        let expected = oracle.expected()?;
        fs::write(trace.join("expected.txt"), &expected)?;
        let mut transcripts = json!({});
        for lang in ["rust", "c", "odin"] {
            fs::write(
                trace.join(format!("run-consumer-{lang}.stdout.log")),
                &expected,
            )?;
            transcripts[lang] = json!(EXPECTED_SHA256);
        }
        let mut record = json!({"passed":true,"verified":true,"engine_source_id":revision,"trace_cells":134,"trace_sha256":TRACE_SHA256,"expected_sha256":EXPECTED_SHA256,
            "native":{"languages":["rust","c","odin"],"library_sha256":lib_hash,"tool_binary_sha256":{"compiler":odin},"transcript_sha256":transcripts},
            "commands":[{"name":"odin-version","argv":["compiler","version"],"supervision":{"cleanup_verified":true,"returncode":0}}],
            "package_manifest_sha256":pin,"source_manifest_sha256":pin,"artifact_sha256":qualification_inventory(&trace,&[])?});
        if lane.platform == Platform::Windows {
            record = windows_record(&trace, &revision, &pin, &lib_hash, &odin)?;
        }
        fs::write(trace.join("evidence.json"), record.to_string())?;
        let mut commands = vec![command(&root, "debug-1")?, command(&root, "release-1")?];
        let mut isolated = json!({});
        for (name, mask) in ISOLATED_PACKAGES {
            let path = root.join("isolated").join(name);
            fs::create_dir_all(&path)?;
            fs::write(path.join(lib), name)?;
            let mut profile = manifest.clone();
            profile["features"] = json!(if mask == 0 { "" } else { name });
            profile["runtime_feature_mask"] = json!(mask);
            profile["cargo_feature_mask"] = json!(mask);
            profile["sha256"] = json!(qualification_inventory(&path, &[])?);
            fs::write(path.join("manifest.json"), profile.to_string())?;
            isolated[name] = json!({"feature_mask":mask,"manifest_sha256":sha(&path.join("manifest.json"))?,"library_sha256":sha(&path.join(lib))?});
            commands.push(command(&root, &format!("package-{name}"))?);
        }
        let mut controller = json!({"passed":true,"dirty":false,"source":revision,"minimum_version":candidate.version,"rustc":compiler,"cargo":"cargo 1.100.0","volume":{"fstype":"ext4"},
            "delivery":{"package_manifest_sha256":pin,"trace_evidence_sha256":sha(&trace.join("evidence.json"))?,"library_sha256":lib_hash,"odin_verified":true,"rust_source_verified":true,"trace_cells":134},
            "artifact_sha256":qualification_inventory(&root,EVIDENCE_EXCLUSIONS)?,"lockfiles_sha256":candidate.locks,"isolated":isolated,"commands":commands});
        if lane.platform == Platform::Mac {
            controller["volume"] = json!({"filesystem":"apfs"});
        }
        if lane.platform == Platform::Windows {
            controller["volume"] = json!({"filesystem":"NTFS","drive_type":3,"native_machine":0x8664,"process_machine":0});
            controller["delivery"]["dll_sha256"] = json!(lib_hash);
            controller["delivery"]
                .as_object_mut()
                .unwrap()
                .remove("library_sha256");
            for row in controller["commands"].as_array_mut().unwrap() {
                let label = row["name"].as_str().unwrap();
                let stdout = root.join(format!("{label}.stdout"));
                let stderr = root.join(format!("{label}.stderr"));
                fs::rename(root.join(format!("{label}.stdout.log")), &stdout)?;
                fs::rename(root.join(format!("{label}.stderr.log")), &stderr)?;
                fs::remove_file(root.join(format!("{label}.process.json")))?;
                *row = json!({"label":label,"argv":row["argv"],"exit_code":0,"passed":true,"pid":9,
                    "cleanup_verified":true,"expected_exit_code":0,"stdout_sha256":sha(&stdout)?,"stderr_sha256":sha(&stderr)?,
                    "report":{"pid":9,"cleanup_verified":true,"timed_out":false,"stopped":false,"exit":0,"output_exceeded":false,"failure":null}});
            }
            controller["artifact_sha256"] =
                json!(qualification_inventory(&root, EVIDENCE_EXCLUSIONS)?);
        }
        let evidence = root.join("evidence.json");
        fs::write(&evidence, controller.to_string())?;

        Ok(controller)
    }

    #[test]
    fn replay_rejects_inconsistent_consumer_and_case_with_matching_outer_inputs() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "matrix-traces")?;
        let root = scratch.path();
        let mut files = Hashes::new();
        files.insert("trace/trace.bin".into(), TRACE_SHA256.into());
        files.insert("trace/expected.txt".into(), EXPECTED_SHA256.into());
        let mut transcript = json!({"passed":true,"package_manifest_sha256":"pin","source_manifest_sha256":"pin",
          "native":{"library_sha256":"lib","languages":["rust","c","odin"],"tool_binary_sha256":{"compiler":"tool"}},
          "commands":[{"name":"odin-version","argv":["compiler"],"supervision":{"returncode":0,"cleanup_verified":true}}]});
        for lang in ["rust", "c", "odin"] {
            transcript["native"]["transcript_sha256"][lang] = json!(EXPECTED_SHA256);
            files.insert(
                format!("trace/run-consumer-{lang}.stdout.log"),
                EXPECTED_SHA256.into(),
            );
        }
        let verify =
            |receipt: &Value| verify_unix_trace(receipt, &files, "pin", "lib", &json!("tool"));
        assert!(verify(&transcript).is_ok());
        transcript["native"]["transcript_sha256"]["c"] = json!("other");
        assert_eq!(
            verify(&transcript).err().map(|e| e.to_string()).as_deref(),
            Some("c transcript differs from the common oracle")
        );
        let path = root.join("trace");
        fs::create_dir(&path)?;
        let oracle = crate::trace_model::fixed(2)?;
        fs::write(path.join("trace.bin"), oracle.encode()?)?;
        fs::write(path.join("expected.txt"), oracle.expected()?)?;
        let mut windows = windows_record(&path, "source", "pin", "lib", "tool")?;
        let files = qualification_inventory(root, &[])?;
        let verify_win =
            |receipt: &Value| verify_windows_trace(receipt, &files, "pin", "lib", &json!("tool"));
        assert!(verify_win(&windows).is_ok());
        windows["outcomes"][1]["verified"] = json!(false);
        assert_eq!(
            verify_win(&windows).err().map(|e| e.to_string()),
            Some(format!(
                "unverified or duplicate c {} outcome",
                WINDOWS_CASES[1]
            ))
        );
        Ok(())
    }

    #[test]
    fn each_controller_must_match_its_platform_and_original_tree() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "matrix")?;
        let source = tmp.path().join("src");
        fs::create_dir(&source)?;
        fs::write(
            source.join("Cargo.toml"),
            "[package]\nrust-version='1.100'\n",
        )?;
        fs::write(source.join("Cargo.lock"), "locked")?;
        let candidate = Candidate::from_tree("1".repeat(40), &source)?;
        let matrix = tmp.path().join("lanes");
        for lane in LANES {
            write_lane(&source, &matrix.join(lane.name), &candidate, lane)?;
        }
        let result = verify(&matrix, &candidate, true);
        assert_eq!(result.as_ref().err().map(|e| e.to_string()), None);
        let report = result?;
        let lanes = report["profiles"].as_object().unwrap();
        assert_eq!(lanes.len(), 4);
        assert_eq!(lanes["macos-arm64"]["volume"]["filesystem"], "apfs");
        assert_eq!(lanes["windows-x64"]["volume"]["filesystem"], "NTFS");
        for lane in LANES {
            assert_eq!(lanes[lane.name]["host"], lane.host);
            assert_eq!(lanes[lane.name]["isolated"].as_object().unwrap().len(), 3);
        }
        let mac = LANES
            .iter()
            .find(|lane| lane.platform == Platform::Mac)
            .unwrap();
        let unsupported = Lane {
            platform: Platform::Other,
            ..*mac
        };
        let result = verify_lane(
            &matrix.join(mac.name),
            &candidate.source,
            "1.100.0",
            unsupported,
            true,
            None,
        );
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("native host, filesystem or minimum compiler mismatch")
        );
        let windows = matrix.join("windows-x64");
        fs::write(windows.join("trace/cpp/full-v2/run.stdout"), "changed")?;
        assert_eq!(
            verify(&matrix, &candidate, true).unwrap_err().to_string(),
            "windows-x64 delivery"
        );
        Ok(())
    }

    #[test]
    fn windows_volume_rejects_each_mismatch_and_combined_only_lanes_stay_distinct() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "matrix-boundaries")?;
        let source = tmp.path().join("src");
        fs::create_dir(&source)?;
        fs::write(
            source.join("Cargo.toml"),
            "[package]\nrust-version='1.100'\n",
        )?;
        fs::write(source.join("Cargo.lock"), "lock")?;
        let candidate = Candidate::from_tree("1".repeat(40), &source)?;
        let matrix = tmp.path().join("matrix");
        for lane in LANES {
            let path = matrix.join(lane.name);
            let mut record = write_lane(&source, &path, &candidate, lane)?;
            if lane.platform != Platform::Windows {
                continue;
            }
            let controller = path.join("evidence.json");
            let valid = record["volume"].clone();
            assert!(!path.join("trace/relocated-source").exists());
            assert!(
                candidate
                    .pinned_lane(&path, lane.name, &sha(&controller)?)
                    .is_ok()
            );
            for (key, value) in [
                ("filesystem", json!("ReFS")),
                ("drive_type", json!(4)),
                ("native_machine", json!(0xaa64)),
                ("process_machine", json!(0x8664)),
            ] {
                record["volume"] = valid.clone();
                record["volume"][key] = value;
                fs::write(&controller, record.to_string())?;
                let rejected = candidate.lane(&path, lane, true, None);
                assert!(
                    rejected.is_err_and(|e| format!("{e:#}")
                        .contains("native host, filesystem or minimum compiler mismatch")),
                    "{key}"
                );
            }
            record["volume"] = valid;
            record.as_object_mut().unwrap().remove("isolated");
            fs::remove_dir_all(path.join("isolated"))?;
            record["artifact_sha256"] = json!(qualification_inventory(&path, EVIDENCE_EXCLUSIONS)?);
            fs::write(controller, record.to_string())?;
        }
        let full = verify(&matrix, &candidate, true);
        assert!(full.is_err_and(|e| {
            format!("{e:#}").contains("isolated feature package evidence required")
        }));
        let combined = verify(&matrix, &candidate, false);
        assert!(
            matches!(&combined,Ok(report) if report["scope"]=="minimum-Rust combined private delivery"&&report["profiles"]["windows-x64"].get("isolated").is_none()),
            "{combined:?}"
        );
        Ok(())
    }
    #[test]
    fn unix_lane_requires_every_relocation_and_isolated_package() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "delivery-lane")?;
        let source = temp.path().join("tree");
        let root = temp.path().join("evidence");
        let trace = root.join("trace");
        fs::create_dir(&source)?;
        fs::write(
            source.join("Cargo.toml"),
            "[package]\nrust-version='1.100'\n",
        )?;
        fs::write(source.join("Cargo.lock"), "lock")?;
        let revision = "a".repeat(40);
        let candidate = Candidate::from_tree(revision.clone(), &source)?;
        assert_eq!(candidate.version, "1.100.0");
        let lane = LANES[2];
        let lib = lane.platform.library();
        let mut controller = write_lane(&source, &root, &candidate, lane)?;
        let isolated = controller["isolated"].clone();
        let lib_hash = sha(&root.join("package").join(lib))?;
        let evidence = root.join("evidence.json");
        let hash = sha(&evidence)?;
        let result = candidate.pinned_lane(&root, lane.name, &hash)?;
        assert_eq!(result["isolated"], isolated);
        assert_eq!(result["library_sha256"], lib_hash);
        assert_eq!(result["controller_sha256"], hash);
        assert!(candidate.pinned_lane(&root, lane.name, "bad").is_err());
        for (name, _) in ISOLATED_PACKAGES {
            controller["isolated"][name]["feature_mask"] = json!(3);
            fs::write(&evidence, controller.to_string())?;
            let bad = candidate
                .pinned_lane(&root, lane.name, &sha(&evidence)?)
                .unwrap_err();
            assert!(format!("{bad:#}").contains("package binding mismatch"));
            controller["isolated"] = isolated.clone();
        }
        fs::write(trace.join("relocated-source").join(lib), "drift")?;
        fs::write(&evidence, controller.to_string())?;
        assert!(candidate.pinned_lane(&root, lane.name, &hash).is_err());

        // Rebind the outer inventories to the changed copy. Even consistent
        // inventories must not authorize a different relocated library.
        let trace_file = trace.join("evidence.json");
        let mut report = crate::delivery::read_json(&trace_file)?;
        report["artifact_sha256"] = json!(qualification_inventory(&trace, &["evidence.json"])?);
        fs::write(&trace_file, report.to_string())?;
        controller["delivery"]["trace_evidence_sha256"] = json!(sha(&trace_file)?);
        controller["artifact_sha256"] = json!(qualification_inventory(&root, EVIDENCE_EXCLUSIONS)?);
        fs::write(&evidence, controller.to_string())?;
        let result = verify_lane(
            &root,
            &revision,
            &candidate.version,
            lane,
            true,
            Some(&sha(&evidence)?),
        );
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("relocated artifact mismatch")
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_archive_binds_candidate_tree_and_rejects_incomplete_matrix() -> Result<()> {
        use crate::coverage::tests_artifacts::{fixture, script};
        let temp = Scratch::new(&std::env::temp_dir(), "matrix-sources")?;
        let root = temp.path();
        let mut driver = fixture(root)?;
        let revision = "a".repeat(40);
        let bin = root.join("bin");
        fs::write(root.join("Cargo.toml"), "[package]\nrust-version='1.100'\n")?;
        fs::write(root.join("Cargo.lock"), "first")?;
        fs::create_dir(root.join("nested"))?;
        fs::write(root.join("nested/Cargo.lock"), "nested")?;
        script(
            &bin.join("git"),
            r#"case "$1" in
rev-parse) printf aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ;;
ls-tree) printf '100644 blob manifest\n100644 blob lock\n' ;;
-c) test "$7" = --output; printf archive > "$8" ;;
*) exit 2 ;;
esac"#,
        )?;
        script(
            &bin.join("tar"),
            r#"test "$1" = -xf; test "$3" = -C
exec /bin/cp -R "$FIXTURE/Cargo.lock" "$FIXTURE/Cargo.toml" "$FIXTURE/nested" "$4""#,
        )?;
        for wrong in ["A".repeat(40), "x".repeat(40), "f".repeat(39)] {
            assert!(
                with_candidate(&mut driver, &wrong, |_, _| panic!("unexpected candidate")).is_err()
            );
        }
        assert!(driver.commands.is_empty());
        assert!(
            with_candidate(&mut driver, &"b".repeat(40), |_, _| panic!(
                "unexpected candidate"
            ))
            .unwrap_err()
            .to_string()
            .contains("source mismatch")
        );
        let mut tree = None;
        with_candidate(&mut driver, &revision, |candidate, dir| {
            assert_eq!(candidate.source, revision);
            assert_eq!(candidate.version, "1.100.0");
            assert_eq!(candidate.files.as_object().unwrap().len(), 3);
            assert_eq!(candidate.locks.as_object().unwrap().len(), 2);
            for path in ["Cargo.lock", "nested/Cargo.lock"] {
                assert_eq!(candidate.locks[path], sha(&root.join(path))?);
            }
            tree = Some(dir.to_owned());
            Ok(json!({"inspected":true}))
        })?;
        assert!(!tree.unwrap().exists());
        let matrix = root.join("missing");
        let absent = run(
            &mut driver,
            Options {
                source: revision.clone(),
                matrix: matrix.clone(),
                benchmark: None,
                fuzz: None,
                require_isolated: true,
            },
        );
        assert_eq!(
            absent.unwrap_err().to_string(),
            format!("{} delivery", LANES[0].name)
        );
        with_candidate(&mut driver, &revision, |candidate, dir| {
            for lane in LANES {
                write_lane(dir, &matrix.join(lane.name), candidate, lane)?;
            }
            Ok(json!({"prepared":true}))
        })?;
        let lane = LANES[0];
        let input = matrix.join(lane.name);
        let evidence_sha256 = sha(&input.join("evidence.json"))?;
        let single = run_lane(
            &mut driver,
            LaneOptions {
                source: revision.clone(),
                lane: lane.name.into(),
                input,
                evidence_sha256,
            },
        );
        assert!(single.is_ok(), "{single:?}");
        let full = run(
            &mut driver,
            Options {
                source: revision.clone(),
                matrix: matrix.clone(),
                benchmark: None,
                fuzz: None,
                require_isolated: true,
            },
        );
        assert!(full.is_ok(), "{full:?}");
        let invalid = run_lane(
            &mut driver,
            LaneOptions {
                source: revision,
                lane: "unknown".to_owned(),
                input: matrix,
                evidence_sha256: "a".repeat(64),
            },
        );
        assert_eq!(invalid.unwrap_err().to_string(), "unknown delivery lane");
        Ok(())
    }

    #[test]
    fn a_workspace_suite_counts_both_ignored_forms_without_accepting_failure() {
        let cargo = "Finished `test` profile [unoptimized]\nRunning tests/fixture";
        let suite = "running 3 tests\ntest first ... ok\ntest second ... ignored\ntest third ... ignored, offline only\ntest result: ok. 1 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.01s";
        assert_eq!(
            workspace_results(suite, cargo, false)
                .err()
                .map(|e| e.to_string()),
            None
        );
        let failed = suite.replace("ignored, offline only", "FAILED");
        assert_eq!(
            workspace_results(&failed, cargo, false)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("unsuccessful workspace test third")
        );
    }
}

#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use std::fs;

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

    #[test]
    fn unix_lane_requires_every_relocation_and_isolated_package() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "delivery-lane")?;
        let source = temp.path().join("tree");
        let root = temp.path().join("evidence");
        let package = root.join("package");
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
        let compiler = format!("rustc 1.100.0\nhost: {}\nrelease: 1.100.0", lane.host);
        let odin = "b".repeat(64);
        fs::create_dir_all(package.join("rust-source"))?;
        for file in ["Cargo.lock", "Cargo.toml"] {
            fs::copy(source.join(file), package.join("rust-source").join(file))?;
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
        let record = json!({"passed":true,"verified":true,"engine_source_id":revision,"trace_cells":134,"trace_sha256":TRACE_SHA256,"expected_sha256":EXPECTED_SHA256,
            "native":{"languages":["rust","c","odin"],"library_sha256":lib_hash,"tool_binary_sha256":{"compiler":odin},"transcript_sha256":transcripts},
            "commands":[{"name":"odin-version","argv":["compiler","version"],"supervision":{"cleanup_verified":true,"returncode":0}}],
            "package_manifest_sha256":pin,"source_manifest_sha256":pin,"artifact_sha256":qualification_inventory(&trace,&[])?});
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
        let evidence = root.join("evidence.json");
        fs::write(&evidence, controller.to_string())?;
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
}

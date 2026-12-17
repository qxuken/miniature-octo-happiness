#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};

    #[test]
    fn offline_minimum_and_lock_set_require_clean_matching_inputs() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "compiler-inputs")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        for (declared, expected) in [
            ("1.100", Some("1.100.0")),
            ("1.100.1", Some("1.100.1")),
            ("1", None),
            ("1.100.0.1", None),
            ("1.x", None),
            ("1.100.", None),
        ] {
            fs::write(
                root.join("Cargo.toml"),
                format!("[package]\nrust-version='{declared}'"),
            )?;
            assert_eq!(minimum(root).ok().as_deref(), expected);
        }
        let renamed = "crates/weekend-db-typed/tests/renamed/Cargo.lock";
        fs::create_dir_all(root.join(renamed).parent().unwrap())?;
        fs::write(root.join(renamed), "renamed")?;
        fs::write(root.join("Cargo.lock"), "workspace")?;
        script(
            &root.join("bin/git"),
            r#"case "$1" in
ls-files) exec /bin/cat "$FIXTURE/index" ;;
hash-object) test "$2" = --no-filters; printf 'aaa\nbbb\n' ;;
*) exit 3 ;;
esac"#,
        )?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "fixture")?;
        let index = root.join("index");
        let lines = format!("100644 aaa 0\tCargo.lock\n100644 bbb 0\t{renamed}\n");
        fs::write(&index, &lines)?;
        let locks = committed_locks(&mut c, root, "good")?;
        assert_eq!(locks.len(), 2);
        for file in ["Cargo.lock", renamed] {
            assert_eq!(locks[file], sha(&root.join(file))?);
        }
        for (name, bad) in [
            ("stage", lines.replace("bbb 0", "bbb 1")),
            ("absent", lines.lines().next().unwrap().to_owned()),
            ("drift", lines.replace("bbb", "ccc")),
        ] {
            fs::write(&index, bad)?;
            assert!(committed_locks(&mut c, root, name).is_err(), "{name}");
        }
        Ok(())
    }

    #[test]
    fn offline_checks_split_the_locked_compile_and_execution_deadlines() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "compiler-plan")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        script(
            &root.join("bin/cargo"),
            r#"case "$1" in
fmt) exit 0 ;;
clippy) test "$2" = --locked ;;
test) test "$2" = --locked; case "$*" in *--no-run) exit 0 ;; *) exit 7 ;; esac ;;
*) exit 8 ;;
esac"#,
        )?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "stage boundary")?;
        assert!(
            run_checks(
                &mut c,
                root,
                &root.join("target"),
                root,
                &root.join("unused")
            )
            .is_err()
        );
        let commands = c.evidence["commands"].as_array().unwrap();
        assert_eq!(commands.len(), 4);
        assert_eq!(commands[2]["name"], "debug-compile");
        assert_eq!(commands[2]["exit_code"], 0);
        assert_eq!(commands[3]["name"], "debug-1");
        assert_eq!(commands[3]["exit_code"], 7);
        let mut compile = commands[2]["argv"].as_array().unwrap().clone();
        assert_eq!(compile.pop(), Some(json!("--no-run")));
        assert_eq!(json!(compile), commands[3]["argv"]);
        Ok(())
    }

    // The "xtask" here only checks the invocation. All receipt contents are
    // assembled independently, with inert bytes in place of native packages.
    fn delivery_fixture(root: &Path, odin: bool, drift: bool) -> Result<Value> {
        let driver = fixture(root)?;
        let xtask = root.join("bin/xtask");
        script(
            &xtask,
            r#"case "$1" in
package) test "$2" = --output; test -f "$3/manifest.json" ;;
artifact-trace) test "$4" = --output; test -f "$5/evidence.json" ;;
*) exit 4 ;;
esac"#,
        )?;
        let compiler = root.join("bin/odin");
        script(&compiler, "exit 9")?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "receipt replay")?;
        let package = c.output.join("package");
        let trace = c.output.join("trace");
        fs::create_dir(&package)?;
        fs::create_dir(&trace)?;
        let source = "a".repeat(40);
        c.evidence["source"] = json!(source);
        let library = Platform::host()?.library();
        let compiler_hash = sha(&compiler)?;
        let combined = json!({"source":source,"source_id":source,"dirty_status":"","verified":true,"candidate_eligible":true,
            "toolchain":"fixture","cargo":"cargo","source_files_sha256":{"Cargo.lock":"lock"},"lockfile_sha256":"lock",
            "attribution_inputs_complete":true,"relocation_verified":true,"panic_strategy":"unwind","runtime_feature_mask":3,
            "cargo_feature_mask":3,"rust_source":{"native_compile_verified":true},"requested_profiles":{"odin":odin},
            "odin":{"verified":odin,"compiler_sha256":compiler_hash}});
        fs::write(package.join("manifest.json"), combined.to_string())?;
        fs::write(package.join(library), "combined")?;
        let pin = sha(&package.join("manifest.json"))?;
        let expected = crate::trace_model::EXPECTED_SHA256;
        let languages = if odin {
            vec!["rust", "c", "odin"]
        } else {
            vec!["rust", "c"]
        };
        let proof = json!({"passed":true,"verified":true,"engine_source_id":source,"package_manifest_sha256":pin,
            "source_manifest_sha256":pin,"trace_cells":134,"native":{"library_sha256":sha(&package.join(library))?,
            "tool_binary_sha256":{(compiler.to_str().unwrap()):compiler_hash},"languages":languages,
            "transcript_sha256":{"rust":expected,"c":if drift{"stale"}else{expected},"odin":expected}}});
        fs::write(trace.join("evidence.json"), proof.to_string())?;
        run_delivery(&mut c, &xtask, "fixture", "lock", odin)?;
        assert_eq!(c.evidence["delivery"]["languages"], json!(languages));
        assert_eq!(c.evidence["delivery"]["odin_verified"], odin);
        for (name, mask) in [("base", 0), ("replication", 1), ("crdt", 2)] {
            let dir = c.output.join("isolated").join(name);
            fs::create_dir_all(&dir)?;
            let mut isolated = combined.clone();
            isolated["features"] = json!(if mask == 0 { "" } else { name });
            isolated["runtime_feature_mask"] = json!(mask);
            isolated["cargo_feature_mask"] = json!(mask);
            fs::write(dir.join("manifest.json"), isolated.to_string())?;
            fs::write(dir.join(library), name)?;
        }
        run_isolated(&mut c, &xtask, odin)?;
        for (name, mask) in [("base", 0), ("replication", 1), ("crdt", 2)] {
            let row = &c.evidence["isolated"][name];
            assert_eq!(row["feature_mask"], mask);
            assert_eq!(
                row["library_sha256"],
                sha(&c.output.join("isolated").join(name).join(library))?
            );
        }
        Ok(c.evidence)
    }

    #[test]
    fn offline_minimum_delivery_checks_odin_and_every_isolated_library() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "minimum-artifacts")?;
        let result = delivery_fixture(tmp.path(), true, false)?;
        assert_eq!(result["delivery"]["trace_cells"], 134);
        assert_eq!(result["isolated"].as_object().unwrap().len(), 3);
        assert_eq!(result["commands"].as_array().unwrap().len(), 5);
        Ok(())
    }

    #[test]
    fn offline_minimum_delivery_rejects_a_single_stale_consumer() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "stale-consumer")?;
        assert_eq!(
            delivery_fixture(tmp.path(), false, true)
                .unwrap_err()
                .to_string(),
            "minimum-compiler delivered trace mismatch"
        );
        Ok(())
    }

    #[test]
    fn wrong_native_architecture_stops_before_compiler_selection() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "msrv-host-mismatch")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        fs::write(root.join("Cargo.toml"), "[package]\nrust-version='1.100'")?;
        script(
            &root.join("bin/uname"),
            r#"case "$1" in
-a) printf kernel ;;
-m) test -d "$TMPDIR";printf wrong ;;
*) exit 8 ;;
esac"#,
        )?;
        let out = root.join("receipt");
        let err = run(
            &driver,
            Options {
                output: out.clone(),
                odin: false,
                isolated: false,
            },
        )
        .unwrap_err();
        let expected = if cfg!(target_os = "macos") {
            "native arm64 macOS required"
        } else {
            "native Linux architecture mismatch"
        };
        assert_eq!(err.to_string(), expected);
        let report: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(report["passed"], false);
        assert_eq!(report["kernel"], "kernel");
        let cmds = report["commands"].as_array().unwrap();
        assert_eq!(cmds.last().unwrap()["name"], "machine");
        Ok(())
    }
}

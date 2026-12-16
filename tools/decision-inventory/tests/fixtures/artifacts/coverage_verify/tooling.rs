#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::{
        coverage::tests_artifacts::{fixture, script},
        support::Scratch,
    };
    use std::fs;

    // Reconstruct one valid but unqualified parent. The replay must verify its
    // receipt without promoting an empty test binary to measured coverage.
    #[test]
    fn replay_confirms_an_empty_execution_without_granting_coverage() -> Result<()> {
        use crate::coverage_verify::{Options, run};
        let tmp = Scratch::new(&std::env::temp_dir(), "empty-execution")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let dir = root.join("input");
        let revision = "a".repeat(40);
        let bin = root.join("bin");
        script(
            &bin.join("git"),
            r#"case "$1" in
rev-parse) printf aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ;;
status) : ;;
ls-tree) printf '100644 blob fixture' ;;
-c) test "$7" = --output; printf archive > "$8" ;;
*) exit 5 ;;
esac"#,
        )?;
        script(
            &bin.join("tar"),
            r#"test "$1" = -xf; test "$3" = -C
exec /bin/cp -R "$FIXTURE/src" "$FIXTURE/tools" "$FIXTURE/Cargo.toml" "$4""#,
        )?;
        for name in ["object-000/profiles", "build-profiles", "build"] {
            fs::create_dir_all(dir.join(name))?;
        }
        let file = dir.join("build/example");
        fs::write(&file, "inert")?;
        let hash = sha(&file)?;
        let target =
            json!({"name":"example","kind":["bin"],"test":true,"src_path":root.join("src/lib.rs")});
        let metadata = json!({"workspace_root":root,"packages":[{"id":"demo","name":"demo","manifest_path":root.join("Cargo.toml"),"targets":[target]}]});
        fs::write(root.join("packages"), metadata.to_string())?;
        let emitted = json!({"reason":"compiler-artifact","package_id":"demo","target":target,"profile":{"test":true},"executable":file});
        let end = json!({"reason":"build-finished","success":true});
        let artifact = json!({"object":file,"package_id":"demo","label":"demo::example","profile_test":true,
            "kind":["bin"],"selected":true,"eligible":true,"cwd":root,"object_sha256":hash});
        let mut result = artifact.clone();
        result.as_object_mut().unwrap().extend(
            json!({"pid":9,"status":"unqualified-empty-tests","test_exit":0,
            "all_raw_profiles":[],"child_profiles_qualified":false})
            .as_object()
            .unwrap()
            .clone(),
        );
        fs::write(dir.join("object-000/evidence.json"), result.to_string())?;
        let version = "synthetic compiler\nhost: fixture";
        let mut calibration = json!({});
        let mut commands = vec![];
        let mut stage = |name: &str, args: Value, out: &str| -> Result<()> {
            let p = json!({"returncode":0,"pid":9,"cleanup_verified":true,"failure":null,"cleanup_failure":null,
                "cancelled":false,"timed_out":false,"stopped":false,"stdout_bytes":out.len(),"stderr_bytes":0});
            let stdout = format!("{name}.stdout.log");
            let stderr = format!("{name}.stderr.log");
            fs::write(dir.join(&stdout), out)?;
            fs::write(dir.join(&stderr), "")?;
            fs::write(dir.join(format!("{name}.process.json")), p.to_string())?;
            commands.push(json!({"name":name,"supervision":p,"cwd":root,"argv":args,"passed":true,"exit_code":0,
                "invocation_error":null,"stdout":stdout,"stderr":stderr}));
            Ok(())
        };
        stage("source", json!(["git", "rev-parse", "HEAD"]), &revision)?;
        stage("dirty", json!(["git", "status", "--porcelain"]), "")?;
        stage(
            "rustc-version",
            json!(["rustc", "+fixture", "-vV"]),
            version,
        )?;
        stage(
            "sysroot",
            json!(["rustc", "+fixture", "--print", "sysroot"]),
            root.to_str().unwrap(),
        )?;
        stage(
            "llvm-version",
            json!(["llvm-cov", "--version"]),
            "synthetic",
        )?;
        stage("calibration-build", json!(["compiler"]), "")?;
        for (case, n) in [("partial", 2), ("branch-complete", 6), ("complete", 6)] {
            calibration[case] = json!({"branches":{"count":6,"covered":n}});
            for suffix in ["", "-merge", "-export"] {
                stage(
                    &format!("calibration-{case}{suffix}"),
                    json!(["fixture"]),
                    "",
                )?;
            }
        }
        stage(
            "metadata",
            json!(["cargo", "metadata"]),
            &metadata.to_string(),
        )?;
        stage(
            "build",
            json!([
                "cargo",
                "+fixture",
                "test",
                "--offline",
                "--locked",
                "--workspace",
                "--all-features",
                "--no-run",
                "--message-format=json"
            ]),
            &format!("{emitted}\n{end}"),
        )?;
        stage(
            "object-000-tests",
            json!([file]),
            "test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s",
        )?;
        let inputs = crate::assurance::snapshot(root)?;
        let evidence = json!({"passed":false,"status":"degraded-separated-reports","source":revision,"dirty":false,"cancelled":false,
            "source_hashes":inputs,"fixture_sha256":inputs["tools/coverage-fixture.rs"],"compiler":version,"llvm_cov":"synthetic","flags":coverage::Mode::Branch.flags(),
            "exclusions":coverage::with_sysroot(&driver,root)?,"build_profiles_unqualified":[],"artifacts":[artifact],"commands":commands,"llvm_diagnostics":[],"results":[result],"calibration":calibration});
        let pin = dir.join("evidence.json");
        fs::write(&pin, evidence.to_string())?;
        let opts = |output: &str, digest: String| Options {
            revision: revision.clone(),
            fixture_commit: None,
            input: dir.clone(),
            evidence_sha256: digest,
            output: root.join(output),
            toolchain: "fixture".into(),
            select: vec!["demo::example".into()],
            require_children: false,
            xtask_report: false,
        };
        run(&driver, opts("parent", sha(&pin)?))?;
        let receipt: Value = serde_json::from_slice(&fs::read(root.join("parent/evidence.json"))?)?;
        assert_eq!(receipt["verified"], true);
        assert_eq!(receipt["replay"]["attempted"], 1);
        assert_eq!(receipt["replay"]["measured"], 0);
        assert_eq!(receipt["replay"]["unqualified"], 1);
        assert_eq!(receipt["replay"]["all_selected_qualified"], false);
        assert!(
            run(&driver, opts("drift", "b".repeat(64)))
                .unwrap_err()
                .to_string()
                .contains("campaign digest mismatch")
        );
        Ok(())
    }

    #[test]
    fn aggregate_keeps_shared_inputs_and_rejects_overflow() -> Result<()> {
        let entry = "xtask/src/main.rs";
        let shared = "tools/sqlite-baseline/src/workload.rs";
        let gaps = "xtask/src/other.rs";
        let inputs = json!({(entry):"pin",(shared):"pin",(gaps):"pin"});
        let row = json!({"branches":0,"covered_branches":0,"regions":1,"covered_regions":1});
        let mut files =
            BTreeMap::from([(entry.to_string(), row.clone()), (shared.to_string(), row)]);
        let valid = aggregate(&inputs, "xtask::xtask", files.clone())?;
        assert_eq!(valid["branch_status"], "no-mapped-branches");
        assert_eq!(valid["regions"], 2);
        assert_eq!(valid["unmapped_xtask_sources"], json!([gaps]));
        files.get_mut(shared).unwrap()["regions"] = json!(u64::MAX);
        assert_eq!(
            aggregate(&inputs, "xtask::xtask", files)
                .unwrap_err()
                .to_string(),
            "coverage count overflow"
        );
        Ok(())
    }
}

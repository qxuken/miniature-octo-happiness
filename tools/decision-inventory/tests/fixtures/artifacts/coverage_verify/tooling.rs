#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::{
        coverage::tests_artifacts::{fixture, script},
        support::Scratch,
    };
    use std::fs;
    #[test]
    fn aggregate_only_allows_shared_support_for_the_exact_test_entry() {
        let entry = "xtask/tests/commands.rs";
        let support = "tests/support/coverage_child.rs";
        let other = "xtask/tests/supervise.rs";
        let main = "xtask/src/main.rs";
        let inputs = json!({(entry):"pin",(support):"pin",(other):"pin",(main):"pin","xtask/src/notes.txt":"not Rust"});
        let row = json!({"branches":1,"covered_branches":1,"regions":2,"covered_regions":2});
        let add = |label: &str, files: &[&str]| {
            aggregate(
                &inputs,
                label,
                files
                    .iter()
                    .map(|key| (key.to_string(), row.clone()))
                    .collect(),
            )
        };
        assert_eq!(
            add("xtask::commands", &[entry, support])
                .ok()
                .map(|v| v["regions"].clone()),
            Some(json!(4))
        );
        assert!(add("xtask::commands", &[entry, other]).is_err());
        assert!(add("xtask::supervise", &[entry, support]).is_err());
        assert!(add("xtask::unlisted", &[entry]).is_err());
        assert_eq!(
            add("xtask::xtask", &[main])
                .ok()
                .map(|v| v["unmapped_xtask_sources"].clone()),
            Some(json!([]))
        );
    }

    // Reconstruct one valid but unqualified parent. The replay must verify its
    // receipt without promoting an empty test binary to measured coverage.
    #[test]
    fn replay_confirms_an_empty_execution_without_granting_coverage() -> Result<()> {
        replay(Sample::Empty)
    }

    #[test]
    fn measured_parents_require_full_profile_and_calibration_replay() -> Result<()> {
        replay(Sample::Measured)
    }

    #[test]
    fn production_measurements_cannot_satisfy_a_requested_tooling_report() -> Result<()> {
        replay(Sample::MissingTooling)
    }

    #[test]
    fn tooling_and_children_stay_outside_production_results() -> Result<()> {
        replay(Sample::Tooling)
    }

    #[test]
    fn condition_replay_requires_the_branch_complete_calibration() -> Result<()> {
        replay(Sample::Condition)
    }

    enum Sample {
        Condition,
        Empty,
        Measured,
        MissingTooling,
        Tooling,
    }

    // Construct independent collector records. The verifier sees only inert
    // object bytes, recorded outputs and the private LLVM stand-ins.
    fn replay(sample: Sample) -> Result<()> {
        use crate::coverage_verify::{Options, run};
        let condition = matches!(sample, Sample::Condition);
        let empty = matches!(sample, Sample::Empty | Sample::Condition);
        let tooling = matches!(sample, Sample::Tooling);
        let measured = matches!(sample, Sample::Measured | Sample::MissingTooling);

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
exec /bin/cp -R "$FIXTURE/src" "$FIXTURE/tools" "$FIXTURE/xtask" "$FIXTURE/Cargo.toml" "$4""#,
        )?;
        fs::create_dir_all(dir.join("build-profiles"))?;
        fs::create_dir(dir.join("build"))?;
        fs::create_dir_all(root.join("xtask/src"))?;
        fs::create_dir_all(root.join("xtask/tests"))?;
        let pkg = if tooling { "xtask" } else { "demo" };
        fs::write(
            root.join("Cargo.toml"),
            format!("[package]\nname='{pkg}'\n"),
        )?;
        let specs: &[(&str, &str, &str, usize)] = if tooling {
            &[
                ("commands", "test", "xtask/tests/commands.rs", 12),
                ("supervise", "test", "xtask/tests/supervise.rs", 15),
                ("xtask", "bin", "xtask/src/main.rs", 0),
            ]
        } else {
            &[("example", "bin", "src/lib.rs", 0)]
        };
        let mut targets = Vec::new();
        let mut artifacts = Vec::new();
        let mut build = Vec::new();
        let mut results = Vec::new();
        let mut select = Vec::new();
        let mut stages = Vec::new();
        let child = dir.join("build/child");
        let mut diagnostics = vec![];
        for (i, &(name, kind, src, count)) in specs.iter().enumerate() {
            let stage = format!("object-{i:03}");
            let obj = dir.join(&stage);
            fs::create_dir_all(obj.join("profiles"))?;
            let file = dir.join("build").join(name);
            fs::write(&file, name)?;
            if tooling {
                fs::write(root.join(src), "fn main() {}")?;
            }
            let target = json!({"name":name,"kind":[kind],"test":true,"src_path":root.join(src)});
            let label = format!("{pkg}::{name}");
            let mut artifact = |path: &Path, selected: bool| -> Result<Value> {
                build.push(json!({"reason":"compiler-artifact","package_id":pkg,"target":target,"profile":{"test":selected},"executable":path}).to_string());
                let row = json!({"object":path,"package_id":pkg,"label":label,"profile_test":selected,
                    "kind":[kind],"selected":selected,"eligible":selected,"cwd":root,"object_sha256":sha(path)?});
                artifacts.push(row.clone());
                Ok(row)
            };
            let mut result = artifact(&file, true)?;
            if tooling && name == "xtask" {
                fs::write(&child, "inert child")?;
                artifact(&child, false)?;
            }
            targets.push(target);
            select.push(label);
            result.as_object_mut().unwrap().extend(
                json!({"pid":9,"status":"unqualified-empty-tests","test_exit":0,
                "all_raw_profiles":[],"child_profiles_qualified":false})
                .as_object()
                .unwrap()
                .clone(),
            );
            let passed = u8::from(!empty);
            stages.push((format!("{stage}-tests"),json!([file]),format!("test result: ok. {passed} passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s")));
            if !empty {
                let raw = |pid: usize| -> Result<Value> {
                    let name = format!("{pid}-unit.profraw");
                    let file = obj.join("profiles").join(&name);
                    fs::write(&file, name.as_bytes())?;
                    Ok(json!({"pid":pid,"path":name,"sha256":sha(&file)?,"name_valid":true}))
                };
                let parent = raw(9)?;
                let mut launches = json!({});
                let mut children = vec![];
                fs::create_dir(obj.join("launches"))?;
                for pid in 20..20 + count {
                    launches[pid.to_string()] = json!(child);
                    fs::write(
                        obj.join("launches").join(pid.to_string()),
                        child.to_str().unwrap(),
                    )?;
                    children.push(raw(pid)?);
                }
                let all = std::iter::once(parent.clone())
                    .chain(children.iter().cloned())
                    .collect::<Vec<_>>();
                let totals = if tooling {
                    json!({"branches":{"count":0,"covered":0}})
                } else {
                    json!({"branches":{"count":2,"covered":1},"regions":{"count":3,"covered":2}})
                };
                let export=json!({"data":[{"totals":totals,"files":[{"filename":root.join("src/lib.rs")}]}]}).to_string();
                fs::write(root.join("export"), &export)?;
                fs::write(obj.join("export.json"), &export)?;
                fs::write(obj.join("parent.profdata"), "merged")?;
                let status = if tooling {
                    "unqualified-empty-production-scope"
                } else {
                    "measured-parent-object"
                };
                result.as_object_mut().unwrap().extend(json!({"status":status,"tests_passed":1,"direct_launches":launches,
                    "child_profiles_unqualified":children,"parent_profiles":[parent],"all_raw_profiles":all,
                    "totals_for_this_object_only":totals,"profile_sha256":sha(&obj.join("parent.profdata"))?}).as_object().unwrap().clone());
                if !tooling {
                    result["measured_files"] = json!([root.join("src/lib.rs")]);
                }
                for (suffix, args, out) in [
                    (
                        "merge",
                        json!([
                            "llvm-profdata",
                            "merge",
                            "-sparse",
                            parent["path"],
                            "-o",
                            "parent.profdata"
                        ]),
                        String::new(),
                    ),
                    ("report", json!(["llvm-cov", "report"]), String::new()),
                    ("export", json!(["llvm-cov", "export"]), export),
                    ("html", json!(["llvm-cov", "show"]), String::new()),
                ] {
                    if tooling && suffix == "html" {
                        continue;
                    }
                    let key = format!("{stage}-{suffix}");
                    diagnostics
                        .push(json!({"stage":key,"command":args,"returncode":0,"stderr":""}));
                    stages.push((key, args, out));
                }
                if tooling {
                    let summary = json!({"branches":{"count":2,"covered":1,"notcovered":1},"regions":{"count":3,"covered":2,"notcovered":1}});
                    fs::write(root.join(format!("report-{name}")),json!({"data":[{"totals":{},"files":[{"filename":root.join(src),"summary":summary}]}]}).to_string())?;
                }
            }
            fs::write(obj.join("evidence.json"), result.to_string())?;
            results.push(result);
        }
        if tooling {
            script(
                &root.join("lib/rustlib/fixture/bin/llvm-cov"),
                r#"case "$1" in
--version) printf synthetic ;;
export)
    if [ "$2" = -summary-only ]; then
        name=${3##*/}
        if [ "$name" = child ]; then name=xtask; fi
        exec /bin/cat "$FIXTURE/report-$name"
    fi
    exec /bin/cat "$FIXTURE/export" ;;
*) exit 7 ;;
esac"#,
            )?;
        }
        let metadata = json!({"workspace_root":root,"packages":[{"id":pkg,"name":pkg,"manifest_path":root.join("Cargo.toml"),"targets":targets}]});
        fs::write(root.join("packages"), metadata.to_string())?;
        build.push(json!({"reason":"build-finished","success":true}).to_string());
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
            &build.join("\n"),
        )?;
        for (key, argv, log) in stages {
            stage(&key, argv, &log)?;
        }
        let status = if measured {
            "completed-separated-reports"
        } else {
            "degraded-separated-reports"
        };
        let inputs = crate::assurance::snapshot(root)?;
        let evidence = json!({"passed":measured,"status":status,"source":revision,"dirty":false,"cancelled":false,
            "source_hashes":inputs,"fixture_sha256":inputs["tools/coverage-fixture.rs"],"compiler":version,"llvm_cov":"synthetic","flags":if condition{coverage::Mode::Condition.flags()}else{coverage::Mode::Branch.flags()},
            "exclusions":coverage::with_sysroot(&driver,root)?,"build_profiles_unqualified":[],"artifacts":artifacts,"commands":commands,"llvm_diagnostics":diagnostics,"results":results,"calibration":calibration});
        let pin = dir.join("evidence.json");
        fs::write(&pin, evidence.to_string())?;
        let opts = |output: &str, digest: String| Options {
            revision: revision.clone(),
            fixture_commit: None,
            input: dir.clone(),
            evidence_sha256: digest,
            output: root.join(output),
            toolchain: "fixture".into(),
            select: select.clone(),
            require_children: tooling,
            xtask_report: tooling || matches!(sample, Sample::MissingTooling),
        };
        let checked = run(&driver, opts("parent", sha(&pin)?));
        if matches!(sample, Sample::MissingTooling) {
            assert_eq!(
                checked.err().map(|e| e.to_string()).as_deref(),
                Some("expected all xtask harnesses")
            );
            assert!(!root.join("parent/xtask.json").exists());
            return Ok(());
        }
        assert_eq!(checked.err().map(|error| format!("{error:#}")), None);
        if condition {
            let mut bad = evidence.clone();
            bad["calibration"]["branch-complete"]["branches"]["covered"] = json!(5);
            fs::write(&pin, bad.to_string())?;
            let changed = run(&driver, opts("wrong-calibration", sha(&pin)?));
            assert!(changed.err().is_some_and(|e| {
                format!("{e:#}").contains("calibration must measure exactly six branch outcomes")
            }));
            fs::write(&pin, evidence.to_string())?;
        }
        let receipt: Value = serde_json::from_slice(&fs::read(root.join("parent/evidence.json"))?)?;
        assert_eq!(receipt["verified"], true);
        assert_eq!(receipt["replay"]["attempted"], specs.len());
        assert_eq!(receipt["replay"]["measured"], usize::from(measured));
        assert_eq!(
            receipt["replay"]["unqualified"],
            specs.len() - usize::from(measured)
        );
        assert_eq!(receipt["replay"]["all_selected_qualified"], measured);
        let csv = fs::read_to_string(root.join("parent/reports.csv"))?;
        assert_eq!(csv.lines().count(), 1 + specs.len());
        for label in &select {
            assert!(csv.contains(label));
        }
        assert_eq!(root.join("parent/children.json").exists(), tooling);
        assert_eq!(root.join("parent/xtask.json").exists(), tooling);
        if tooling {
            for (file, key) in [
                ("children.json", "child_replay"),
                ("xtask.json", "tooling_replay"),
            ] {
                let saved: Value =
                    serde_json::from_slice(&fs::read(root.join("parent").join(file))?)?;
                assert_eq!(receipt[key], saved);
                assert_eq!(saved["evidence_sha256"], sha(&pin)?);
            }
            let recomputed = super::receipt(&receipt, &evidence);
            assert!(recomputed.is_ok());
            let recomputed = recomputed?;
            assert_eq!(recomputed["targets"].as_object().unwrap().len(), 3);
            for label in &select {
                assert_eq!(recomputed["targets"][label]["covered_branches"], 1);
                assert_eq!(
                    recomputed["targets"][label]["profile_sha256"],
                    receipt["tooling_replay"]["targets"][label]["profile_sha256"]
                );
            }
            let direct = &receipt["child_replay"]["direct_children"];
            assert_eq!(direct.as_array().unwrap().len(), 2);
            for (i, n) in [12, 15].into_iter().enumerate() {
                let label = format!("object-{i:03}-children-merge");
                let args = &receipt["commands"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| r["name"] == label)
                    .unwrap()["argv"];
                assert_eq!(args.as_array().unwrap().len(), 5 + n);
                for offset in 0..n {
                    let name = format!("{}-unit.profraw", 20 + offset);
                    assert!(args[offset + 3].as_str().unwrap().ends_with(&name));
                }
                assert_eq!(direct[i]["profiles"], n);
                assert_eq!(direct[i]["scope"], "tooling only");
            }
            for label in &select {
                assert_eq!(
                    receipt["tooling_replay"]["targets"][label]["covered_regions"],
                    2
                );
            }
        }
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

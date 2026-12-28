#[cfg(test)]
pub(crate) mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    // All six parent objects, five child partitions and three tooling reports
    // use one collector. Only the three application parents count as measured.
    pub(crate) fn native_receipts(revision: &str, triple: &str) -> (Value, Value) {
        use sha2::{Digest, Sha256};
        let hash = "b".repeat(64);
        let profile = "c".repeat(64);
        let mut sources = json!({"tools/coverage-fixture.rs":"fixture"});
        let mut artifacts = Vec::new();
        let mut rows = Vec::new();
        let mut groups = Vec::new();
        let mut targets = json!({});
        let raw = |pid: u64| json!({"pid":pid,"path":format!("{pid}-fixture.profraw"),"name_valid":true,"sha256":profile});
        let tooling = |entry: &str| {
            json!({
                "branches":2,"covered_branches":1,"branch_status":"measured","regions":4,"covered_regions":2,
                "unmapped_xtask_sources":[],
                "files":{(entry):{"branches":2,"covered_branches":1,"regions":4,"covered_regions":2}}
            })
        };
        for app in ["study-peer", "weekend-replicate", "xtask"] {
            artifacts.push(json!({"label":format!("{app}::{app}"),"kind":["bin"],"profile_test":false,
                "object":format!("/bin/{app}"),"object_sha256":hash,"package_id":app,"selected":false,"eligible":false}));
        }
        for (app, name, count) in [
            ("study-peer", "cli", 11),
            ("study-peer", "service_diagnostics", 23),
            ("weekend-replicate", "audit_cli", 12),
            ("xtask", "commands", 12),
            ("xtask", "supervise", 15),
            ("xtask", "xtask", 0),
        ] {
            let label = format!("{app}::{name}");
            let parent = json!({"label":label,"package_id":app,"selected":true,"eligible":true,"profile_test":true,"object_sha256":hash});
            artifacts.push(parent.clone());
            let mut row = parent;
            let tools = app == "xtask";
            let children = (1..=count).map(raw).collect::<Vec<_>>();
            let launches = (1..=count)
                .map(|pid| (pid, format!("/bin/{app}")))
                .collect::<BTreeMap<_, _>>();
            let mut all = children.clone();
            all.push(raw(99));
            row.as_object_mut().unwrap().extend(json!({
                "pid":99,"direct_launches":launches,"tests_passed":1,"test_exit":0,"child_profiles_qualified":false,
                "profile_sha256":profile,"parent_profiles":[raw(99)],"child_profiles_unqualified":children,"all_raw_profiles":all,
                "status":if tools {"unqualified-empty-production-scope"} else {"measured-parent-object"},
                "totals_for_this_object_only":{"branches":{"count":if tools {0} else {1},"covered":0,"notcovered":if tools {0} else {1}}}
            }).as_object().unwrap().clone());
            rows.push(row);
            let mut group = json!({"parent":label,"binary":app,"object_sha256":hash,"profile_sha256":profile,"profiles":count});
            if tools {
                let entry = if name == "xtask" {
                    "xtask/src/main.rs".to_owned()
                } else {
                    format!("xtask/tests/{name}.rs")
                };
                sources[&entry] = json!("source");
                let mut target = tooling(&entry);
                target["tests_passed"] = json!(1);
                target["object_sha256"] = json!(hash);
                target["profile_sha256"] = json!(profile);
                targets[&label] = target;
                group["scope"] = json!("tooling only");
                group["tooling"] = tooling("xtask/src/main.rs");
            } else {
                let entry = format!("apps/{app}/src/main.rs");
                sources[&entry] = json!("source");
                group["files"] = json!([entry]);
                group["branches"] = json!(2);
                group["covered_branches"] = json!(1);
            }
            if count > 0 {
                groups.push(group);
            }
        }
        let state = "degraded-separated-reports";
        let collector = json!({"source":revision,"dirty":false,"cancelled":false,"status":state,"passed":false,
            "flags":["-C","instrument-coverage","-Z","coverage-options=condition"],"compiler":format!("host: {triple}"),
            "source_hashes":sources,"fixture_sha256":"fixture","artifacts":artifacts,"results":rows});
        let pin = format!("{:x}", Sha256::digest(collector.to_string().as_bytes()));
        let proof = json!({"passed":true,"verified":true,"cancelled":false,"dirty":false,"source":revision,"source_hashes":sources,
            "replay":{"revision":revision,"collector_commit":revision,"selection":[],"toolchain":"nightly-2026-10-09",
                "attempted":6,"measured":3,"unqualified":3,"all_selected_qualified":false,"status":state,"evidence_sha256":pin},
            "child_replay":{"revision":revision,"evidence_sha256":pin,"direct_children":groups},
            "tooling_replay":{"revision":revision,"evidence_sha256":pin,"scope":"xtask parent code including inline tests, separate per executable","targets":targets}});
        (proof, collector)
    }

    #[test]
    fn child_summaries_do_not_mix_parent_and_tooling_counts() -> Result<()> {
        let (proof, collector) = native_receipts(&"a".repeat(40), "aarch64-apple-darwin");
        let result = children::receipt(&proof, &collector);
        assert_eq!(result.as_ref().err().map(|e| e.to_string()), None);
        let report = result?;
        assert_eq!(report.as_object().unwrap().len(), 5);
        let application = &report["study-peer::cli"];
        let tooling = &report["xtask::commands"];
        assert_eq!(application["covered_branches"], 1);
        assert!(application.get("tooling").is_none() && application.get("files").is_none());
        assert_eq!(tooling["tooling"]["covered_regions"], 2);
        assert!(tooling.get("covered_branches").is_none());
        for (i, key) in [(0, "tooling"), (4, "files")] {
            let mut mixed = proof.clone();
            mixed["child_replay"]["direct_children"][i][key] = json!([]);
            assert!(children::receipt(&mixed, &collector).is_err());
        }
        Ok(())
    }

    #[test]
    fn archived_llvm_stages_require_both_streams_and_matching_diagnostics() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "archived-stages")?;
        let root = scratch.path();
        let mut proof = json!({"commands":[],"llvm_diagnostics":[]});
        for (name, tool) in [("merge", "llvm-profdata"), ("report", "llvm-cov")] {
            let out = format!("{name}.stdout.log");
            let err = format!("{name}.stderr.log");
            fs::write(root.join(&out), "ok")?;
            fs::write(root.join(&err), "")?;
            let report = json!({"returncode":0,"cleanup_verified":true,"cleanup_failure":null,"failure":null,"timed_out":false,"stopped":false,"cancelled":false,"stdout_bytes":2,"stderr_bytes":0});
            fs::write(
                root.join(format!("{name}.process.json")),
                report.to_string(),
            )?;
            proof["commands"].as_array_mut().unwrap().push(json!({"name":name,"argv":[tool],"invocation_error":null,"exit_code":0,"passed":true,"stdout":out,"stderr":err,"supervision":report}));
            proof["llvm_diagnostics"]
                .as_array_mut()
                .unwrap()
                .push(json!({"stage":name,"command":[tool],"returncode":0,"stderr":""}));
        }
        let valid = commands(root, &proof);
        assert_eq!(valid.map(|v| v.len()).ok(), Some(2));
        let mut altered = proof.clone();
        altered["llvm_diagnostics"][1]["stderr"] = json!("warning");
        assert!(
            commands(root, &altered).is_err_and(|e| e.to_string() == "LLVM diagnostic at report")
        );
        altered["llvm_diagnostics"].as_array_mut().unwrap().pop();
        assert!(
            commands(root, &altered)
                .is_err_and(|e| e.to_string() == "missing LLVM diagnostics for report")
        );
        fs::write(root.join("merge.stderr.log"), "changed")?;
        assert!(
            commands(root, &proof)
                .is_err_and(|e| e.to_string() == "invalid stderr receipt for merge")
        );
        Ok(())
    }

    #[test]
    fn artifact_selection_requires_the_recorded_file_and_matching_manifest() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "artifact-inventory")?;
        let root = temp.path();
        fs::create_dir(root.join("build"))?;
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\n")?;
        let target =
            json!({"name":"check","kind":["bin"],"test":true,"src_path":"/origin/src/main.rs"});
        let mut metadata = json!({"workspace_root":"/origin","packages":[{"manifest_path":"/origin/Cargo.toml","name":"sample","id":"sample-id","targets":[target]}]});
        fs::write(root.join("metadata.stdout.log"), metadata.to_string())?;
        let targets = target_set(&metadata)?;
        assert_eq!(targets.len(), 1);
        assert_eq!(
            targets[Path::new("Cargo.toml")][0]["src_path"],
            "src/main.rs"
        );
        let file = root.join("build/check");
        fs::write(&file, "executable bytes")?;
        let pin = sha(&file)?;
        let artifact = json!({"reason":"compiler-artifact","package_id":"sample-id","target":target,"profile":{"test":true},"executable":file});
        let finished = json!({"reason":"build-finished","success":true});
        let build = root.join("build.stdout.log");
        fs::write(&build, format!("{artifact}\n{finished}\n"))?;
        let row = json!({"object":file,"package_id":"sample-id","label":"sample::check","profile_test":true,"kind":["bin"],"selected":true,"eligible":true,"cwd":"/origin","object_sha256":pin});
        let receipt = json!({"artifacts":[row],"results":[row]});
        let labels = ["sample::check".to_owned()];
        assert_eq!(inventory(root, root, &receipt, &labels)?, [file.clone()]);
        assert!(inventory(root, root, &receipt, &["unknown".to_owned()]).is_err());
        for key in [
            "package_id",
            "profile_test",
            "label",
            "kind",
            "selected",
            "eligible",
            "cwd",
            "object_sha256",
        ] {
            let mut bad = receipt.clone();
            bad["artifacts"][0][key] = Value::Null;
            assert!(inventory(root, root, &bad, &labels).is_err(), "{key}");
        }
        fs::create_dir(root.join("by-hash"))?;
        let saved = root.join("by-hash").join(pin);
        fs::rename(&file, &saved)?;
        assert_eq!(inventory(root, root, &receipt, &[])?, [saved.clone()]);
        fs::write(saved, "different")?;
        assert!(inventory(root, root, &receipt, &[]).is_err());
        fs::write(build, format!("{finished}\n{artifact}\n"))?;
        assert!(inventory(root, root, &receipt, &[]).is_err());
        let duplicate = metadata["packages"][0].clone();
        metadata["packages"].as_array_mut().unwrap().push(duplicate);
        assert!(target_set(&metadata).is_err());
        Ok(())
    }

    #[test]
    fn coverage_stages_follow_each_execution_status() -> Result<()> {
        let rows = [
            "unqualified-empty-tests",
            "unqualified-empty-production-scope",
            "measured-parent-object",
        ]
        .map(|status| json!({"status":status}));
        let required = stages(&rows)?;
        assert_eq!(required.len(), 27);
        for (i, count) in [1, 4, 5].into_iter().enumerate() {
            let group = format!("object-{i:03}-");
            assert_eq!(
                required.iter().filter(|s| s.starts_with(&group)).count(),
                count
            );
            assert_eq!(required.contains(&format!("{group}html")), i == 2);
        }
        for wrong in [json!({"status":"unknown"}), json!({})] {
            assert!(stages(&[rows[0].clone(), wrong]).is_err());
        }
        Ok(())
    }

    // The scripts only implement the merge and export interface. They never
    // run the recorded executable or claim any LLVM measurements.
    #[cfg(unix)]
    fn replay_inputs(root: &Path, export: &Value) -> Result<PathBuf> {
        use std::os::unix::fs::PermissionsExt;
        let tools = root.join("standins");
        fs::create_dir(&tools)?;
        fs::write(tools.join("export.json"), export.to_string())?;
        for (name, script) in [
            (
                "llvm-cov",
                r#"test "$1" = export || exit 1
exec cat "${0%/*}/export.json""#,
            ),
            (
                "llvm-profdata",
                r#"test "$1" = merge || exit 1
while [ "$#" -gt 2 ]; do shift; done
test "$1" = -o || exit 1
printf merged > "$2""#,
            ),
        ] {
            let file = tools.join(name);
            fs::write(&file, format!("#!/bin/sh\nset -eu\n{script}\n"))?;
            fs::set_permissions(&file, fs::Permissions::from_mode(0o700))?;
        }
        Ok(tools)
    }

    #[cfg(unix)]
    #[test]
    fn parent_replay_rechecks_the_execution_profile_and_source() -> Result<()> {
        parent_replay(false)
    }

    #[test]
    fn only_percentages_tolerate_numeric_rounding() -> Result<()> {
        parent_replay(true)
    }

    fn parent_replay(rounding: bool) -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "artifact-coverage")?;
        let dir = temp.path();
        let run = Run::new(dir.to_owned());
        let mut campaign = Campaign::detached(&run, Path::new("campaign"), "fixture")?;
        let object = dir.join("object-000");
        fs::create_dir_all(object.join("profiles"))?;
        let filename = "13-sample.profraw";
        let raw = object.join("profiles").join(filename);
        fs::write(&raw, "profile")?;
        let profile = json!({"pid":13,"name_valid":true,"path":filename,"sha256":sha(&raw)?});
        let extra = "13-second.profraw";
        let extra_file = object.join("profiles").join(extra);
        fs::write(&extra_file, "second")?;
        let extra_profile =
            json!({"pid":13,"name_valid":true,"path":extra,"sha256":sha(&extra_file)?});
        let totals = json!({"branches":{"count":4,"covered":3,"percent":75.0},"regions":{"count":7,"covered":6}});
        let export = json!({"data":[{"totals":totals,"files":[{"filename":"/repo/src/lib.rs"},{"filename":"/repo/src/extra.rs"}]}]});
        let llvm = replay_inputs(dir, &export)?;
        let saved = object.join("parent.profdata");
        fs::write(&saved, "merged")?;
        fs::write(object.join("export.json"), export.to_string())?;
        fs::write(dir.join("object-000-export.stdout.log"), export.to_string())?;
        fs::write(
            dir.join("object-000-tests.stdout.log"),
            "test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.1s\n",
        )?;
        let command = json!({"argv":["fixture"],"cwd":"/repo","supervision":{"pid":13}});
        let merge = json!({"argv":["llvm-profdata","merge","-sparse",filename,extra,"-o","parent.profdata"]});
        let replay = Replay {
            dir,
            llvm,
            commands: BTreeMap::from([
                ("object-000-tests", &command),
                ("object-000-merge", &merge),
            ]),
            exclusions: "",
            original: Path::new("/repo"),
            inputs: &json!({"src/lib.rs":"pin","src/extra.rs":"pin"}),
        };
        let row = json!({"label":"fixture","object":"fixture","cwd":"/repo","pid":13,"status":"measured-parent-object","test_exit":0,"child_profiles_qualified":false,"tests_passed":2,"all_raw_profiles":[profile,extra_profile],"parent_profiles":[profile,extra_profile],"child_profiles_unqualified":[],"totals_for_this_object_only":totals,"measured_files":["/repo/src/lib.rs","/repo/src/extra.rs"],"profile_sha256":sha(&saved)?,"object_sha256":"test-digest"});
        let bin = dir.join("data");
        if rounding {
            let mut altered = row.clone();
            altered["totals_for_this_object_only"]["branches"]["count"] = json!(4.0);
            fs::write(object.join("evidence.json"), altered.to_string())?;
            assert_eq!(
                replay
                    .object(&mut campaign, 0, &altered, &bin)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("branches count drift")
            );
            for (label, percent, accepted) in
                [("ulp", 75.0_f64.next_up(), true), ("wrong", 75.01, false)]
            {
                let mut c = Campaign::detached(&run, Path::new(label), "percentage")?;
                let mut altered = row.clone();
                altered["totals_for_this_object_only"]["branches"]["percent"] = json!(percent);
                fs::write(object.join("evidence.json"), altered.to_string())?;
                assert_eq!(
                    replay
                        .object(&mut c, 0, &altered, &bin)
                        .err()
                        .map(|e| e.to_string())
                        .as_deref(),
                    (!accepted).then_some("percentage drift")
                );
            }
            return Ok(());
        }
        fs::write(object.join("evidence.json"), row.to_string())?;
        assert_eq!(
            replay.object(&mut campaign, 0, &row, &bin).ok().as_deref(),
            Some("fixture,measured-parent-object,2,1,2,0,3,4,test-digest\n")
        );
        let recorded = &campaign.evidence["commands"][0]["argv"];
        assert_eq!(recorded[3], json!(raw));
        assert_eq!(recorded[4], json!(extra_file));
        let mut stale = row.clone();
        let mut drift = Campaign::detached(&run, Path::new("drift"), "stale measurement")?;
        stale["totals_for_this_object_only"]["regions"]["covered"] = json!(7);
        fs::write(object.join("evidence.json"), stale.to_string())?;
        assert_eq!(
            replay
                .object(&mut drift, 0, &stale, &bin)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("regions count drift")
        );
        for (key, value) in [
            ("pid", json!(14)),
            ("tests_passed", json!(1)),
            ("parent_profiles", json!([])),
            ("child_profiles_qualified", json!(true)),
        ] {
            let mut bad = row.clone();
            bad[key] = value;
            fs::write(object.join("evidence.json"), bad.to_string())?;
            assert_eq!(
                replay.object(&mut campaign, 0, &bad, &bin).ok(),
                None,
                "{key}"
            );
        }
        fs::write(object.join("evidence.json"), row.to_string())?;
        fs::write(&raw, "changed profile")?;
        assert!(replay.object(&mut campaign, 0, &row, &bin).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn child_and_tooling_reports_keep_separate_mappings() -> Result<()> {
        for (program, label, count) in [
            ("study-peer", "study-peer::cli", 11),
            ("xtask", "xtask::commands", 12),
        ] {
            let temp = Scratch::new(&std::env::temp_dir(), "child-coverage")?;
            let dir = temp.path();
            let run = Run::new(dir.to_owned());
            let mut campaign = Campaign::detached(&run, Path::new("campaign"), "fixture")?;
            let object = dir.join("object-000");
            let binary = dir.join(program);
            fs::write(&binary, "data only")?;
            let digest = sha(&binary)?;
            let artifact = json!({"object":binary,"label":format!("{program}::{program}"),"profile_test":false,"kind":["bin"],"package_id":program,"object_sha256":digest});
            fs::create_dir_all(object.join("launches"))?;
            fs::create_dir(object.join("profiles"))?;
            let mut records = json!({});
            let mut profiles = vec![];
            for pid in 1..=count {
                let name = format!("{pid}-run.profraw");
                let profile = object.join("profiles").join(&name);
                fs::write(&profile, "child")?;
                profiles.push(json!({"pid":pid,"path":name,"sha256":sha(&profile)?}));
                fs::write(
                    object.join("launches").join(pid.to_string()),
                    binary.to_str().unwrap(),
                )?;
                records[pid.to_string()] = json!(binary);
            }
            let row = json!({"pid":99,"label":label,"package_id":program,"direct_launches":records,"child_profiles_unqualified":profiles});
            assert_eq!(
                children::launches(&object.join("launches")).ok(),
                Some(records)
            );
            let source = if program == "xtask" {
                "xtask/src/main.rs"
            } else {
                "apps/study-peer/src/main.rs"
            };
            let totals = json!({"branches":{"count":3,"covered":2,"notcovered":1},"regions":{"count":5,"covered":4,"notcovered":1}});
            let export = json!({"data":[{"totals":totals,"files":[{"filename":format!("/repo/{source}"),"summary":totals}]}]});
            let llvm = replay_inputs(dir, &export)?;
            let inputs = json!({(source):"pin","src/lib.rs":"library"});
            let replay = Replay {
                dir,
                llvm,
                commands: BTreeMap::new(),
                exclusions: "",
                original: Path::new("/repo"),
                inputs: &inputs,
            };
            let mut wrong = artifact.clone();
            wrong["kind"] = json!(["test"]);
            let artifacts = [wrong, artifact];
            if program == "study-peer" {
                fs::create_dir(dir.join("by-hash"))?;
                fs::rename(&binary, dir.join("by-hash").join(&digest))?;
            }
            let result = replay.children(&mut campaign, 0, &row, &artifacts);
            assert!(result.is_ok(), "{result:?}");
            let report = result?;
            assert_eq!(report["binary"], program);
            assert_eq!(report["profiles"], count);
            if program == "xtask" {
                assert_eq!(report["scope"], "tooling only");
                assert_eq!(report["tooling"]["covered_regions"], 4);
                assert!(report.get("branches").is_none());
                fs::write(campaign.output.join("object-000.profdata"), "parent")?;
                let mut parent = json!({"label":"xtask::xtask","tests_passed":3,"status":"unqualified-empty-production-scope","object_sha256":digest});
                let tooling = replay.tooling(&mut campaign, 0, &parent, &binary)?;
                assert_eq!(tooling["covered_branches"], 2);
                assert_eq!(tooling["tests_passed"], 3);
                parent["status"] = json!("measured-parent-object");
                assert!(replay.tooling(&mut campaign, 0, &parent, &binary).is_err());
            } else {
                assert_eq!(report["covered_branches"], 2);
                assert_eq!(report["files"], json!([source]));
                // Read a fresh export for each call. A second, independently
                // mapped file must survive the replay and remain bound.
                let mut multi = export.clone();
                multi["data"][0]["files"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"filename":"/repo/src/lib.rs","summary":totals}));
                let check = |name: &str, data: &Value| -> Result<Value> {
                    let mut separate = Campaign::detached(&run, Path::new(name), "child mappings")?;
                    fs::write(replay.llvm.join("export.json"), data.to_string())?;
                    replay.children(&mut separate, 0, &row, &artifacts)
                };
                let both = check("both", &multi)?;
                assert_eq!(both["files"], json!([source, "src/lib.rs"]));
                multi["data"][0]["files"][1]["filename"] = json!("/repo/src/untracked.rs");
                assert_eq!(
                    check("unbound", &multi)
                        .err()
                        .map(|e| e.to_string())
                        .as_deref(),
                    Some("unbound or repeated child source")
                );
                multi["data"][0]["files"] = json!([]);
                assert_eq!(
                    check("empty", &multi)
                        .err()
                        .map(|e| e.to_string())
                        .as_deref(),
                    Some("missing application mapping or changed child")
                );
                assert!(report.get("tooling").is_none());
            }
            fs::write(object.join("profiles/1-run.profraw"), "drift")?;
            assert!(replay.children(&mut campaign, 0, &row, &artifacts).is_err());
            fs::write(object.join("launches/00"), "duplicate")?;
            assert!(children::launches(&object.join("launches")).is_err());
        }
        Ok(())
    }
    #[test]
    fn archived_test_selection_preserves_every_object_but_executes_only_matching_harnesses()
    -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "coverage-harnesses")?;
        let root = tmp.path();
        let archive = root.join("by-hash");
        fs::create_dir(&archive)?;
        fs::create_dir(root.join("tools"))?;
        fs::write(root.join("Cargo.toml"), "[package]\nname='core'\n")?;
        fs::write(
            root.join("tools/Cargo.toml"),
            "[package]\nname='tools'\n[[bin]]\nname='worker'\nharness=false\n",
        )?;
        let target = |name: &str| json!({"name":name,"kind":["bin"],"test":true});
        let meta = json!({"workspace_root":"/src","packages":[
            {"id":"core","name":"core","manifest_path":"/src/Cargo.toml","targets":[target("reader")]},
            {"id":"tools","name":"tools","manifest_path":"/src/tools/Cargo.toml","targets":[target("worker"),target("planner")]}
        ]});
        let metadata = root.join("metadata.stdout.log");
        fs::write(&metadata, meta.to_string())?;
        let mut lines = vec![json!({"reason":"compiler-artifact","executable":null}).to_string()];
        let mut records = Vec::new();
        let mut files = Vec::new();
        for (pkg, name, cwd, eligible) in [
            ("core", "reader", "/src", true),
            ("tools", "worker", "/src/tools", false),
            ("tools", "planner", "/src/tools", true),
        ] {
            let file = root.join(name);
            fs::write(&file, name)?;
            let digest = sha(&file)?;
            files.push(archive.join(&digest));
            fs::rename(file, archive.join(&digest))?;
            let path = format!("/original/{name}");
            let object = json!({"reason":"compiler-artifact","package_id":pkg,"target":target(name),"profile":{"test":true},"executable":path});
            lines.push(object.to_string());
            records.push(json!({"object":path,"profile_test":true,"package_id":pkg,"label":format!("{pkg}::{name}"),"kind":["bin"],"eligible":eligible,"selected":eligible,"cwd":cwd,"object_sha256":digest}));
        }
        let finish = json!({"reason":"build-finished","success":true});
        let build = root.join("build.stdout.log");
        let data = lines.join("\n");
        fs::write(&build, format!("{data}\n{finish}"))?;
        let all = json!({"artifacts":records,"results":[records[0],records[2]]});
        assert_eq!(
            inventory(root, root, &all, &[]).ok(),
            Some(vec![files[0].clone(), files[2].clone()])
        );
        records[0]["selected"] = json!(false);
        let only = json!({"artifacts":records,"results":[records[2]]});
        let check = || inventory(root, root, &only, &["tools::planner".into()]);
        assert_eq!(check().ok(), Some(vec![files[2].clone()]));
        for malformed in [
            String::new(),
            data.clone(),
            format!("{data}\n{finish}\n{finish}"),
            format!("{}\n{finish}", lines[..3].join("\n")),
            format!(
                "{data}\n{}",
                json!({"reason":"build-finished","success":false})
            ),
        ] {
            fs::write(&build, malformed)?;
            assert!(check().is_err());
        }
        fs::write(&build, format!("{data}\n{finish}"))?;
        let mut changed = meta.clone();
        changed["packages"][1]["manifest_path"] = json!("/other/Cargo.toml");
        fs::write(&metadata, changed.to_string())?;
        assert!(check().is_err());
        fs::write(&metadata, meta.to_string())?;
        fs::write(&files[1], "different")?;
        assert!(
            check().is_err(),
            "even harness=false output must stay bound"
        );
        Ok(())
    }
    #[test]
    fn replay_relativizes_each_target_and_rejects_manifest_or_source_outside_checkout() -> Result<()>
    {
        let root = Path::new("/tree");
        assert_eq!(checkout_key(root, root)?, PathBuf::new());
        assert_eq!(
            checkout_key(root, &root.join("entry"))?,
            PathBuf::from("entry")
        );
        assert_eq!(
            checkout_key(root, &root.join("src/../app/main.rs")).ok(),
            Some(PathBuf::from("app/main.rs"))
        );
        let mut metadata = json!({"workspace_root":root,"packages":[]});
        assert!(target_set(&metadata)?.is_empty());
        metadata["packages"] = json!([
            {"manifest_path":"/tree/Cargo.toml","targets":[]},
            {"manifest_path":"/tree/app/Cargo.toml","targets":[{"src_path":"/tree/app/lib.rs"},{"src_path":"/tree/app/main.rs"}]}
        ]);
        let set = target_set(&metadata)?;
        assert_eq!(set.len(), 2);
        assert_eq!(set[Path::new("Cargo.toml")], json!([]));
        assert_eq!(
            set[Path::new("app/Cargo.toml")],
            json!([{"src_path":"app/lib.rs"},{"src_path":"app/main.rs"}])
        );
        let mut bad = metadata.clone();
        bad["packages"][0]["manifest_path"] = json!("/other/Cargo.toml");
        assert!(target_set(&bad).is_err());
        metadata["packages"][1]["targets"][1]["src_path"] = json!("/other/main.rs");
        assert!(target_set(&metadata).is_err());
        Ok(())
    }

    #[test]
    fn replay_preserves_raw_profile_order_and_rejects_overflowing_counts() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "raw-order")?;
        let mut files = Vec::new();
        let mut rows = Vec::new();
        for pid in [21, 12] {
            let file = tmp.path().join(format!("{pid}-object.profraw"));
            fs::write(&file, pid.to_string())?;
            rows.push(json!({"pid":pid,"path":file,"name_valid":true,"sha256":sha(&file)?}));
            files.push(file);
        }
        assert_eq!(profiles(tmp.path(), &json!(rows)).ok(), Some(files));
        assert!(
            profile_name(
                &json!({"path":"4294967296-x.profraw","pid":4294967296u64,"name_valid":true})
            )
            .is_err()
        );
        for (passed, ignored) in [("18446744073709551616", "0"), ("1", "18446744073709551616")] {
            let line = format!(
                "test result: ok. {passed} passed; 0 failed; {ignored} ignored; 0 measured; 0 filtered out; finished in 0.5s"
            );
            assert!(verdict(&line).unwrap_err().is::<std::num::ParseIntError>());
        }
        Ok(())
    }

    #[test]
    fn checkout_relative_dot_component_keeps_the_source_under_the_checkout() {
        let key = checkout_key(Path::new(""), Path::new("./src/lib.rs"));
        assert_eq!(key.ok(), Some(PathBuf::from("src/lib.rs")));
    }

    #[test]
    fn lexical_parent_cannot_escape_before_a_production_path() {
        let root = Path::new("/old");
        let key = checkout_key(root, &root.join("../src/lib.rs"));
        assert_eq!(
            key.err().map(|error| error.to_string()).as_deref(),
            Some("source outside checkout")
        );
    }
}

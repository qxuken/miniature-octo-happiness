#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn complete_child_and_tooling_receipts_stay_separate_from_parent_counts() -> Result<()> {
        let revision = "a".repeat(40);
        let triple = "aarch64-apple-darwin";
        let (proof, collector) =
            crate::coverage_verify::tests_artifacts::native_receipts(&revision, triple);
        let result = inspect(&revision, triple, &proof, &collector);
        assert_eq!(result.as_ref().err().map(|e| format!("{e:#}")), None);
        let report = result?.report;
        assert_eq!(report["measured"], 3);
        assert_eq!(report["unqualified"], 3);
        assert_eq!(report["children"]["study-peer::cli"]["profiles"], 11);
        assert_eq!(
            report["children"]["xtask::commands"]["scope"],
            "tooling only"
        );
        assert_eq!(
            report["tooling"]["targets"]["xtask::xtask"]["covered_regions"],
            2
        );
        for path in [
            "/child_replay/direct_children/3/profiles",
            "/tooling_replay/targets/xtask::commands/covered_regions",
        ] {
            let mut drift = proof.clone();
            *drift.pointer_mut(path).unwrap() = json!(99);
            assert!(inspect(&revision, triple, &drift, &collector).is_err());
        }
        Ok(())
    }

    #[test]
    fn parent_results_preserve_shared_and_one_sided_gaps_and_reject_scope_drift() -> Result<()> {
        let rev = "a".repeat(40);
        let sources = json!({"tools/coverage-fixture.rs":"fixture"});
        let measured = json!({"eligible":true,"selected":true,"test_exit":0,"child_profiles_qualified":false,"pid":71,
            "object_sha256":"c".repeat(64),"tests_passed":1,"profile_sha256":"d".repeat(64),
            "all_raw_profiles":[{"pid":71,"path":"/raw/71-f.profraw","name_valid":true,"sha256":"f".repeat(64)}],
            "parent_profiles":[{"pid":71,"path":"/raw/71-f.profraw","name_valid":true,"sha256":"f".repeat(64)}],
            "child_profiles_unqualified":[],"totals_for_this_object_only":{"branches":{"count":3,"covered":2,"notcovered":1}},"status":MEASURED});
        let unqualified = json!({"eligible":true,"selected":true,"test_exit":0,"child_profiles_qualified":false,"pid":73,
            "object_sha256":"b".repeat(64),"all_raw_profiles":[],"status":"unqualified-empty-tests"});
        let host = |triple: &str, changed: &str| -> Result<Host> {
            let mut artifacts = vec![json!({"label":"ignored","eligible":false,"selected":false})];
            let mut results = vec![];
            for label in ["core", "shared", "mac", "linux"] {
                artifacts.push(json!({"label":label,"eligible":true,"selected":true}));
                let mut row = if label == "shared" || label == triple {
                    unqualified.clone()
                } else {
                    measured.clone()
                };
                row["label"] = json!(label);
                results.push(row);
            }
            let state = "degraded-separated-reports";
            let source = if changed == "collector" {
                "b".repeat(40)
            } else {
                rev.clone()
            };
            let collector = json!({"source":source,"dirty":false,"cancelled":false,"flags":["-C","instrument-coverage","-Z","coverage-options=condition"],
              "compiler":format!("host: {triple}"),"source_hashes":sources,"fixture_sha256":"fixture","artifacts":artifacts,
              "results":results,"passed":false,"status":state});
            let mut proof = json!({"passed":true,"verified":true,"cancelled":false,"source":rev,"dirty":false,"source_hashes":sources,
              "replay":{"evidence_sha256":digest(collector.to_string().as_bytes()),"revision":rev,"selection":[],"toolchain":"nightly-2026-10-09",
              "collector_commit":source,"attempted":4,"measured":2,"unqualified":2,"all_selected_qualified":false,"status":state}});
            match changed {
                "dirty" => proof["dirty"] = json!(true),
                "source" => proof["source"] = json!("b".repeat(40)),
                "sources" => proof["source_hashes"] = json!({}),
                "child" => proof["child_replay"] = json!({}),
                "missing" => proof["replay"]["attempted"] = json!(3),
                _ => {}
            }
            inspect(&rev, triple, &proof, &collector)
        };
        for bad in ["collector", "dirty", "source", "sources"] {
            let checked = host("mac", bad);
            assert!(
                matches!(&checked,Ok(h) if !h.clean && h.report["same_clean_revision"]==false),
                "{bad}"
            );
        }
        for bad in ["child", "missing"] {
            assert!(host("mac", bad).is_err(), "{bad}");
        }
        let mac = host("mac", "")?;
        let linux = host("linux", "")?;
        assert!(mac.clean && linux.clean);
        let report = compare(&rev, mac, linux)?;
        assert_eq!(report["complete"], false);
        assert_eq!(report["unqualified_on_both"], 1);
        assert_eq!(report["labels"], 4);
        let empty = "unqualified-empty-tests";
        assert_eq!(
            report["gaps"],
            json!({"mac":{"mac":empty,"linux":MEASURED},"linux":{"mac":MEASURED,"linux":empty},"shared":{"mac":empty,"linux":empty}})
        );
        Ok(())
    }

    #[test]
    fn replay_cannot_swap_hosts_or_reuse_changed_collector_bytes() {
        let tmp = Scratch::new(&std::env::temp_dir(), "coverage-pair").unwrap();
        let root = tmp.path();
        let tree = root.join("repo");
        let revision = super::super::tests_planning::tree(&tree, false);
        let sources = json!({"tools/coverage-fixture.rs":"fixture"});
        let stage = |name: &str, triple: &str| {
            let host = root.join(name);
            fs::create_dir_all(&host).unwrap();
            let state = "completed-separated-reports";
            let raw = json!({"pid":71,"path":"/raw/71-f.profraw","name_valid":true,"sha256":"f".repeat(64)});
            let collector=json!({"source":revision,"dirty":false,"cancelled":false,"flags":["-C","instrument-coverage","-Z","coverage-options=condition"],
              "compiler":format!("host: {triple}"),"source_hashes":sources,"fixture_sha256":"fixture","artifacts":[{"label":"core","eligible":true,"selected":true}],
              "results":[{"label":"core","eligible":true,"selected":true,"test_exit":0,"child_profiles_qualified":false,"tests_passed":1,
              "pid":71,"object_sha256":"c".repeat(64),"profile_sha256":"d".repeat(64),
              "all_raw_profiles":[raw],"parent_profiles":[raw],"child_profiles_unqualified":[],
              "totals_for_this_object_only":{"branches":{"count":3,"covered":2,"notcovered":1}},"status":MEASURED}],"passed":true,"status":state}).to_string();
            let proof=json!({"passed":true,"verified":true,"cancelled":false,"source":revision,"dirty":false,"source_hashes":sources,
              "replay":{"evidence_sha256":digest(collector.as_bytes()),"revision":revision,"selection":[],"toolchain":"nightly-2026-10-09",
              "collector_commit":revision,"attempted":1,"measured":1,"unqualified":0,"all_selected_qualified":true,"status":state}}).to_string();
            fs::write(host.join("collector.json"), collector).unwrap();
            fs::write(host.join("replay.json"), &proof).unwrap();
            digest(proof.as_bytes())
        };
        let mac = stage("mac", "aarch64-apple-darwin");
        let linux = stage("linux", "aarch64-unknown-linux-gnu");
        let compare = |mac: &str, linux: &str| {
            run(
                &Run::new(tree.clone()),
                Options {
                    revision: revision.clone(),
                    input: root.to_owned(),
                    mac_sha256: mac.to_owned(),
                    linux_sha256: linux.to_owned(),
                },
            )
        };
        compare(&mac, &linux).unwrap();
        assert!(compare(&linux, &mac).is_err());
        let report = pair(root, &revision, &mac, &linux, Some(&sources)).unwrap();
        assert_eq!(report["complete"], true);
        assert_eq!(report["labels"], 1);
        assert_eq!(report["mac"]["replay_sha256"], mac);
        assert_eq!(report["linux"]["replay_sha256"], linux);
        assert!(pair(root, &revision, &linux, &mac, None).is_err());
        assert!(pair(root, &revision, &mac, &linux, Some(&json!({}))).is_err());
        fs::write(root.join("linux/collector.json"), "{}").unwrap();
        assert!(pair(root, &revision, &mac, &linux, None).is_err());
        let duplicate = stage("linux", "aarch64-apple-darwin");
        assert!(pair(root, &revision, &mac, &duplicate, None).is_err());
    }

    #[test]
    fn archived_profiles_must_have_distinct_names_and_valid_digests_even_for_children() -> Result<()>
    {
        let parent =
            json!({"pid":7,"name_valid":true,"path":"7-main.profraw","sha256":"a".repeat(64)});
        let child =
            json!({"pid":8,"name_valid":true,"path":"8-child.profraw","sha256":"b".repeat(64)});
        let mut row = json!({"pid":7,"all_raw_profiles":[parent,child]});
        let (parents, children) = profiles(&row)?;
        assert_eq!(parents, [&parent]);
        assert_eq!(children, [&child]);
        row["all_raw_profiles"][1]["sha256"] = json!("BAD");
        assert_eq!(
            profiles(&row).err().map(|e| e.to_string()).as_deref(),
            Some("invalid coverage digest")
        );
        row["all_raw_profiles"][1] = parent;
        assert_eq!(
            profiles(&row).err().map(|e| e.to_string()).as_deref(),
            Some("duplicate raw profile")
        );
        Ok(())
    }
}

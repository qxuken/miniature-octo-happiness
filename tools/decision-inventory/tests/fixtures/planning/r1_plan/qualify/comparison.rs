#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;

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
}

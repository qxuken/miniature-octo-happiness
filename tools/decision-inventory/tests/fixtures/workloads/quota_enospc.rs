#[cfg(test)]
mod tests_workloads {
    use super::*;
    use std::{os::unix::fs::PermissionsExt, process::Command};

    #[test]
    fn offline_worker_copyback_requires_a_complete_receipt_and_unchanged_driver() {
        let scratch =
            crate::support::Scratch::new(&std::env::temp_dir(), "quota-controller").unwrap();
        let root = scratch.path();
        let (mut ctx, revision) = crate::source_archive::tests_workloads::frozen(root);
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .env_clear()
                    .envs(&ctx.env)
                    .current_dir(root)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["read-tree", "HEAD"]);
        git(&["checkout-index", "--all"]);
        let mut expected = inventory(root, &[".git"]).unwrap();
        let mut overlay = BTreeMap::new();
        for file in DRIVER {
            let name = format!("tools/resource-envelope/{file}");
            let path = root.join(&name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, format!("current {file}")).unwrap();
            let digest = sha(&path).unwrap();
            overlay.insert(name.clone(), digest.clone());
            expected.insert(name, digest);
        }
        fs::create_dir_all(root.join("xtask/src")).unwrap();
        fs::write(root.join("xtask/src/main.rs"), b"fn main() {}").unwrap();
        git(&["add", "xtask"]);
        let tools = root.join("bin");
        fs::create_dir(&tools).unwrap();
        let docker = tools.join("docker");
        // The worker transcript is synthetic. The controller archives the
        // actual private Git fixture and independently rehashes the result.
        fs::write(
            &docker,
            r#"#!/bin/sh
set -eu
case "$1" in
 image) printf '%s\n' "$4" ;;
 volume|rm|ps) : ;;
 run) test "$2" = --pull=never ;;
 cp) /bin/mkdir "$3"; /bin/cp receipt "$3/evidence.json" ;;
 *) exit 2 ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&docker, fs::Permissions::from_mode(0o700)).unwrap();
        ctx.env.insert(
            "PATH".into(),
            std::env::join_paths([tools, PathBuf::from("/usr/bin"), PathBuf::from("/bin")])
                .unwrap(),
        );
        let image = format!("sha256:{}", "d".repeat(64));
        for (name, ok) in [("complete", true), ("partial", false)] {
            let output = root.join(name);
            let receipt = json!({"verified":true,"passed":true,"maintenance_cases":if ok {json!(["backup","restore","compact"])}else{json!(["backup","restore"])},"engine_source_hashes":expected,"artifact_sha256":{}});
            fs::write(root.join("receipt"), receipt.to_string()).unwrap();
            let result = run(
                &ctx,
                Options {
                    output: output.clone(),
                    revision: revision.clone(),
                    docker_image: image.clone(),
                    worker: None,
                },
            );
            assert_eq!(result.is_ok(), ok, "{result:?}");
            let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(proof["verified"], ok);
            assert_eq!(proof["passed"], ok);
            assert_eq!(proof["engine_source"], revision);
            assert_eq!(proof["engine_source_hashes"], json!(expected));
            assert_eq!(proof["driver_overlay"], json!(overlay));
            assert_eq!(proof["docker"]["image"], image);
            assert_eq!(proof["docker"]["cleanup_verified"], true);
            if ok {
                assert_eq!(
                    proof["worker_evidence_sha256"],
                    sha(&output.join("result/evidence.json")).unwrap()
                );
            } else {
                assert_eq!(proof["error"], "worker did not fully qualify");
                assert!(proof.get("worker_evidence_sha256").is_none());
            }
        }
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn worker_request_on_a_non_linux_host_never_enters_the_controller() {
        let scratch = crate::support::Scratch::new(&std::env::temp_dir(), "worker-host").unwrap();
        let result = run(
            &Run::new(scratch.path().into()),
            Options {
                output: scratch.path().into(),
                revision: "unused".into(),
                docker_image: "unused".into(),
                worker: Some(scratch.path().into()),
            },
        );
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("native Linux worker required")
        );
    }
}

#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn offline_legacy_windows_fixture_rewrites_only_unique_platform_inputs() -> Result<()> {
        let legacy = r#"#![cfg(any(target_os = "macos", target_os = "linux"))]
use std::{
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    fs,
};
impl Peer {
    fn new(
        log: &Log,
    ) -> Self {
        let path = std::env::temp_dir().join("case");
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        let active = path.join("current");
        fs::DirBuilder::new().mode(0o700).create(&active).unwrap();
    fs::set_permissions(active.join("key.der"), fs::Permissions::from_mode(0o600)).unwrap();
        Self(Command::new(BIN))
    }
}
#[test]
fn persistent_study_progress_survives_interrupted_credential_cutover() {}
"#;
        let generated = fixture(legacy, "fn check() {}", true)?;
        assert!(generated.contains("#![cfg(windows)]"));
        assert!(generated.contains("STUDY_UPGRADE_RUNTIME"));
        assert!(generated.contains("Command::new(binary)"));
        assert!(generated.contains("fs::create_dir(&path)"));
        assert!(generated.contains("fs::create_dir(&active)"));
        assert!(!generated.contains("unix::"));
        assert!(!generated.contains("set_permissions"));
        assert_eq!(
            fixture(&legacy.replace("0o600", "0o644"), "", true)
                .unwrap_err()
                .to_string()
                .split(':')
                .next(),
            Some("study fixture seam differs")
        );
        let native = fixture(
            include_str!("../../apps/study-peer/tests/credential_rotation.rs"),
            "",
            true,
        )?;
        assert!(native.contains("STUDY_UPGRADE_RUNTIME"));
        assert!(native.contains("#[cfg(unix)]"));
        Ok(())
    }
    #[test]
    fn generated_scenario_and_source_locks_detect_drift_before_execution() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "study-sources").unwrap();
        let root = temp.path();
        let scenario = root.join(FIXTURE);
        let helper = root.join("apps/study-peer/tests/credential_rotation.rs");
        fs::create_dir_all(helper.parent().unwrap()).unwrap();
        let content = include_str!("../../apps/study-peer/tests/credential_rotation.rs");
        assert!(generate(root, &scenario).is_err());
        fs::write(&helper, content).unwrap();
        assert!(generate(root, &scenario).is_err());
        fs::write(&scenario, "fn rehearsal() {}\r\n").unwrap();
        let result = generate(root, &scenario).unwrap();
        assert!(result.ends_with("fn rehearsal() {}\n"));
        assert_eq!(result.matches("Command::new(binary)").count(), 1);
        assert!(!result.contains("Command::new(BIN)"));
        fs::write(&helper, content.repeat(2)).unwrap();
        assert!(generate(root, &scenario).is_err());
        let paths = [
            "examples/support/study.rs",
            "src/crdt.rs",
            PROTOCOL_SOURCE,
            "src/crdt/multi_value_register.rs",
            "src/crdt/decisions.rs",
        ];
        for endpoint in LABELS {
            for relative in paths {
                let p = root.join(endpoint).join(relative);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(p, relative).unwrap();
            }
        }
        assert!(source_locks(root).is_ok());
        for relative in paths {
            let p = root.join("new").join(relative);
            fs::write(&p, "unreviewed").unwrap();
            assert_eq!(
                source_locks(root).is_ok(),
                relative.ends_with("/decisions.rs"),
                "{relative}"
            );
            fs::write(&p, relative).unwrap();
        }
        assert!(source_locks(root).is_ok());
        let deps = r"bin: source\src\crdt.rs source\src\crdt\multi_value_register.rs";
        assert!(verify_crdt_inputs(deps).is_ok());
        assert!(verify_crdt_inputs(&format!("{deps} source/src/crdt/decisions.rs")).is_err());
    }
}

#[cfg(all(test, unix))]
thread_local! {
    static DENY_RETIREMENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(all(test, unix))]
fn retire_runtime(runtime: &Path) -> std::io::Result<()> {
    if DENY_RETIREMENT.take() {
        assert_eq!(runtime.file_name().unwrap(), "runtime");
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "private runtime still in use",
        ));
    }
    fs::remove_dir_all(runtime)
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    fn setup_worker(root: &Path) -> Run {
        let context = crate::serialization_scale::offline_tools::setup(
            root,
            r#"
case $1 in
-V) echo cargo-fixture ;;
build)
    while test "$1" != --target-dir;do shift; done
    mkdir -p "$2/release"
    echo "$WEEKEND_DB_SOURCE_ID" >"$2/release/study-peer"
    echo 'bin: source/src/crdt.rs source/src/crdt/multi_value_register.rs' >"$2/release/study-peer.d"
    ;;
test)
    test -s "$STUDY_OLD_BINARY"
    test -s "$STUDY_NEW_BINARY"
    if test -e "$FIXTURES/drift"; then printf drift >>"$STUDY_OLD_BINARY"; fi
    test -s apps/study-peer/tests/cli_upgrade.rs
    mkdir "$STUDY_UPGRADE_EVIDENCE"
    printf '%s\n' 'PASS old-old' 'PASS reachable mixed-version ALPN' 'PASS complete causal records' > "$STUDY_UPGRADE_EVIDENCE/events.log"
    ;;
clippy) test -s apps/study-peer/tests/cli_upgrade.rs ;;
*) exit 1 ;;
esac
"#,
        );
        context
    }
    fn prepare_seed(root: &Path) {
        let seed = root.join("seed");
        for endpoint in ["old", "new"] {
            let dir = seed.join(endpoint);
            fs::create_dir_all(dir.join("apps/study-peer/tests")).unwrap();
            fs::write(dir.join("Cargo.lock"), endpoint).unwrap();
        }
        fs::write(
            seed.join("new/apps/study-peer/tests/credential_rotation.rs"),
            include_str!("../../apps/study-peer/tests/credential_rotation.rs"),
        )
        .unwrap();
        fs::write(seed.join(FIXTURE), "fn rehearsal() {}\n").unwrap();
        fs::write(
            seed.join("identities.json"),
            json!({"old":HISTORICAL,"new":CURRENT}).to_string(),
        )
        .unwrap();
    }
    #[test]
    fn runtime_retirement_failure_preserves_any_prior_worker_failure() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "study-retire").unwrap();
        let root = tmp.path();
        let context = setup_worker(root);
        prepare_seed(root);
        for drift in [false, true] {
            let work = root.join(if drift { "changed" } else { "clean" });
            if drift {
                fs::write(root.join("transcripts/drift"), "").unwrap();
            }
            DENY_RETIREMENT.set(true);
            let outcome = worker(&context, &root.join("seed"), &work);
            let expected = if drift {
                "study sources or binary changed during execution\nprivate runtime cleanup failed: private runtime still in use"
            } else {
                "private runtime still in use"
            };
            assert_eq!(
                outcome.err().map(|e| e.to_string()).as_deref(),
                Some(expected)
            );
            let receipt = delivery::read_json(&work.join("result/evidence.json")).unwrap();
            assert_eq!(receipt["verified"], false);
            assert_eq!(receipt["runtime_removed"], false);
            assert_eq!(receipt["error"], expected);
            assert!(receipt.get("artifacts").is_none());
            assert!(work.join("runtime").is_dir());
        }
    }

    #[test]
    fn worker_keeps_distinct_endpoint_receipts_and_retires_generated_inputs() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "study-mixed").unwrap();
        let root = tmp.path();
        let context = setup_worker(root);
        prepare_seed(root);
        let seed = root.join("seed");
        let work = root.join("work");
        let result = run(
            &context,
            Options {
                worker: Some(seed),
                output: work.clone(),
                new: CURRENT.to_owned(),
                docker_image: None,
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let out = work.join("result");
        let receipt = delivery::read_json(&out.join("evidence.json")).unwrap();
        assert_eq!(receipt["verified"], true);
        assert_eq!(receipt["runtime_removed"], true);
        assert!(!work.join("runtime").exists());
        assert!(
            !work
                .join("new/apps/study-peer/tests/cli_upgrade.rs")
                .exists()
        );
        assert_eq!(
            receipt["fixture_sha256"],
            sha(&out.join("generated-cli-upgrade.rs")).unwrap()
        );
        for (name, id) in [("old", HISTORICAL), ("new", CURRENT)] {
            assert_eq!(receipt["sources"][name]["revision"], id);
            assert_eq!(
                fs::read_to_string(out.join(format!("{name}-study-peer")))
                    .unwrap()
                    .trim(),
                id
            );
        }
    }
    #[test]
    fn worker_refuses_late_changes_to_the_old_endpoint() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "study-mixed").unwrap();
        let root = tmp.path();
        let context = setup_worker(root);
        prepare_seed(root);
        // Exercise both checks against the same seed, including a full
        // successful inventory before the old endpoint drifts.
        let pristine = root.join("pristine");
        let initial = worker(&context, &root.join("seed"), &pristine);
        assert!(initial.is_ok(), "{initial:?}");
        let proof = delivery::read_json(&pristine.join("result/evidence.json")).unwrap();
        assert_eq!(proof["verified"], true);
        assert_eq!(proof["runtime_removed"], true);
        // The old endpoint sorts last in the post-run inventory.
        fs::write(root.join("transcripts/drift"), "").unwrap();
        let changed = root.join("changed");
        let result = worker(&context, &root.join("seed"), &changed);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("study sources or binary changed during execution")
        );
        let evidence = delivery::read_json(&changed.join("result/evidence.json")).unwrap();
        assert_eq!(evidence["verified"], false);
        assert_eq!(evidence["runtime_removed"], true);
        assert!(!changed.join("runtime").exists());
    }
    #[test]
    fn native_upgrade_binds_the_copied_report_to_both_archives_and_detects_a_changed_binary() {
        verify_upgrade(false, false);
    }
    #[test]
    fn offline_container_rechecks_archives_after_retiring_both_resources() {
        verify_upgrade(true, false);
    }
    #[test]
    fn native_execution_error_prevents_publication_of_the_worker_copy() {
        verify_upgrade(false, true);
    }

    #[test]
    fn windows_controller_records_the_runtime_before_the_worker_publishes() {
        crate::support::windows_controller(|| verify_upgrade(false, false));
    }

    fn verify_upgrade(container: bool, change_binary: bool) {
        use crate::serialization_scale::offline_tools::script;
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "study-archives").unwrap();
        let root = tmp.path();
        let context = setup_worker(root);
        let bin = root.join("transcripts");
        // Both synthetic revisions carry the same locked protocol inputs.
        // Archive creation/extraction and lock object hashing are real.
        let seed = bin.join("seed");
        for file in [
            "Cargo.lock",
            "src/crdt.rs",
            "examples/support/study.rs",
            PROTOCOL_SOURCE,
            "src/crdt/register.rs",
        ] {
            fs::create_dir_all(seed.join(file).parent().unwrap()).unwrap();
            fs::write(seed.join(file), file).unwrap();
        }
        fs::create_dir_all(seed.join("apps/study-peer/tests")).unwrap();
        fs::write(
            seed.join("apps/study-peer/tests/credential_rotation.rs"),
            include_str!("../../apps/study-peer/tests/credential_rotation.rs"),
        )
        .unwrap();
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::write(root.join("tools").join(FIXTURE), "fn rehearsal() {}").unwrap();
        if container {
            let result = crate::serialization_scale::offline_tools::container(&context).unwrap();
            let generated = generate(&seed, &root.join("tools").join(FIXTURE)).unwrap();
            let mut report = json!({"passed":true,"verified":true,"runtime_removed":true,
                "fixture_sha256":format!("{:x}",Sha256::digest(generated.as_bytes()))});
            for (label, id) in [("old", HISTORICAL), ("new", CURRENT)] {
                let binary = result.join(format!("{label}-study-peer"));
                fs::write(&binary, id).unwrap();
                fs::write(
                    result.join(format!("{label}-study-peer.d")),
                    "binary: new/src/crdt.rs new/src/crdt/multi_value_register.rs",
                )
                .unwrap();
                fs::copy(
                    seed.join("Cargo.lock"),
                    result.join(format!("{label}-Cargo.lock")),
                )
                .unwrap();
                report["sources"][label] = json!({"files":inventory(&seed,&[]).unwrap(),
                    "revision":id,"binary_sha256":sha(&binary).unwrap(),"lock_sha256":sha(&seed.join("Cargo.lock")).unwrap()});
            }
            report["artifacts"] = json!(inventory(&result, &[]).unwrap());
            fs::write(
                result.join("evidence.json"),
                serde_json::to_vec(&report).unwrap(),
            )
            .unwrap();
        }
        script(
            &bin.join("git"),
            r#"
case "$1" in
    rev-parse)
        case "$2" in
        HEAD) /usr/bin/git rev-parse HEAD ;;
        --verify)
            case "$3" in
            --end-of-options) echo "${4%%^*}" ;;
            *:Cargo.lock) /usr/bin/git hash-object --no-filters "$FIXTURES/seed/Cargo.lock" ;;
            *) exit 2 ;;
            esac ;;
        *) exit 2 ;;
        esac ;;
    status) exit 0 ;;
    hash-object) /usr/bin/git "$@" ;;
    ls-tree) echo '100644 blob fixture Cargo.lock' ;;
    -c) test "$5" = archive;test "$7" = --output;tar -cf "$8" -C "$FIXTURES/seed" . ;;
    *) exit 2 ;;
esac
"#,
        );
        let output = root.join("proof");
        if change_binary {
            fs::write(bin.join("drift"), "").unwrap();
        }
        let result = run(
            &context,
            Options {
                output: output.clone(),
                new: CURRENT.into(),
                worker: None,
                docker_image: container.then(|| "fixture".to_owned()),
            },
        );
        if change_binary {
            assert_eq!(
                result.err().map(|err| err.to_string()).as_deref(),
                Some("study sources or binary changed during execution")
            );
            let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(proof["verified"], false);
            assert!(!output.join("work/runtime").exists());
            assert!(!output.join("result").exists());
            return;
        }
        assert_eq!(result.as_ref().err().map(|err| format!("{err:#}")), None);
        let control = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(control["verified"], true);
        if container {
            assert_eq!(control["docker"]["cleanup_verified"], true);
            crate::serialization_scale::offline_tools::assert_retired(root).unwrap();
        }
        let copy = output.join("result");
        let receipt = delivery::read_json(&copy.join("evidence.json")).unwrap();

        if win() {
            assert_eq!(receipt["offline_runtime"], "runtime");
        }
        let hash = receipt["fixture_sha256"].as_str().unwrap();
        assert_eq!(
            control["worker_sha256"],
            verify_copy(&copy, &control["sources"], hash).unwrap()
        );
        assert_eq!(control["sources"]["old"]["revision"], HISTORICAL);
        assert_eq!(control["sources"]["new"]["revision"], CURRENT);
        for label in ["old", "new"] {
            let mut stale = control["sources"].clone();
            stale[label]["revision"] = json!("unrelated");
            assert_eq!(
                verify_copy(&copy, &stale, hash)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("copied source differs from frozen seed")
            );
        }
        let changed = copy.join("new-study-peer");
        fs::write(changed, b"changed").unwrap();
        assert_eq!(
            verify_copy(&copy, &control["sources"], hash)
                .unwrap_err()
                .to_string(),
            "copied artifact inventory differs"
        );
    }
    #[test]
    fn offline_worker_selects_the_filesystem_command() {
        for linux in [true, false] {
            crate::LINUX_ARGS.set(linux);
            let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "study-command").unwrap();
            let root = tmp.path();
            let context = setup_worker(root);
            prepare_seed(root);
            let work = root.join("work");
            let result = worker(&context, &root.join("seed"), &work);
            assert!(result.is_ok(), "{result:?}");
            let proof = delivery::read_json(&work.join("result/evidence.json")).unwrap();
            crate::expect_filesystem_receipt(&proof, &dunce::canonicalize(work).unwrap());
        }
    }
}

#[cfg(all(test, unix))]
use crate::support::win;
#[cfg(all(test, unix))]
impl Campaign<'_> {
    // Record the request in the worker transcript. No native ACL call.
    fn restrict_directories(&mut self, dirs: &[(&str, &Path)]) -> Result<()> {
        let runtime = self.output.parent().unwrap().join("runtime");
        ensure!(
            dirs == [("runtime", runtime.as_path())] && runtime.is_dir(),
            "worker runtime must already exist"
        );
        ensure!(
            self.evidence["commands"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row["name"].as_str().unwrap())
                .eq(["source", "dirty"]),
            "runtime must be restricted before execution"
        );
        self.evidence["offline_runtime"] = json!(dirs[0].0);
        Ok(())
    }
}

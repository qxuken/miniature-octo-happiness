// Capture only the serialized return value in the disposable checkout.
#[cfg(all(test, unix))]
thread_local! {
    static PRINTED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}
#[cfg(all(test, unix))]
fn logged(report: &serde_json::Value) -> serde_json::Result<String> {
    let output = serde_json::to_string_pretty(report)?;
    PRINTED.set(output.clone());
    Ok(output)
}

#[cfg(all(test, unix))]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    use clap::Parser;

    #[derive(Parser)]
    struct Check {
        #[command(subcommand)]
        action: Command,
    }

    // Build a small committed tree. Planning and receipt audits must not run
    // workers, and all generated evidence stays outside the checkout.
    pub(super) fn tree(root: &Path, real_registry: bool) -> String {
        fs::create_dir(root).unwrap();
        git(root, &["init", "-q"]).unwrap();
        let registry = if real_registry {
            include_str!("../../tests/mutations.json")
        } else {
            r#"{"cases":[{"name":"r1-coordinator-test","file":"src/lib.rs"}]}"#
        };
        for (name, contents) in [
            (REGISTRY, registry),
            (LEDGER, r#"{"controls":[],"reference_files":{}}"#),
            (LOGICAL, r#"{"cases":[{"name":"windows-logical-test"}]}"#),
            ("Cargo.lock", "fixture lock"),
            ("xtask/tests/coordinator-windows-oracle.json", "{}"),
            ("xtask/src/r1_plan/qualify.rs", "policy"),
            ("xtask/src/r1_plan.rs", "selection"),
        ] {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, contents).unwrap();
        }
        git(root, &["add", "-f", "."]).unwrap();
        git(
            root,
            &[
                "-c",
                "user.email=t@localhost",
                "-c",
                "user.name=Fixture",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "plan",
            ],
        )
        .unwrap();
        git(root, &["rev-parse", "HEAD"]).unwrap().trim().to_owned()
    }

    #[test]
    fn every_selected_name_and_binding_is_validated() {
        let mut cases = Registry {
            cases: vec![json!({"name":"a"}), json!({"name":"b"})],
        };
        let mut ledger = Ledger {
            native_macos_on_diff: true,
            reference_files: BTreeMap::new(),
            controls: vec![
                json!({"name":"first","mutations":["a"]}),
                json!({"name":"second","mutations":["b"]}),
            ],
        };
        assert!(validate(&cases, &ledger).is_ok());
        ledger.controls[1]["mutations"] = json!(["other"]);
        assert_eq!(
            validate(&cases, &ledger)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("unknown or missing case binding")
        );
        cases.cases[1]["name"] = json!("bad name");
        assert_eq!(
            validate(&cases, &ledger)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("invalid case name")
        );
    }

    #[test]
    fn a_symbolic_base_cannot_substitute_for_an_immutable_revision() {
        let tmp = Scratch::new(&std::env::temp_dir(), "plan-base").unwrap();
        let root = tmp.path().join("tree");
        let revision = tree(&root, false);
        let candidate = Candidate {
            revision,
            base: Some("HEAD".into()),
        };
        let rejected = plan_for(&root, &candidate, true);
        assert_eq!(
            rejected.err().map(|e| e.to_string()).as_deref(),
            Some("expected a full lowercase commit ID")
        );
    }

    #[test]
    fn validated_local_plan_audits_without_creating_missing_attempts() {
        let tmp = Scratch::new(&std::env::temp_dir(), "worker-audit").unwrap();
        let root = tmp.path().join("tree");
        let revision = tree(&root, true);
        let candidate = || Candidate {
            revision: revision.clone(),
            base: None,
        };
        let plan = tmp.path().join("plan");
        let runs = tmp.path().join("runs");
        fs::create_dir(&runs).unwrap();
        let run = Run::new(root);
        Command::Plan {
            candidate: candidate(),
            output: plan.clone(),
        }
        .run(&run)
        .unwrap();
        let hash = digest(&fs::read(plan.join(MANIFEST)).unwrap());
        Command::VerifyPlan {
            candidate: candidate(),
            plan: plan.clone(),
            plan_sha256: hash.clone(),
        }
        .run(&run)
        .unwrap();
        let audit = || {
            Check::try_parse_from([
                "fixture",
                "audit",
                "--revision",
                &revision,
                "--plan",
                plan.to_str().unwrap(),
                "--plan-sha256",
                &hash,
                "--runs",
                runs.to_str().unwrap(),
            ])
            .unwrap()
            .action
            .run(&run)
        };
        let lock = fs::File::open(&runs).unwrap();
        lock.try_lock().unwrap();
        assert!(
            audit()
                .unwrap_err()
                .to_string()
                .contains("another qualification worker")
        );
        drop(lock);
        assert!(
            audit()
                .unwrap_err()
                .to_string()
                .contains("local R1 verification incomplete")
        );
        assert_eq!(fs::read_dir(&runs).unwrap().count(), 0);
        fs::write(plan.join("matrix.json"), "{}").unwrap();
        assert!(
            Command::VerifyPlan {
                candidate: candidate(),
                plan,
                plan_sha256: hash
            }
            .run(&run)
            .is_err()
        );
    }

    #[test]
    fn archived_schedule_indexes_missing_and_rejected_receipts_separately() {
        let tmp = Scratch::new(&std::env::temp_dir(), "bundle-audit").unwrap();
        let root = tmp.path().join("tree");
        let revision = tree(&root, false);
        let candidate = Candidate {
            revision: revision.clone(),
            base: None,
        };
        let plan = tmp.path().join("plan");
        let files = plan_for(&root, &candidate, true).unwrap();
        save(&plan, &files).unwrap();
        let sha = digest(&files[MANIFEST]);
        let input = tmp.path().join("inputs");
        let out = tmp.path().join("out");
        for dir in ["unix/mac/receipts", "coordinator", "coverage"] {
            fs::create_dir_all(input.join(dir)).unwrap();
        }
        fs::write(input.join("unix/mac/audited.json"), "{}").unwrap();
        let pins=json!({"revision":revision,"plan_sha256":sha,"receipts":{
        "mac":"m","windows_debug":"d","windows_release":"r","coverage_linux":"l","coverage_mac":"c"
    }}).to_string();
        fs::write(input.join("pins.json"), &pins).unwrap();
        let audit = Check::try_parse_from([
            "fixture",
            "verify-bundle",
            "--revision",
            &revision,
            "--plan",
            plan.to_str().unwrap(),
            "--plan-sha256",
            &sha,
            "--input",
            input.to_str().unwrap(),
            "--output",
            out.to_str().unwrap(),
            "--pins-sha256",
            &digest(pins.as_bytes()),
        ])
        .unwrap();
        let error = audit.action.run(&Run::new(root)).unwrap_err();
        assert_eq!(error.to_string(), "incomplete scheduled evidence");
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("evidence.json")).unwrap()).unwrap();
        let replay = &report["replay"];
        assert_eq!(report["passed"], false);
        assert_eq!(replay["revision"], revision);
        assert_eq!(replay["complete"], false);
        assert_eq!(replay["missing"], json!(["linux", "publication"]));
        assert_eq!(replay["rejected"]["mac"], "mac audit pin mismatch");
        for key in ["coordinator", "coverage"] {
            assert!(replay["rejected"][key].is_string());
        }
        assert_eq!(replay["mutation_jobs"], 6);
    }

    #[test]
    fn platform_receipts_reject_wrong_windows_contract_and_host_pin() {
        let tmp = Scratch::new(&std::env::temp_dir(), "audit-platforms").unwrap();
        let root = tmp.path().join("tree");
        let revision = tree(&root, false);
        let candidate = Candidate {
            revision: revision.clone(),
            base: None,
        };
        let plan = tmp.path().join("plan");
        let files = plan_for(&root, &candidate, true).unwrap();
        save(&plan, &files).unwrap();
        let sha = digest(&files[MANIFEST]);
        let input = tmp.path().join("receipts");
        fs::create_dir_all(input.join("mac/receipts")).unwrap();
        fs::write(input.join("mac/audited.json"), "{}").unwrap();
        let run = Run::new(root);
        for (command, extra, message) in [
            (
                "verify-hosts",
                vec!["--mac-sha256", "m", "--linux-sha256", "l"],
                "mac audit pin mismatch",
            ),
            (
                "verify-windows",
                vec!["--publication-sha256", "p"],
                "unreviewed publication fixture",
            ),
            (
                "verify-windows",
                vec!["--debug-sha256", "d", "--release-sha256", "r"],
                "unreviewed coordinator registry or oracle",
            ),
        ] {
            let output = tmp.path().join(format!("{command}-{}", extra.len()));
            let args = [
                "fixture",
                command,
                "--revision",
                &revision,
                "--plan",
                plan.to_str().unwrap(),
                "--plan-sha256",
                &sha,
                "--input",
                input.to_str().unwrap(),
                "--output",
                output.to_str().unwrap(),
            ];
            let action = Check::try_parse_from(args.into_iter().chain(extra))
                .unwrap()
                .action;
            assert_eq!(action.run(&run).unwrap_err().to_string(), message);
            let report: serde_json::Value =
                serde_json::from_slice(&fs::read(output.join("evidence.json")).unwrap()).unwrap();
            assert_eq!(report["passed"], false);
            assert!(report["replay"].is_null());
        }
    }

    #[test]
    fn pin_hosted_requires_a_readable_matching_download_plan_before_publication() {
        let temp = Scratch::new(&std::env::temp_dir(), "pin-hosted").unwrap();
        let root = temp.path();
        let run = Run::new(root.to_owned());
        let input = root.join("input");
        let downloads = root.join("downloads.json");
        fs::create_dir_all(input.join("job")).unwrap();
        fs::write(input.join("job/report"), b"data").unwrap();
        let invoke = |pin: String| {
            Command::PinHosted {
                downloads: downloads.clone(),
                downloads_sha256: pin,
                input: input.clone(),
            }
            .run(&run)
        };
        let plan = br#"{"jobs":{"job":{"state":"download"}}}"#;
        assert!(invoke(digest(plan)).is_err());
        fs::write(&downloads, plan).unwrap();
        assert_eq!(
            invoke("0".repeat(64))
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("download plan pin mismatch")
        );
        assert!(!input.join("pins.json").exists());
        assert!(invoke(digest(plan)).is_ok());
        let expected = digest(format!("{}  report\n", digest(b"data")).as_bytes());
        assert_eq!(
            crate::delivery::read_json(&input.join("pins.json")).ok(),
            Some(json!({"job":expected}))
        );
    }
}

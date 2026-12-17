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
        for dir in ["unix", "coordinator", "coverage"] {
            fs::create_dir_all(input.join(dir)).unwrap();
        }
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
        for key in ["coordinator", "mac", "coverage"] {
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
}

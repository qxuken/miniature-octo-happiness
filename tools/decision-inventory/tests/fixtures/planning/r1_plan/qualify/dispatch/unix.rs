#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::r1_plan::qualify::dispatch;
    use crate::{
        r1_plan::{
            git,
            qualify::{Candidate, LEDGER, LOGICAL, REGISTRY, plan_for, save},
        },
        support::Scratch,
    };

    // A real archive in a disposable repository, plus local job pages and
    // downloaded artifacts. No workers run and nothing contacts GitHub.
    #[test]
    fn pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents() {
        dispatch_fixture(false, false)
    }

    #[test]
    fn offline_collection_plan_binds_the_archive_and_rejects_incomplete_replay() {
        dispatch_fixture(true, false)
    }

    #[test]
    fn collection_rechecks_both_hosted_compilers_and_refuses_drift_in_the_last_stream() -> Result<()>
    {
        use crate::r1_plan::qualify::worker::tests_planning::{Pair, platform_pair};
        let tmp = Scratch::new(&std::env::temp_dir(), "hosted-commands")?;
        let src = tmp.path().join("source");
        let input = tmp.path().join("hosted");
        let (files, revision, pins) = platform_pair(&src, &input, Pair::Hosted)?;
        let pin_bytes = serde_json::to_vec_pretty(&pins)?;
        fs::write(input.join("pins.json"), &pin_bytes)?;
        let opts = Options {
            dispatch: dispatch::Options {
                candidate: Candidate {
                    revision,
                    base: None,
                },
                plan: PathBuf::new(),
                plan_sha256: digest(&files[MANIFEST]),
                hosted_plan: PathBuf::new(),
                jobs: PathBuf::new(),
                jobs_sha256: "a".repeat(64),
                run_id: 9,
                attempt: 1,
                retries: None,
                retries_sha256: None,
            },
            input: input.clone(),
            pins_sha256: digest(&pin_bytes),
            output: tmp.path().join("proof"),
        };
        let replay = || {
            let dispatch = Dispatch {
                files: files.clone(),
                passed: [1, 2].into_iter().collect(),
                pages: vec![json!({"jobs":[{"id":1,"run_attempt":1},{"id":2,"run_attempt":1}]})],
                jobs: BTreeMap::from([
                    ("R1 macos-latest debug shard 0".into(), 1),
                    ("R1 ubuntu-latest debug shard 0".into(), 2),
                ]),
            };
            collect(&src, &opts, dispatch, false, "synthetic", None)
        };
        let report = replay();
        assert!(report.is_ok());
        let report = report?;
        assert_eq!(report["complete"], true);
        for (id, label, host) in [
            (1, "macos-latest", "apple-darwin"),
            (2, "ubuntu-latest", "unknown-linux-gnu"),
        ] {
            let name = format!("r1-{label}-debug-0-1");
            let row = &report["verified"][&name];
            assert_eq!(row["job_id"], id);
            assert_eq!(row["files_sha256"], pins[&name]);
            assert_eq!(row["worker"]["commands"], 8);
            assert_eq!(row["worker"]["cases"], 1);
            assert!(row["worker"]["rustc"].as_str().unwrap().contains(host));
        }
        let name = "r1-ubuntu-latest-debug-0-1";
        fs::write(
            input
                .join(name)
                .join("mutations/r1-check-restore-clean.stderr.log"),
            b"changed",
        )?;
        let bad = replay()?;
        assert_eq!(bad["complete"], false);
        assert_eq!(bad["verified"].as_object().unwrap().len(), 1);
        assert_eq!(bad["rejected"][name], "artifact inventory mismatch");
        Ok(())
    }

    #[test]
    fn first_attempt_stages_two_profiles_without_retry_metadata() {
        dispatch_fixture(false, true)
    }

    fn dispatch_fixture(capture: bool, first: bool) {
        let dir = Scratch::new(&std::env::temp_dir(), "offline-dispatch").unwrap();
        let root = dir.path();
        let run = Run::new(root.to_owned());
        git(root, &["init", "-q"]).unwrap();
        for (file, text) in [
            (
                REGISTRY,
                r#"{"cases":[{"name":"r1-coordinator-one","file":"one.rs"}]}"#,
            ),
            (
                LEDGER,
                r#"{"controls":[{"name":"one","mutations":["r1-coordinator-one"]}],"reference_files":{}}"#,
            ),
            (LOGICAL, r#"{"cases":[{"name":"windows-logical-one"}]}"#),
            ("Cargo.lock", "lock"),
            ("xtask/src/r1_plan.rs", "selection"),
            ("xtask/src/r1_plan/qualify.rs", "planner"),
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        git(root, &["add", "-f", "."]).unwrap();
        git(
            root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@localhost",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "fixture",
            ],
        )
        .unwrap();
        let revision = git(root, &["rev-parse", "HEAD"]).unwrap().trim().to_owned();
        let candidate = || Candidate {
            revision: revision.clone(),
            base: None,
        };
        let files = plan_for(root, &candidate(), true).unwrap();
        let plan = root.join("plan");
        save(&plan, &files).unwrap();
        let hosted_plan = root.join("hosted");
        fs::create_dir(&hosted_plan).unwrap();
        for (file, data) in &files {
            if file != MANIFEST {
                fs::write(hosted_plan.join(file), data).unwrap();
            }
        }

        let job = |id: u64, name: &str, label: &str| {
            json!({"id":id,"workflow_name":"R1 qualification","name":name,"labels":[label],
        "run_id":9,"run_attempt":1,"head_sha":revision,"run_url":"https://api.github.com/repos/qxuken/miniature-octo-happiness/actions/runs/9",
        "status":"completed","conclusion":"success"})
        };
        let mut jobs = vec![
            job(1, "Reconcile and select R1 cases", "ubuntu-latest"),
            job(2, "Windows logical publication controls", "windows-latest"),
        ];
        for label in ["ubuntu-latest", "macos-latest", "windows-latest"] {
            for profile in ["debug", "release"] {
                jobs.push(job(
                    jobs.len() as u64 + 1,
                    &format!("R1 {label} {profile} shard 0"),
                    label,
                ));
            }
        }
        let mut retry = jobs[2].clone();
        if !first {
            jobs[2]["conclusion"] = json!("failure");
        }
        retry["id"] = json!(9);
        retry["run_attempt"] = json!(2);
        let pages = json!([{"total_count":8,"jobs":jobs}]).to_string();
        let retries = json!([[{"total_count":1,"jobs":[retry]}]]).to_string();
        fs::write(root.join("jobs.json"), &pages).unwrap();
        fs::write(root.join("retries.json"), &retries).unwrap();
        let dispatch = || dispatch::Options {
            candidate: candidate(),
            plan: plan.clone(),
            plan_sha256: digest(&files[MANIFEST]),
            hosted_plan: hosted_plan.clone(),
            jobs: root.join("jobs.json"),
            jobs_sha256: digest(pages.as_bytes()),
            run_id: 9,
            attempt: 1,
            retries: (!first).then(|| root.join("retries.json")),
            retries_sha256: (!first).then(|| digest(retries.as_bytes())),
        };
        let selected = root.join("selected");
        crate::r1_plan::run(
            &run,
            crate::r1_plan::Options {
                output: selected.clone(),
                base: None,
            },
        )
        .unwrap();
        assert_eq!(
            fs::read(selected.join("matrix.json")).unwrap(),
            files["matrix.json"]
        );
        if first {
            let checked = load(&run, &dispatch());
            assert!(checked.is_ok());
            let checked = checked.unwrap();
            assert_eq!(checked.jobs.get("R1 ubuntu-latest debug shard 0"), Some(&3));
            assert!(checked.passed.contains(&3));
            let mut report = json!({});
            dispatch().bind_retries(&mut report);
            assert_eq!(report, json!({}));

            let input = root.join("initial");
            fs::create_dir(&input).unwrap();
            let mut downloads = json!({"jobs":{}});
            for name in ["r1-ubuntu-latest-debug-0-1", "r1-ubuntu-latest-release-0-1"] {
                let path = input.join(name);
                fs::create_dir_all(path.join("mutations")).unwrap();
                fs::write(path.join("mutations/evidence.json"), name).unwrap();
                downloads["jobs"][name] = json!({"state":"download"});
            }
            let bytes = downloads.to_string();
            let pin = pin_downloads(&input, bytes.as_bytes(), &digest(bytes.as_bytes())).unwrap();
            let unix = root.join("unix-only");
            let incomplete = super::run(
                &run,
                Options {
                    dispatch: dispatch(),
                    input: input.clone(),
                    pins_sha256: pin.clone(),
                    output: unix.clone(),
                },
                false,
            );
            assert_eq!(
                incomplete.err().map(|e| e.to_string()).as_deref(),
                Some("incomplete hosted campaign")
            );
            let summary: Value =
                serde_json::from_slice(&fs::read(unix.join("evidence.json")).unwrap()).unwrap();
            let printed = &crate::r1_plan::qualify::PRINTED;
            assert_eq!(
                printed.take(),
                serde_json::to_string_pretty(&summary["replay"]).unwrap()
            );
            assert_eq!(summary["replay"]["scope"], "Hosted Unix R1 jobs only");
            assert_eq!(summary["replay"]["missing"].as_array().unwrap().len(), 2);
            assert_eq!(summary["replay"]["rejected"].as_object().unwrap().len(), 2);
            let early = super::run(
                &run,
                Options {
                    dispatch: dispatch(),
                    input: input.clone(),
                    pins_sha256: "0".repeat(64),
                    output: root.join("early"),
                },
                false,
            );
            assert_eq!(early.unwrap_err().to_string(), "hosted pins mismatch");
            assert!(printed.take().is_empty());
            let output = root.join("initial-output");
            let opts = Options {
                dispatch: dispatch(),
                input: input.clone(),
                pins_sha256: pin.clone(),
                output: output.clone(),
            };
            assert!(stage(&run, opts, false).is_ok());
            let base = output.join("unix/linux");
            assert!(!base.join("retries.json").exists());
            let staged = base.join("hosted-plan");
            for (name, data) in &files {
                let saved = fs::read(staged.join(name)).ok();
                assert_eq!(saved.as_ref(), (name != MANIFEST).then_some(data));
            }
            // A good debug worker cannot qualify the release receipt.
            let mut failed: Value = serde_json::from_str(&pages).unwrap();
            failed[0]["jobs"][3]["conclusion"] = json!("failure");
            let failure = serde_json::to_vec(&failed).unwrap();
            let mut rejected = dispatch();
            rejected.jobs = root.join("failed-release.json");
            fs::write(&rejected.jobs, &failure).unwrap();
            rejected.jobs_sha256 = digest(&failure);
            let output = root.join("rejected-output");
            let opts = Options {
                dispatch: rejected,
                input,
                pins_sha256: pin,
                output: output.clone(),
            };
            assert_eq!(
                stage(&run, opts, false)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("job did not pass: r1-ubuntu-latest-release-0-1")
            );
            assert!(!output.exists());
            return;
        }
        let checked = load(&run, &dispatch()).unwrap();
        let mut report = json!({});
        dispatch().bind_retries(&mut report);
        assert_eq!(report["retries_sha256"], digest(retries.as_bytes()));
        assert_eq!(checked.jobs["R1 ubuntu-latest debug shard 0"], 9);
        assert!(!checked.passed.contains(&3));
        let input = root.join("downloads");
        fs::create_dir(&input).unwrap();
        let mut downloads = json!({"jobs":{}});
        for name in [
            "r1-ubuntu-latest-debug-0-2",
            "r1-macos-latest-release-0-1",
            "r1-windows-latest-debug-0-1",
            "r1-windows-logical-publication-1",
        ] {
            let path = input.join(name);
            fs::create_dir_all(path.join("mutations")).unwrap();
            fs::write(path.join("mutations/evidence.json"), name).unwrap();
            fs::write(path.join("evidence.json"), "publication").unwrap();
            downloads["jobs"][name] = json!({"state":"download"});
        }
        let bytes = downloads.to_string();
        let pin = pin_downloads(&input, bytes.as_bytes(), &digest(bytes.as_bytes())).unwrap();
        let options = |name: &str| Options {
            dispatch: dispatch(),
            input: input.clone(),
            pins_sha256: pin.clone(),
            output: root.join(name),
        };

        if capture {
            use clap::Parser;
            #[derive(Parser)]
            struct Request {
                #[command(flatten)]
                options: dispatch::capture::Options,
            }
            let artifacts = root.join("artifacts.json");
            let payload=json!([{"name":"r1-ubuntu-latest-debug-0-2","id":8,"workflow_run":{"id":9,"head_sha":revision},
                "expired":false,"digest":format!("sha256:{}", "d".repeat(64)),"size_in_bytes":100}]).to_string();
            fs::write(&artifacts, &payload).unwrap();
            let capture_options = || {
                let d = dispatch();
                Request::try_parse_from([
                    "fixture",
                    "--revision",
                    &revision,
                    "--plan",
                    plan.to_str().unwrap(),
                    "--plan-sha256",
                    &d.plan_sha256,
                    "--hosted-plan",
                    hosted_plan.to_str().unwrap(),
                    "--jobs",
                    d.jobs.to_str().unwrap(),
                    "--jobs-sha256",
                    &d.jobs_sha256,
                    "--run-id",
                    "9",
                    "--attempt",
                    "1",
                    "--retries",
                    d.retries.as_ref().unwrap().to_str().unwrap(),
                    "--retries-sha256",
                    d.retries_sha256.as_ref().unwrap(),
                    "--artifacts",
                    artifacts.to_str().unwrap(),
                    "--artifacts-sha256",
                    &digest(payload.as_bytes()),
                ])
                .unwrap()
                .options
            };
            dispatch::run(&run, dispatch()).unwrap();
            for (windows, scope) in [
                (true, "Hosted R1 artifact collection only"),
                (false, "Hosted Unix artifact collection only"),
            ] {
                let report = &crate::r1_plan::qualify::PRINTED;
                report.take();
                assert!(dispatch::capture::run(&run, capture_options(), windows).is_ok());
                let recorded: Value = serde_json::from_str(&report.take()).unwrap();
                assert_eq!(recorded["scope"], scope);
                assert_eq!(recorded["retries_sha256"], digest(retries.as_bytes()));
            }
            fs::write(&artifacts, "[]").unwrap();
            assert_eq!(
                dispatch::capture::run(&run, capture_options(), true)
                    .unwrap_err()
                    .to_string(),
                "artifacts pin mismatch"
            );
            assert_eq!(
                super::run(&run, options("replay"), true)
                    .unwrap_err()
                    .to_string(),
                "incomplete hosted campaign"
            );
            let summary: Value =
                serde_json::from_slice(&fs::read(root.join("replay/evidence.json")).unwrap())
                    .unwrap();
            assert_eq!(summary["passed"], false);
            assert_eq!(summary["replay"]["scope"], "Hosted R1 jobs only");
            assert_eq!(summary["replay"]["missing"].as_array().unwrap().len(), 3);
            assert_eq!(summary["replay"]["rejected"].as_object().unwrap().len(), 4);
            return;
        }
        let archived = root.join("archived");
        fs::create_dir_all(archived.join("xtask/tests")).unwrap();
        fs::copy(root.join(REGISTRY), archived.join(REGISTRY)).unwrap();
        let report = collect(
            &archived,
            &options("collect"),
            checked,
            true,
            "offline fixture",
            None,
        )
        .unwrap();
        assert_eq!(report["complete"], false);
        assert_eq!(report["missing"].as_array().unwrap().len(), 3);
        assert_eq!(report["rejected"].as_object().unwrap().len(), 4);
        assert!(stage(&run, options("bundle"), true).is_ok());
        let bundle = root.join("bundle");
        assert_eq!(
            fs::read_to_string(bundle.join("unix/linux/retries.json"))
                .ok()
                .as_deref(),
            Some(retries.as_str())
        );
        assert_eq!(
            fs::read_to_string(bundle.join("unix/mac/retries.json"))
                .ok()
                .as_deref(),
            Some(retries.as_str())
        );
        let manifest: Value =
            serde_json::from_slice(&fs::read(bundle.join("pins.json")).unwrap()).unwrap();
        assert_eq!(manifest["revision"], revision);
        let receipts = &manifest["receipts"];
        assert_eq!(receipts.as_object().unwrap().len(), 4);
        assert_eq!(receipts["publication"], digest(b"publication"));
        assert_eq!(
            receipts["windows_debug"],
            digest(b"r1-windows-latest-debug-0-1")
        );
        for key in ["linux", "mac"] {
            let base = bundle.join("unix").join(key);
            let descriptor = fs::read(base.join("hosted.json")).unwrap();
            assert_eq!(receipts[format!("hosted_{key}")], digest(&descriptor));

            let label = if key == "mac" {
                "macos-latest"
            } else {
                "ubuntu-latest"
            };
            let replay = super::bundle(
                &run,
                &archived,
                &revision,
                &files,
                label,
                &base,
                &digest(&descriptor),
            );
            assert!(
                matches!(&replay, Ok(row) if row["complete"] == false),
                "{replay:?}"
            );
            let replay = replay.unwrap();
            assert_eq!(replay["missing"].as_array().unwrap().len(), 1);
            assert_eq!(replay["rejected"].as_object().unwrap().len(), 1);
            assert!(
                super::bundle(&run, &archived, &revision, &files, label, &base, "bad-pin").is_err()
            );
            let actual: Value = serde_json::from_slice(&descriptor).unwrap();

            assert_eq!(
                actual["pins_sha256"],
                digest(&fs::read(base.join("receipts/pins.json")).unwrap())
            );
            assert_eq!(
                fs::read_to_string(base.join("retries.json")).unwrap(),
                retries
            );
        }
        assert!(stage(&run, options("bundle"), false).is_err());
        // Exercise the empty parent only after staging the pinned successful
        // bundle. The existing directory cannot be reserved a second time.
        let mut current = options("unused");
        current.output = PathBuf::from(".");
        assert!(stage(&run, current, false).is_err_and(|e| {
            e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::AlreadyExists)
        }));
        fs::write(
            input.join("r1-windows-latest-debug-0-1/mutations/evidence.json"),
            "changed",
        )
        .unwrap();
        assert!(stage(&run, options("corrupt"), false).is_err());
        assert!(!root.join("corrupt/pins.json").exists());
        fs::write(root.join("retries.json"), "[]").unwrap();
        assert!(load(&run, &dispatch()).is_err());
    }

    #[test]
    fn archived_windows_profiles_replay_against_the_same_plan_and_download_pins() -> Result<()> {
        use crate::mutations::windows_receipt::tests_artifacts::{
            windows_archives, windows_sources,
        };
        use crate::r1_plan::qualify::{self, Command};
        use clap::Parser;
        #[derive(Parser)]
        struct Cli {
            #[command(subcommand)]
            command: Command,
        }
        let tmp = Scratch::new(&std::env::temp_dir(), "windows-downloads")?;
        let root = tmp.path().join("tree");
        qualify::tests_planning::tree(&root, false);
        windows_sources(&root)?;
        git(&root, &["add", "-f", "."])?;
        git(
            &root,
            &[
                "-c",
                "user.email=t@localhost",
                "-c",
                "user.name=Fixture",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "synthetic Windows inputs",
            ],
        )?;
        let revision = git(&root, &["rev-parse", "HEAD"])?.trim().to_owned();
        let tree = git(&root, &["rev-parse", "HEAD^{tree}"])?;
        let candidate = Candidate {
            revision: revision.clone(),
            base: None,
        };
        let files = plan_for(&root, &candidate, true)?;
        let plan = tmp.path().join("plan");
        save(&plan, &files)?;
        let plan_pin = digest(&files[MANIFEST]);
        let driver = Run::new(root);
        let mut campaign =
            Campaign::detached(&driver, &tmp.path().join("snapshot"), "synthetic archives")?;
        let src = extract(&mut campaign, &candidate)?;
        let root = tmp.path().join("downloads");
        let [debug, release, publication] =
            windows_archives(&src, &root, [&revision, tree.trim()])?;
        for (kind, cli_pins) in [
            (
                "coordinator",
                vec!["--debug-sha256", &debug, "--release-sha256", &release],
            ),
            ("publication", vec!["--publication-sha256", &publication]),
        ] {
            let out = tmp.path().join(kind);
            let input = root.join(kind);
            let args = [
                "fixture",
                "verify-windows",
                "--revision",
                &revision,
                "--plan",
                plan.to_str().unwrap(),
                "--plan-sha256",
                &plan_pin,
                "--input",
                input.to_str().unwrap(),
                "--output",
                out.to_str().unwrap(),
            ];
            let command = Cli::try_parse_from(args.into_iter().chain(cli_pins))?.command;
            let result = command.run(&driver);
            assert_eq!(result.err().map(|e| format!("{e:#}")), None);
            let report = delivery::read_json(&out.join("evidence.json"))?;
            assert_eq!(report["passed"], true);
            let replay = &report["replay"];
            assert_eq!(replay["revision"], revision);
            assert_eq!(replay["plan_sha256"], plan_pin);
            assert_eq!(replay["reconstructed_plan"], false);
            if kind == "publication" {
                assert_eq!(
                    replay["windows_publication"]["evidence_sha256"],
                    publication
                );
                assert_eq!(
                    replay["windows_publication"]["profiles"],
                    json!(["debug", "release"])
                );
                assert!(replay.get("windows_coordinator").is_none());
            } else {
                assert_eq!(
                    replay["windows_coordinator"]["debug"]["evidence_sha256"],
                    debug
                );
                assert_eq!(
                    replay["windows_coordinator"]["release"]["evidence_sha256"],
                    release
                );
                assert!(replay.get("windows_publication").is_none());
            }
        }

        // Collect these same files as hosted downloads without Unix receipts.
        // A successful Windows replay cannot complete the entire plan.
        let input = tmp.path().join("hosted");
        fs::create_dir(&input)?;
        let mut pins = BTreeMap::new();
        let artifacts = [
            ("coordinator/debug", "r1-windows-latest-debug-0-1", debug),
            (
                "coordinator/release",
                "r1-windows-latest-release-0-1",
                release,
            ),
            (
                "publication",
                "r1-windows-logical-publication-1",
                publication,
            ),
        ];
        for (dir, name, _) in &artifacts {
            let path = input.join(name);
            fs::rename(root.join(dir), &path)?;
            let lines = qualification_inventory(&path, &[])?
                .into_iter()
                .map(|(file, hash)| format!("{hash}  {file}\n"))
                .collect::<String>();
            pins.insert(*name, digest(lines.as_bytes()));
        }
        let bytes = serde_json::to_vec(&pins)?;
        fs::write(input.join("pins.json"), &bytes)?;
        let opts = Options {
            dispatch: dispatch::Options {
                candidate,
                plan,
                plan_sha256: plan_pin,
                hosted_plan: PathBuf::new(),
                jobs: PathBuf::new(),
                jobs_sha256: "a".repeat(64),
                run_id: 9,
                attempt: 1,
                retries: None,
                retries_sha256: None,
            },
            input,
            pins_sha256: digest(&bytes),
            output: tmp.path().join("hosted-proof"),
        };
        let mut jobs = BTreeMap::from([("Windows logical publication controls".to_owned(), 7)]);
        for (i, host) in ["macos-latest", "ubuntu-latest", "windows-latest"]
            .into_iter()
            .enumerate()
        {
            for (j, profile) in ["debug", "release"].into_iter().enumerate() {
                jobs.insert(
                    format!("R1 {host} {profile} shard 0"),
                    (i * 2 + j + 1) as u64,
                );
            }
        }
        let rows: Vec<_> = (1..=7).map(|id| json!({"id":id,"run_attempt":1})).collect();
        let dispatch = Dispatch {
            files,
            jobs,
            passed: (1..=7).collect(),
            pages: vec![json!({"jobs":rows})],
        };
        let result = collect(&src, &opts, dispatch, true, "synthetic", None)?;
        assert_eq!(result["complete"], false);
        assert_eq!(result["rejected"], json!({}));
        assert_eq!(result["missing"].as_array().unwrap().len(), 4);
        assert_eq!(result["verified"].as_object().unwrap().len(), 3);
        for (_, name, pin) in artifacts {
            let row = &result["verified"][name];
            assert_eq!(row["files_sha256"], pins[name]);
            assert_eq!(row["worker"]["evidence_sha256"], pin);
            assert_eq!(row["worker"]["commands"], 17);
        }
        Ok(())
    }
}

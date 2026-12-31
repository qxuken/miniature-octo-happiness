#[cfg(test)]
pub(super) mod tests_planning {
    use super::super::MANIFEST;
    use super::*;
    use crate::{assurance, support::Scratch};

    const COMPILER: &str =
        "rustc 1.100.0 (fixture)\nhost: aarch64-unknown-linux-gnu\nrelease: 1.100.0";
    const LIST: &str = "r1-check\n";
    const JOB: &str = "ubuntu-latest-0-debug";

    // Independent wire fixture. No command from this list is executed.
    fn emit(dir: &Path, mut evidence: Value, mut case: Value, hosted: bool) {
        let root = "/project";
        let copy = if hosted {
            "/project/target/r1/mutations/source"
        } else {
            "/local/worker/source"
        };
        let mut test = json!([
            "cargo",
            "+1.100.0",
            "test",
            "--offline",
            "--locked",
            "-p",
            "weekend-db",
            "--all-features",
            "--lib",
            "verify",
            "--",
            "--exact"
        ]);
        if evidence["profile"] == "release" {
            test.as_array_mut().unwrap().insert(10, json!("--release"));
        } else {
            evidence["profile"] = json!("debug");
        }
        let clean = json!([
            "cargo",
            "+1.100.0",
            "clean",
            "--offline",
            "--locked",
            "-p",
            "weekend-db"
        ]);
        let mut commands = vec![];
        let mut write = |name: &str, argv: Value, stdout: &str, mutant: bool| {
            let status = if mutant { 101 } else { 0 };
            let report = json!({"pid":7,"returncode":status,"elapsed_seconds":1.0,
             "failure":if mutant{Some("child exit Some(101)")}else{None},"cleanup_failure":null,
             "timed_out":false,"cancelled":false,"stdout_bytes":stdout.len(),"stderr_bytes":0,
             "rss_samples_kib":[],"cleanup_verified":true,"owned_descendants":[]});
            let mut row = json!({"name":name,"passed":true,"exit_code":status,"argv":argv,"supervision":report,
              "cwd":if commands.len()<4{root}else{copy},"stdout":format!("{name}.stdout.log"),"stderr":format!("{name}.stderr.log")});
            if mutant {
                row["expected_assertion"] = json!("test verify ... FAILED");
                row["expected_assertion_stream"] = json!("stdout");
                row["expected_exit"] = json!(101);
            }
            fs::write(dir.join(format!("{name}.stdout.log")), stdout).unwrap();
            fs::write(dir.join(format!("{name}.stderr.log")), "").unwrap();
            fs::write(dir.join(format!("{name}.process.json")), report.to_string()).unwrap();
            commands.push(row);
        };
        write(
            "source",
            json!(["git", "rev-parse", "HEAD"]),
            evidence["source"].as_str().unwrap(),
            false,
        );
        write("dirty", json!(["git", "status", "--porcelain"]), "", false);
        write(
            "rustc-version",
            json!(["rustc", "+1.100.0", "-vV"]),
            evidence["rustc"].as_str().unwrap(),
            false,
        );
        write(
            "git-source",
            json!([
                "git",
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z"
            ]),
            &evidence["copied_source_sha256"]
                .as_object()
                .unwrap()
                .keys()
                .map(|name| format!("{name}\0"))
                .collect::<String>(),
            false,
        );
        write(
            "r1-check-baseline",
            test.clone(),
            "running 1 test\ntest verify ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n",
            false,
        );
        write("r1-check-clean", clean.clone(), "", false);
        write(
            "r1-check",
            test.clone(),
            "running 1 test\ntest verify ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n",
            true,
        );
        write("r1-check-restore-clean", clean, "", false);
        case["command"] = test;
        case["caught"] = json!(true);
        evidence["commands"] = json!(commands);
        evidence["results"] = json!([case]);
        evidence["passed"] = json!(true);
        evidence["dirty"] = json!(false);
        evidence["cancelled"] = json!(false);
        evidence["git_identity_available"] = json!(true);
        let os = if evidence["rustc"].as_str().unwrap().contains("apple-darwin") {
            "macos"
        } else {
            "linux"
        };
        evidence["selection"] = json!({"host_os":os,"prefixes":[],"shard_index":0,"shard_count":1,
            "matching_cases":["r1-check"],"selected_cases":["r1-check"]});
        fs::write(dir.join("evidence.json"), evidence.to_string()).unwrap();
    }

    #[derive(Clone, Copy, PartialEq)]
    pub(in crate::r1_plan::qualify) enum Pair {
        Hosted,
        Local,
        Archived,
        Diff,
    }

    // Shared input for both archive and hosted replay. Only local runs
    // have an attempt seal. The hosted collection has its own inventory pins.
    pub(in crate::r1_plan::qualify) fn platform_pair(
        src: &Path,
        input: &Path,
        mode: Pair,
    ) -> Result<(Files, String, BTreeMap<String, String>)> {
        use crate::r1_plan::git;
        let archived = matches!(mode, Pair::Archived | Pair::Diff);
        let original = archived.then(|| super::super::tests_planning::tree(src, false));
        if mode == Pair::Diff {
            // A shared planner change schedules both Unix hosts without
            // requiring Windows publication or the full coverage campaign.
            fs::write(src.join("xtask/src/r1_plan.rs"), "changed selection")?;
        }
        let hosted = mode == Pair::Hosted;
        let case = json!({"name":"r1-check","file":"src/lib.rs","old":"true","new":"false",
            "test":"verify","exact_test":"verify","target":"--lib","occurrence":1,
            "matches":null,"package":"weekend-db","manifest":null});
        let registry =
            json!({"source_commit":"b".repeat(40),"source_sha256":"c".repeat(64),"cases":[case]})
                .to_string();
        fs::create_dir_all(src.join("xtask/tests"))?;
        fs::write(src.join("xtask/tests/mutations.json"), &registry)?;
        let revision = if hosted {
            "d".repeat(40)
        } else {
            git(src, &["init", "-q"])?;
            git(src, &["add", "-f", "."])?;
            git(
                src,
                &[
                    "-c",
                    "user.email=t@localhost",
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "commit.gpgSign=false",
                    "commit",
                    "-qm",
                    "receipt input",
                ],
            )?;
            git(src, &["rev-parse", "HEAD"])?.trim().to_owned()
        };
        let manifest = json!({"r1":{"registry_sha256":digest(registry.as_bytes()),"windows_publication":{"required":true}},"coverage":{"required":false}});
        let mut files = if archived {
            super::super::plan_for(
                src,
                &Candidate {
                    revision: revision.clone(),
                    base: original.filter(|_| mode == Pair::Diff),
                },
                true,
            )?
        } else {
            Files::from([(MANIFEST.to_owned(), manifest.to_string().into_bytes())])
        };
        let plan = digest(&files[MANIFEST]);
        let mut matrix = vec![];
        let mut pins = BTreeMap::new();
        for (name, os, label) in [
            ("mac", "macos", "macos-latest"),
            ("linux", "linux", "ubuntu-latest"),
        ] {
            let compiler = if name == "mac" {
                COMPILER.replace("unknown-linux-gnu", "apple-darwin")
            } else {
                COMPILER.to_owned()
            };
            let identity = json!({"source":revision,"copied_source_sha256":qualification_inventory(src,&[".git"])? ,
                "source_hashes":assurance::snapshot(src)?,"rustc":compiler,"runner_sha256":digest(name.as_bytes())});
            let list = format!("{label}-0.txt");
            if !archived {
                files.insert(list.clone(), LIST.as_bytes().to_vec());
            }
            matrix.push(json!({"os":label,"profile":"debug","shard":0,"list":list}));
            if hosted {
                let artifact = format!("r1-{label}-debug-0-1");
                let parent = input.join(&artifact);
                let worker = parent.join("mutations");
                fs::create_dir_all(&worker)?;
                fs::write(parent.join("selected.txt"), LIST)?;
                emit(&worker, identity, case.clone(), true);
                let hashes = qualification_inventory(&parent, &[])?;
                let lines = hashes
                    .iter()
                    .map(|(file, hash)| format!("{hash}  {file}\n"))
                    .collect::<String>();
                pins.insert(artifact, digest(lines.as_bytes()));
            } else {
                let host = input.join(name);
                fs::create_dir_all(&host)?;
                fs::write(input.join(format!("{name}-runner")), name)?;
                let local = receipt::Replay {
                    source: identity.clone(),
                    host: os,
                    registry: &registry,
                    hosted: false,
                };
                let mut verified = BTreeMap::new();
                let profiles = if archived {
                    &["debug", "release"][..]
                } else {
                    &["debug"][..]
                };
                for &profile in profiles {
                    let name_job = format!("{label}-0-{profile}");
                    let dir = host.join("receipts").join(&name_job).join("1");
                    let worker = dir.join("worker");
                    fs::create_dir_all(&worker)?;
                    let key = json!({"job":name_job,"plan_sha256":plan,"number":1,"device":input.metadata()?.dev(),"case_sha256":digest(LIST.as_bytes())});
                    fs::write(
                        dir.join("attempt.json"),
                        json!({"identity":key}).to_string(),
                    )?;
                    fs::write(dir.join("cases.txt"), LIST)?;
                    let mut record = identity.clone();
                    record["profile"] = json!(profile);
                    emit(&worker, record, case.clone(), false);
                    let job = Job {
                        name: name_job.clone(),
                        list: LIST,
                        release: profile == "release",
                    };
                    let bytes = seal(&dir, &key, &job, &local)?;
                    fs::write(dir.join("complete.json"), &bytes)?;
                    verified.insert(name_job, json!({"attempt":1,"sha256":digest(&bytes)}));
                }
                let report = json!({"scope":"selected local R1 jobs only","host":label,"revision":revision,"planned":verified.len(),
                    "job_filter":null,"complete":true,"plan_sha256":plan,"rejected":{},"verified":verified});
                let audited = format!("{report:#}\n");
                fs::write(host.join("audited.json"), &audited)?;
                pins.insert(name.to_owned(), digest(audited.as_bytes()));
            }
        }
        matrix.push(json!({"os":"windows-latest","profile":"release","shard":1}));
        if !archived {
            files.insert(
                "matrix.json".into(),
                json!({"include":matrix}).to_string().into_bytes(),
            );
        }
        Ok((files, revision, pins))
    }

    #[test]
    fn execution_stops_at_the_first_invalid_store_while_audit_checks_every_store() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "worker-unavailable")?;
        let root = tmp.path().join("repo");
        let revision = super::super::tests_planning::tree(&root, true);
        let plan = tmp.path().join("plan");
        let runs = tmp.path().join("runs");
        let candidate = || Candidate {
            revision: revision.clone(),
            base: None,
        };
        let files = schedule(&root, &candidate())?;
        super::super::save(&plan, &files)?;
        let os = if cfg!(target_os = "macos") {
            "macos-latest"
        } else {
            "ubuntu-latest"
        };
        let selected = jobs(&files, os, None)?;
        assert!(selected.len() > 1);
        fs::create_dir(&runs)?;
        // Every selected path is a regular file, so a worker cannot start.
        for job in &selected {
            fs::write(runs.join(&job.name), b"occupied")?;
        }
        let run = Run::new(root);
        for audit in [false, true] {
            super::super::PRINTED.take();
            let options = Options {
                candidate: candidate(),
                plan: plan.clone(),
                plan_sha256: digest(&files[MANIFEST]),
                runs: runs.clone(),
                job: None,
            };
            let result = dispatch(&run, options, true, None, audit);
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some("local R1 verification incomplete")
            );
            let report: Value = serde_json::from_str(&super::super::PRINTED.take())?;
            assert_eq!(report["complete"], false);
            assert_eq!(report["planned"], selected.len());
            let rejected = report["rejected"].as_object().unwrap();
            assert_eq!(rejected.len(), if audit { selected.len() } else { 1 });
            assert_eq!(rejected[&selected[0].name], "invalid job directory");
            assert!(report["verified"].as_object().unwrap().is_empty());
        }
        for job in selected {
            assert_eq!(fs::read(runs.join(job.name))?, b"occupied");
        }
        Ok(())
    }

    #[test]
    fn new_dispatch_owns_its_attempt_directory_before_admitting_any_worker() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "dispatch-admission")?;
        let root = tmp.path().join("tree");
        let revision = super::super::tests_planning::tree(&root, true);
        let plan = tmp.path().join("plan");
        let candidate = || Candidate {
            revision: revision.clone(),
            base: None,
        };
        let files = schedule(&root, &candidate())?;
        super::super::save(&plan, &files)?;
        let runs = tmp.path().join("runs");
        // A changed checkout rejects before any worker can start.
        fs::write(root.join("xtask/tests/mutations.json"), r#"{"cases":[]}"#)?;
        let run = Run::new(root);
        let start = || {
            execute(
                &run,
                Execute {
                    options: Options {
                        candidate: candidate(),
                        plan: plan.clone(),
                        plan_sha256: digest(&files[MANIFEST]),
                        runs: runs.clone(),
                        job: None,
                    },
                    resume: false,
                    retry_reason: None,
                },
            )
        };
        assert_eq!(
            start().err().map(|e| e.to_string()).as_deref(),
            Some("run from a clean checkout of the planned commit")
        );
        assert_eq!(fs::read_dir(&runs)?.count(), 0);
        fs::write(runs.join("existing"), "reserved")?;
        assert!(start().is_err_and(|e| {
            e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::AlreadyExists)
        }));
        assert_eq!(fs::read_to_string(runs.join("existing"))?, "reserved");
        Ok(())
    }

    #[test]
    fn attempts_require_every_ordinal_even_when_directory_count_matches() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "ordinal")?;
        let dir = temp.path();
        for name in ["1", "2", "3"] {
            fs::create_dir(dir.join(name))?;
        }
        assert_eq!(attempts(dir).ok(), Some(3));
        fs::rename(dir.join("2"), dir.join("4"))?;
        assert!(attempts(dir).is_err());
        Ok(())
    }

    #[test]
    fn worker_receipt_rechecks_repeated_commands_and_manifests() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "grouped-receipts")?;
        let dir = temp.path();
        let one = json!({"name":"r1-check","file":"src/lib.rs","old":"true","new":"false",
          "test":"verify","exact_test":"verify","target":"--lib","occurrence":1,
          "matches":null,"package":"weekend-db","manifest":null});
        let mut two = one.clone();
        two["name"] = json!("r1-tools");
        two["package"] = json!("weekend-decision-inventory");
        two["manifest"] = json!("tools/decision-inventory/Cargo.toml");
        let mut three = one.clone();
        three["name"] = json!("r1-reuse");
        three["occurrence"] = json!(2);
        let revision = "d".repeat(40);
        let registry=json!({"source_commit":revision,"source_sha256":"a".repeat(64),"cases":[one,two,three]}).to_string();
        let identity = json!({"source":revision,"copied_source_sha256":{"xtask/tests/mutations.json":digest(registry.as_bytes())},
            "rustc":COMPILER,"runner_sha256":"d".repeat(64)});
        let list = "r1-check\nr1-tools\nr1-reuse\n";
        let input = receipt::Replay {
            source: identity.clone(),
            host: "linux",
            registry: &registry,
            hosted: false,
        };
        emit(dir, identity, one, false);
        let file = dir.join("evidence.json");
        let initial: Value = serde_json::from_slice(&fs::read(&file)?)?;
        let mut proof = initial.clone();
        let names: Vec<_> = list.lines().collect();
        proof["selection"]["matching_cases"] = json!(names);
        proof["selection"]["selected_cases"] = json!(names);
        let mut commands = initial["commands"].as_array().unwrap().clone();
        // The first and last cases share one baseline. The middle
        // command comes from a separate manifest with its own clean step.
        for (name, mut case, own_manifest) in [("r1-tools", two, true), ("r1-reuse", three, false)]
        {
            for i in if own_manifest { 4..8 } else { 5..8 } {
                let mut row = initial["commands"][i].clone();
                let old = row["name"].as_str().unwrap();
                let new = old.replacen("r1-check", name, 1);
                for suffix in ["stdout.log", "stderr.log", "process.json"] {
                    fs::copy(
                        dir.join(format!("{old}.{suffix}")),
                        dir.join(format!("{new}.{suffix}")),
                    )?;
                }
                row["name"] = json!(new);
                row["stdout"] = json!(format!("{new}.stdout.log"));
                row["stderr"] = json!(format!("{new}.stderr.log"));
                if own_manifest {
                    let argv = row["argv"].as_array_mut().unwrap();
                    argv[6] = case["package"].clone();
                    let at = if i == 4 || i == 6 { 10 } else { 7 };
                    argv.splice(at..at, [json!("--manifest-path"), case["manifest"].clone()]);
                }
                if i == 6 {
                    case["command"] = row["argv"].clone();
                }
                if i == 4 {
                    commands.insert(5, row);
                } else {
                    commands.push(row);
                }
            }
            case["caught"] = json!(true);
            proof["results"].as_array_mut().unwrap().push(case);
        }
        proof["commands"] = json!(commands);
        let replay = |doc: &Value| {
            fs::write(&file, doc.to_string()).unwrap();
            receipt::replay(dir, &input, list, false)
        };
        let valid = replay(&proof);
        assert!(valid.is_ok(), "{valid:?}");
        for (key, value, reason) in [
            (
                "/runner_sha256",
                json!("other"),
                "worker identity changed at runner_sha256",
            ),
            ("/commands/1/argv/1", json!("other"), "stage mismatch dirty"),
            (
                "/commands/5/argv/11",
                json!("other"),
                "stage mismatch r1-tools-baseline",
            ),
            (
                "/results/1/caught",
                json!(false),
                "case result mismatch r1-tools",
            ),
            (
                "/commands/9/argv/8",
                json!("other"),
                "stage mismatch r1-tools-clean",
            ),
        ] {
            let mut invalid = proof.clone();
            *invalid.pointer_mut(key).unwrap() = value;
            assert_eq!(
                replay(&invalid).err().map(|e| e.to_string()).as_deref(),
                Some(reason)
            );
        }
        Ok(())
    }

    #[test]
    fn multi_job_audit_replays_the_second_worker_and_its_device() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "multi-worker")?;
        let input = tmp.path();
        let src = input.join("src");
        fs::create_dir_all(src.join("xtask/tests"))?;
        let case = json!({"name":"r1-check","file":"src/lib.rs","old":"true","new":"false",
          "test":"verify","exact_test":"verify","target":"--lib","occurrence":1,
          "matches":null,"package":"weekend-db","manifest":null});
        let revision = "a".repeat(40);
        let registry =
            json!({"source_commit":revision,"source_sha256":"b".repeat(64),"cases":[case]})
                .to_string();
        fs::write(src.join("xtask/tests/mutations.json"), &registry)?;
        fs::write(input.join("linux-runner"), "fixture runner")?;
        let identity = json!({"source":revision,"copied_source_sha256":{"xtask/tests/mutations.json":digest(registry.as_bytes())},
            "source_hashes":assurance::snapshot(&src)?,"rustc":COMPILER,"runner_sha256":digest(b"fixture runner")});
        let mut files = Files::from([(
            MANIFEST.to_owned(),
            json!({"r1":{"registry_sha256":digest(registry.as_bytes())}})
                .to_string()
                .into_bytes(),
        )]);
        let plan = digest(&files[MANIFEST]);
        let local = receipt::Replay {
            source: identity.clone(),
            host: "linux",
            registry: &registry,
            hosted: false,
        };
        let mut matrix = vec![];
        let mut verified = json!({});
        for n in 0..2 {
            let list = format!("ubuntu-latest-{n}.txt");
            let name = format!("ubuntu-latest-{n}-debug");
            matrix.push(json!({"os":"ubuntu-latest","profile":"debug","list":list}));
            files.insert(list, LIST.as_bytes().to_vec());
            let dir = input.join("linux/receipts").join(&name).join("1");
            let worker = dir.join("worker");
            fs::create_dir_all(&worker)?;
            let key = json!({"job":name,"plan_sha256":plan,"number":1,"device":input.metadata()?.dev(),"case_sha256":digest(LIST.as_bytes())});
            fs::write(
                dir.join("attempt.json"),
                json!({"identity":key}).to_string(),
            )?;
            fs::write(dir.join("cases.txt"), LIST)?;
            emit(&worker, identity.clone(), case.clone(), false);
            let job = Job {
                name: name.clone(),
                list: LIST,
                release: false,
            };
            let saved = seal(&dir, &key, &job, &local)?;
            fs::write(dir.join("complete.json"), &saved)?;
            verified[&name] = json!({"attempt":1,"sha256":digest(&saved)});
        }
        files.insert(
            "matrix.json".to_owned(),
            json!({"include":matrix}).to_string().into_bytes(),
        );
        let report = json!({"scope":"selected local R1 jobs only","host":"ubuntu-latest","revision":revision,"planned":2,
            "job_filter":null,"complete":true,"plan_sha256":plan,"rejected":{},"verified":verified});
        let audited = format!("{report:#}\n");
        fs::write(input.join("linux/audited.json"), &audited)?;
        let set = hosts::ReplaySet::new(&src, input, &revision, &plan, &files)?;
        let audit = || {
            set.host(
                "linux",
                "linux",
                "ubuntu-latest",
                &digest(audited.as_bytes()),
            )
        };
        assert_eq!(audit().ok().map(|v| v["verified"].clone()), Some(verified));
        let file = input.join("linux/receipts/ubuntu-latest-1-debug/1/attempt.json");
        let mut row: Value = serde_json::from_slice(&fs::read(&file)?)?;
        row["identity"]["device"] = json!(input.metadata()?.dev() ^ 1);
        fs::write(file, row.to_string())?;
        assert_eq!(
            audit().err().map(|e| e.to_string()).as_deref(),
            Some("worker device changed")
        );
        Ok(())
    }
    #[test]
    fn local_seal_and_hosted_worker_replay_detect_drift_independently() {
        let tmp = Scratch::new(&std::env::temp_dir(), "offline-receipts").unwrap();
        let input = tmp.path();
        let src = input.join("src");
        let attempt = input.join("linux/receipts").join(JOB).join("1");
        let worker = attempt.join("worker");
        fs::create_dir_all(&worker).unwrap();
        fs::create_dir_all(src.join("xtask/tests")).unwrap();
        let case = json!({"name":"r1-check","file":"src/lib.rs","old":"true","new":"false",
          "test":"verify","exact_test":"verify","target":"--lib","occurrence":1,
          "matches":null,"package":"weekend-db","manifest":null});
        let revision = "a".repeat(40);
        let registry =
            json!({"source_commit":revision,"source_sha256":"b".repeat(64),"cases":[case]})
                .to_string();
        fs::write(src.join("xtask/tests/mutations.json"), &registry).unwrap();
        fs::write(input.join("linux-runner"), "fixture runner").unwrap();
        let runner = digest(b"fixture runner");
        let identity = json!({"source":revision,"copied_source_sha256":{"xtask/tests/mutations.json":digest(registry.as_bytes())},
            "source_hashes":assurance::snapshot(&src).unwrap(),"rustc":COMPILER,"runner_sha256":runner});
        let files=Files::from([
            (MANIFEST.to_owned(),json!({"r1":{"registry_sha256":digest(registry.as_bytes())}}).to_string().into_bytes()),
            ("matrix.json".to_owned(),json!({"include":[{"os":"ubuntu-latest","profile":"debug","list":"ubuntu-latest-0.txt"}]}).to_string().into_bytes()),
            ("ubuntu-latest-0.txt".to_owned(),LIST.as_bytes().to_vec())
        ]);
        let plan = digest(&files[MANIFEST]);
        let local = receipt::Replay {
            source: identity.clone(),
            host: "linux",
            registry: &registry,
            hosted: false,
        };
        let set = hosts::ReplaySet::new(&src, input, &revision, &plan, &files).unwrap();
        let job = Job {
            name: JOB.to_owned(),
            list: LIST,
            release: false,
        };
        let key = json!({"job":JOB,"plan_sha256":plan,"number":1,"device":input.metadata().unwrap().dev(),"case_sha256":digest(LIST.as_bytes())});
        fs::write(
            attempt.join("attempt.json"),
            json!({"identity":key}).to_string(),
        )
        .unwrap();
        fs::write(attempt.join("cases.txt"), LIST).unwrap();
        emit(&worker, identity.clone(), case.clone(), false);
        let bytes = seal(&attempt, &key, &job, &local).unwrap();
        fs::write(attempt.join("complete.json"), &bytes).unwrap();
        let run = Run::new(input.to_owned());
        let session = Session {
            run: &run,
            root: input.join("linux/receipts"),
            pin: &plan,
            source: local,
            audit: true,
            retry: None,
        };
        assert_eq!(session.job(&job).unwrap()["sha256"], digest(&bytes));
        let report = json!({"scope":"selected local R1 jobs only","host":"ubuntu-latest","revision":revision,"planned":1,
        "job_filter":null,"complete":true,"plan_sha256":plan,"rejected":{},"verified":{(JOB):{"attempt":1,"sha256":digest(&bytes)}}});
        let mut audited = serde_json::to_vec_pretty(&report).unwrap();
        audited.push(b'\n');
        let pin = digest(&audited);
        fs::write(input.join("linux/audited.json"), audited).unwrap();
        let audit = || set.host("linux", "linux", "ubuntu-latest", &pin);
        assert_eq!(audit().unwrap()["verified"], report["verified"]);
        assert!(set.hosted_worker(&worker, "linux", LIST, false).is_err());
        fs::write(worker.join("dirty.stdout.log"), "drift").unwrap();
        assert!(audit().is_err());
        assert!(session.job(&job).is_err());
        emit(&worker, identity, case, true);
        assert_eq!(
            set.hosted_worker(&worker, "linux", LIST, false).unwrap()["commands"],
            8
        );
        assert!(set.hosted_worker(&worker, "linux", LIST, true).is_err());
        assert!(audit().is_err());
        let log = worker.join("r1-check.stdout.log");
        fs::write(
            &log,
            fs::read_to_string(&log)
                .unwrap()
                .replace("verify", "decoy1"),
        )
        .unwrap();
        assert!(set.hosted_worker(&worker, "linux", LIST, false).is_err());
    }
    #[test]
    fn isolated_worker_completes_the_next_attempt_and_audits_without_rerunning() {
        let tmp = Scratch::new(&std::env::temp_dir(), "tiny-worker").unwrap();
        let mut run = crate::mutations::tests_planning::tiny_project(tmp.path(), true);
        let revision = run
            .capture(&crate::support::cmd(["git", "rev-parse", "HEAD"]))
            .unwrap();
        let source = receipt::source(&run, &revision).unwrap();
        let store = tmp.path().join("jobs");
        let name = "tiny-debug";
        let prior = store.join(name).join("1");
        fs::create_dir(&store).unwrap();
        let job = Job {
            name: name.to_owned(),
            list: "memory-depth-zero\n",
            release: false,
        };
        let pin = digest(b"fixture plan");
        let mut session = Session {
            run: &run,
            root: store.clone(),
            source: receipt::Replay::local(source),
            pin: &pin,
            retry: None,
            audit: false,
        };

        // Source drift between plan verification and the worker must leave
        // an incomplete attempt and require an explicit retry.
        let memory = run.root.join("src/memory.rs");
        let original = fs::read(&memory).unwrap();
        fs::write(&memory, "// missing operation").unwrap();
        assert!(
            session
                .job(&job)
                .unwrap_err()
                .to_string()
                .contains("source expression changed")
        );
        assert!(!prior.join("complete.json").exists());
        let first = fs::read(prior.join("attempt.json")).unwrap();
        fs::write(&memory, original).unwrap();
        assert!(session.job(&job).is_err());
        session.retry = Some("source restored");
        let retry = session.job(&job);
        assert!(
            matches!(&retry, Ok(row) if row["attempt"] == 2),
            "{retry:?}"
        );
        let saved = retry.unwrap();
        let next = store.join(name).join("2");
        assert_eq!(
            saved["sha256"],
            digest(&fs::read(next.join("complete.json")).unwrap())
        );
        let record: Value =
            serde_json::from_slice(&fs::read(next.join("attempt.json")).unwrap()).unwrap();
        assert_eq!(record["retry_reason"], "source restored");
        assert!(record["prior_error"].is_string());
        assert_eq!(fs::read(prior.join("attempt.json")).unwrap(), first);
        assert!(!next.join("worker/build").exists() && !next.join("worker/source").exists());
        session.retry = None;
        session.audit = true;
        assert_eq!(session.job(&job).ok(), Some(saved));
        fs::write(next.join("cases.txt"), "another\n").unwrap();
        assert!(session.job(&job).is_err());
        assert!(!store.join(name).join("3").exists());
    }

    #[test]
    fn audit_routes_one_record_to_the_requested_host_and_job() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "worker-routing")?;
        let root = tmp.path().join("repo");
        let revision = super::super::tests_planning::tree(&root, true);
        let run = Run::new(root);
        let plan = tmp.path().join("plan");
        let runs = tmp.path().join("runs");
        fs::create_dir(&runs)?;
        let candidate = || Candidate {
            revision: revision.clone(),
            base: None,
        };
        let files = schedule(&run.root, &candidate())?;
        super::super::save(&plan, &files)?;
        for (host, os) in [
            ("macos", "macos-latest"),
            ("linux", "ubuntu-latest"),
            ("unsupported", "ubuntu-latest"),
        ] {
            let job = format!("{os}-0-debug");
            let record = json!({"attempt":3,"sha256":digest(job.as_bytes())});
            DISPATCH.set(Some((host, job.clone(), record.clone())));
            super::super::PRINTED.take();
            let result = audit(
                &run,
                Options {
                    candidate: candidate(),
                    plan: plan.clone(),
                    plan_sha256: digest(&files[MANIFEST]),
                    runs: runs.clone(),
                    job: Some(job.clone()),
                },
            );
            let unused = DISPATCH.take().is_some();
            let output = super::super::PRINTED.take();
            if host == "unsupported" {
                assert_eq!(
                    result.err().map(|e| e.to_string()).as_deref(),
                    Some("unsupported worker host")
                );
                assert!(unused && output.is_empty());
            } else {
                assert!(result.is_ok() && !unused, "{result:?}");
                let report: Value = serde_json::from_str(&output)?;
                assert_eq!(report["host"], os);
                assert_eq!(report["planned"], 1);
                assert_eq!(report["complete"], true);
                assert_eq!(report["verified"], json!({(job): record}));
                assert_eq!(report["rejected"], json!({}));
            }
        }
        assert_eq!(fs::read_dir(runs)?.count(), 0);
        Ok(())
    }
}

// Only this fixture supplies a completed job. Normal invocations in this
// disposable binary still execute Session::job and verify its receipts.
#[cfg(test)]
thread_local! {
    static DISPATCH: std::cell::RefCell<Option<(&'static str, String, Value)>> =
        const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
fn dispatch_host() -> &'static str {
    DISPATCH.with_borrow(|script| script.as_ref().map_or(std::env::consts::OS, |s| s.0))
}
#[cfg(test)]
impl Session<'_> {
    fn one(&self, job: &Job<'_>) -> Result<Value> {
        let Some((_, name, record)) = DISPATCH.take() else {
            return self.job(job);
        };
        ensure!(self.audit && job.name == name, "unexpected fixture job");
        Ok(record)
    }
}

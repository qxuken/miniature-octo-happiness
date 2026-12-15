#[cfg(test)]
mod tests_planning {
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
        let test = json!([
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
            COMPILER,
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
            "xtask/tests/mutations.json\0",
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
        evidence["profile"] = json!("debug");
        evidence["selection"] = json!({"host_os":"linux","prefixes":[],"shard_index":0,"shard_count":1,
            "matching_cases":["r1-check"],"selected_cases":["r1-check"]});
        fs::write(dir.join("evidence.json"), evidence.to_string()).unwrap();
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
}

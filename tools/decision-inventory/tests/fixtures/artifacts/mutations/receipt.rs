#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn worker_replay_requires_both_clean_steps_and_the_named_test() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "worker-receipt")?;
        let dir = tmp.path();
        let source = json!({"source":"abc","rustc":"rustc 1.100.0 (test)","copied_source_sha256":{"src/lib.rs":"abc"}});
        let input = Replay::local(source.clone());
        let name = "memory-depth-zero";
        let test = "allocation_limits_reject_each_independent_invalid_configuration";
        let case = parse_inventory(FIXTURE)?
            .cases
            .into_iter()
            .find(|c| c.name == name)
            .unwrap();
        let args = json!([
            "cargo",
            "+1.100.0",
            "test",
            "--offline",
            "--locked",
            "-p",
            "weekend-db",
            "--all-features",
            "--test",
            "allocation",
            test,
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
        let mut commands = Vec::new();
        let mut stage = |label: &str, argv: &Value, stdout: &str| -> Result<()> {
            let mutant = label == name;
            let p = json!({"pid":42,"returncode":if mutant {101}else {0},"elapsed_seconds":1.0,
            "failure":if mutant{Some("child exit Some(101)")}else{None},"cleanup_failure":null,"timed_out":false,"cancelled":false,
            "stdout_bytes":stdout.len(),"stderr_bytes":0,"rss_samples_kib":[],"sampled_peak_rss_kib":0,
            "cleanup_verified":true,"owned_descendants":[]});
            let out = format!("{label}.stdout.log");
            let err = format!("{label}.stderr.log");
            fs::write(dir.join(&out), stdout)?;
            fs::write(dir.join(&err), "")?;
            fs::write(dir.join(format!("{label}.process.json")), p.to_string())?;
            let mut row = json!({"name":label,"passed":true,"argv":argv,"exit_code":p["returncode"],"stdout":out,"stderr":err,"supervision":p,"cwd":if label.starts_with(name){"/worker/source"}else{"/checkout"}});
            if mutant {
                row["expected_assertion"] = json!(format!("test {test} ... FAILED"));
                row["expected_assertion_stream"] = json!("stdout");
                row["expected_exit"] = json!(101);
            }
            commands.push(row);
            Ok(())
        };
        stage("source", &json!(["git", "rev-parse", "HEAD"]), "abc\n")?;
        stage("dirty", &json!(["git", "status", "--porcelain"]), "")?;
        stage(
            "rustc-version",
            &json!(["rustc", "+1.100.0", "-vV"]),
            "rustc 1.100.0 (test)\n",
        )?;
        stage(
            "git-source",
            &json!([
                "git",
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z"
            ]),
            "src/lib.rs\0",
        )?;
        let summary = "0 ignored; 0 measured; 0 filtered out; finished in 0.1s\n";
        stage(
            &format!("{name}-baseline"),
            &args,
            &format!(
                "running 1 test\ntest {test} ... ok\ntest result: ok. 1 passed; 0 failed; {summary}"
            ),
        )?;
        stage(&format!("{name}-clean"), &clean, "")?;
        let failed = format!(
            "running 1 test\ntest {test} ... FAILED\ntest result: FAILED. 0 passed; 1 failed; {summary}"
        );
        stage(name, &args, &failed)?;
        stage(&format!("{name}-restore-clean"), &clean, "")?;
        let mut result = json!(case);
        result["caught"] = json!(true);
        result["command"] = args;
        let mut evidence = json!({"passed":true,"dirty":false,"cancelled":false,"git_identity_available":true,"profile":"debug",
            "selection":{"host_os":input.host,"prefixes":[],"shard_index":0,"shard_count":1,"matching_cases":[name],"selected_cases":[name]},
            "commands":commands,"results":[result]});
        evidence
            .as_object_mut()
            .unwrap()
            .extend(source.as_object().unwrap().clone());
        let save = |v: &Value| fs::write(dir.join("evidence.json"), v.to_string());
        save(&evidence)?;
        assert_eq!(
            replay(dir, &input, name, false)
                .err()
                .map(|e| e.to_string()),
            None
        );
        assert!(replay(dir, &input, name, true).is_err());
        let mut wrong = evidence.clone();
        wrong["rustc"] = json!("rustc from another worker");
        save(&wrong)?;
        assert_eq!(
            replay(dir, &input, name, false)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("worker identity changed at rustc")
        );
        let mut incomplete = evidence.clone();
        incomplete["commands"].as_array_mut().unwrap().pop();
        save(&incomplete)?;
        assert!(
            replay(dir, &input, name, false)
                .unwrap_err()
                .to_string()
                .contains("missing stage")
        );
        save(&evidence)?;
        fs::write(
            dir.join(format!("{name}.stdout.log")),
            failed.replace("allocation", "ALLOCATION"),
        )?;
        assert!(
            replay(dir, &input, name, false)
                .unwrap_err()
                .to_string()
                .contains("invalid test verdict")
        );
        Ok(())
    }
}

// A real ready line remains in the log. Track whether the client attempts
// to consume the same announcement twice, while allowing any empty polls.
#[cfg(all(test, unix))]
thread_local! {
    static LINES: std::cell::Cell<Option<usize>>=const{std::cell::Cell::new(None)};
}
#[cfg(all(test, unix))]
fn read_ready(output: &Path) -> Result<Option<String>> {
    let line = ready_line(output)?;
    if line.is_some()
        && let Some(n) = LINES.get()
    {
        LINES.set(Some(n + 1));
    }
    Ok(line)
}

#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::support::Scratch;

    fn context(dir: &Scratch) -> Run {
        let mut run = Run::new(dir.path().to_owned());
        run.env = BTreeMap::from([("PATH".into(), dir.path().into())]);
        run
    }

    #[test]
    fn detached_evidence_has_no_checkout_identity() -> Result<()> {
        let dir = Scratch::new(&std::env::temp_dir(), "detached")?;
        let run = context(&dir);
        let relative = Path::new("proof");
        let output = dir.path().join(relative);
        assert_eq!(absolute(&run.root, relative), output);
        assert_eq!(absolute(&output, &run.root), run.root);
        let campaign = Campaign::detached(&run, relative, "identity");
        assert!(campaign.is_ok());
        let campaign = campaign?;
        assert_eq!(campaign.output, output);
        let proof: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(proof["git_identity_available"], false);
        assert_eq!(proof.get("source"), Some(&Value::Null));
        assert_eq!(proof.get("dirty"), Some(&Value::Null));
        Ok(())
    }

    #[test]
    fn unwind_requests_stop_only_on_the_exceptional_path() {
        let stop = AtomicBool::new(false);
        drop(StopOnUnwind(&stop));
        assert!(!stop.load(Ordering::Relaxed));
        let result = std::panic::catch_unwind(|| {
            let _guard = StopOnUnwind(&stop);
            panic!("simulated client panic")
        });
        assert!(result.is_err());
        assert!(stop.load(Ordering::Relaxed));
    }

    #[test]
    fn saved_command_distinguishes_exit_stop_marker_and_invocation_error() -> Result<()> {
        let dir = Scratch::new(&std::env::temp_dir(), "assurance-record")?;
        let run = context(&dir);
        let mut c = Campaign::detached(&run, Path::new("proof"), "record")?;
        let request = c.request(cmd(["fixture"]), "case", 1., &run.root)?;
        fs::write(&request.stdout, "payload\r\n")?;
        fs::write(&request.stderr, "check failed")?;
        let report = |code: i32, stopped: bool| supervise::Report {
            cleanup_verified: true,
            returncode: Some(code),
            stopped,
            failure: (code > 0).then(|| format!("child exit Some({code})")),
            ..Default::default()
        };
        for (i, (observed, expected, valid)) in [
            (
                Ok(report(7, false)),
                ExpectedExit::Assertion("check failed"),
                true,
            ),
            (Ok(report(7, false)), ExpectedExit::Code(7), true),
            (Ok(report(0, false)), ExpectedExit::Success, true),
            (Ok(report(0, false)), ExpectedExit::StoppedOrSuccess, true),
            (
                Ok(report(-libc::SIGKILL, true)),
                ExpectedExit::StoppedOrSuccess,
                true,
            ),
            (Ok(report(7, false)), ExpectedExit::StoppedOrSuccess, false),
            (
                Err(anyhow::anyhow!("request denied")),
                ExpectedExit::Success,
                false,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let result = c.record("case", &request, observed, expected);
            assert_eq!(result.is_ok(), valid, "case {i}: {result:?}");
            if valid {
                assert_eq!(result?.as_str(), "payload");
            }
        }
        let proof: Value = serde_json::from_slice(&fs::read(c.output.join("evidence.json"))?)?;
        let calls = &proof["commands"];
        assert_eq!(calls[0]["expected_assertion"], "check failed");
        assert_eq!(calls[1]["expected_exit"], 7);
        assert_eq!(calls[3]["supervision"]["stopped"], false);
        assert_eq!(calls[4]["supervision"]["stopped"], true);
        assert_eq!(calls[5]["passed"], false);
        assert_eq!(calls[6]["invocation_error"], "request denied");
        assert_eq!(calls[6]["supervision"], Value::Null);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn a_readiness_announcement_is_consumed_once() -> Result<()> {
        let dir = Scratch::new(&std::env::temp_dir(), "assurance-once")?;
        let run = context(&dir);
        let mut c = Campaign::detached(&run, Path::new("proof"), "ready")?;
        LINES.set(Some(0));
        let result = c.ready_process(
            cmd(["\0ready-fixture", "once"]),
            "once",
            (Duration::from_secs(2), 4.),
            false,
            |line| Ok(line.to_owned()),
            |_, line| {
                assert_eq!(line, "ready");
                Ok(37)
            },
        );
        assert_eq!(result.ok(), Some(37));
        assert_eq!(LINES.take(), Some(1));
        assert_eq!(c.evidence["commands"][0]["supervision"]["stopped"], true);
        Ok(())
    }

    #[test]
    fn readiness_keeps_client_result_and_retires_the_worker() -> Result<()> {
        let dir = Scratch::new(&std::env::temp_dir(), "assurance-ready")?;
        let run = context(&dir);
        let mut c = Campaign::detached(&run, Path::new("proof"), "ready")?;
        // The worker thread has its own thread-local state. The private
        // supervisor fixture recognizes this unlaunchable argv explicitly.
        for (label, client_error, server_error) in [
            ("client", true, false),
            ("stop", false, false),
            ("both", true, true),
        ] {
            let result = c.ready_process(
                cmd(["\0ready-fixture", label]),
                label,
                (Duration::from_secs(2), 4.),
                client_error,
                |line| Ok(line.to_owned()),
                |_, line| {
                    assert_eq!(line, "ready");
                    ensure!(!client_error, "client rejected");
                    Ok(37)
                },
            );
            match (client_error, server_error) {
                (false, false) => assert_eq!(result.ok(), Some(37)),
                (true, false) => assert_eq!(
                    result.err().map(|e| e.to_string()).as_deref(),
                    Some("client rejected")
                ),
                _ => assert!(result.is_err_and(|e| {
                    e.to_string()
                        .contains("client rejected; both failed (fixture exit)")
                })),
            }
            let record = c.evidence["commands"].as_array().unwrap().last().unwrap();
            assert_eq!(record["supervision"]["stopped"], true);
            assert_eq!(record["passed"], !server_error);
        }
        Ok(())
    }

    #[test]
    fn a_stopped_server_cannot_count_as_normal_completion() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "assurance-stop")?;
        let run = context(&tmp);
        let mut c = Campaign::detached(&run, Path::new("proof"), "expected success")?;
        let request = c.request(cmd(["fixture"]), "stop", 1., &run.root)?;
        let report = supervise::Report {
            returncode: Some(-libc::SIGKILL),
            stopped: true,
            cleanup_verified: true,
            ..Default::default()
        };
        let result = c.record("stop", &request, Ok(report), ExpectedExit::Success);
        assert_eq!(
            result.err().map(|e| e.to_string()),
            Some(format!(
                "stop failed (unexpected terminal status). See {}",
                c.output.display()
            ))
        );
        let proof = crate::delivery::read_json(&c.output.join("evidence.json"))?;
        assert_eq!(proof["commands"][0]["passed"], false);
        assert_eq!(proof["commands"][0]["supervision"]["stopped"], true);
        Ok(())
    }
}

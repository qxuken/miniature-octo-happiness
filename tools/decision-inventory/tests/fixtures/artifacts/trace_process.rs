#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::support::{Scratch, cmd, path};
    use std::os::unix::ffi::OsStringExt;

    #[test]
    fn stopped_report_requires_the_reserved_exit_and_verified_cleanup() {
        let code = i64::from(crate::windows_process::JOB_TERMINATION_EXIT);
        for (stopped, exit, cleanup_verified, failure, ok) in [
            (true, Some(code), true, None, true),
            (false, Some(code), true, None, false),
            (true, Some(0), true, None, false),
            (true, Some(code), false, None, false),
            (true, Some(code), true, Some("leak".to_owned()), false),
        ] {
            let report = Report {
                stopped,
                exit,
                cleanup_verified,
                failure,
                ..Default::default()
            };
            assert_eq!(report.stopped_cleanly(), ok);
            assert_eq!(report.qualifies(true), !stopped);
        }
    }

    #[test]
    fn stoppable_admission_runs_before_the_simulated_child() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "stoppable")?;
        let root = temp.path();
        let mut request = Request {
            argv: &cmd(["active"]),
            cwd: root,
            env: &BTreeMap::new(),
            stdout: &root.join("stdout"),
            stderr: &root.join("stderr"),
            timeout: 1.,
            maximum: 0,
        };
        let stop = std::sync::atomic::AtomicBool::new(true);
        assert_eq!(
            run_stoppable(&request, &stop)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("invalid trace process request")
        );
        assert!(!request.stdout.exists() && !request.stderr.exists());
        request.maximum = 1024;
        let report = run_stoppable(&request, &stop);
        assert!(report.is_ok_and(|r| r.stopped_cleanly() && !r.qualifies(true)));
        assert_eq!(fs::read(request.stdout)?, b"sample");
        Ok(())
    }

    #[test]
    fn scripted_outcomes_separate_cleanup_exit_timeout_and_cancellation() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "trace-reports")?;
        let root = temp.path();
        for (mode, clean, reason, qualified) in [
            ("ok", true, None, true),
            ("exit", true, None, true),
            ("drop", false, None, false),
            ("cleanup", false, None, false),
            (
                "timeout",
                true,
                Some("trace command cancelled/deadline"),
                false,
            ),
            (
                "cancel",
                true,
                Some("trace command cancelled/deadline"),
                false,
            ),
            ("failed", true, Some("I/O"), false),
        ] {
            let req = Request {
                argv: &cmd(["trace-fixture", mode]),
                cwd: root,
                env: &BTreeMap::new(),
                stdout: &root.join("stdout"),
                stderr: &root.join("stderr"),
                timeout: 3.,
                maximum: 32,
            };
            let report = run(&req)?;
            assert_eq!(report.cleanup_verified, clean);
            assert_eq!(report.failure.as_deref(), reason);
            assert_eq!(report.qualifies(true), qualified);
            assert_eq!(report.qualifies(false), mode == "ok");
        }
        Ok(())
    }
    #[test]
    fn trace_admission_only_allows_absent_output_under_a_real_directory() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "admit")?;
        let root = dunce::canonicalize(tmp.path())?;
        fs::write(root.join("occupied"), b"owned")?;
        assert!(matches!(admission(&root,Path::new("fresh")),Ok(p) if p==root.join("fresh")));
        assert!(
            admission(&root, Path::new("occupied"))
                .is_err_and(|e| e.to_string() == "output already exists")
        );
        assert!(
            admission(&root, Path::new("occupied/inner")).is_err_and(|e| e
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotADirectory))
        );
        assert_eq!(fs::read(root.join("occupied"))?, b"owned");
        Ok(())
    }

    #[test]
    fn malformed_trace_command_or_environment_creates_neither_stream() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-encoding")?;
        let stdout = tmp.path().join("stdout");
        let stderr = tmp.path().join("stderr");
        let bad = OsString::from_vec(vec![0xff]);
        let command = cmd(["/bin/sh", "-c", "exit 0"]);
        for (argv, key, value, expected) in [
            (
                vec![bad.clone()],
                path("key"),
                path("value"),
                "UTF-8 trace command",
            ),
            (
                command.clone(),
                bad.clone(),
                path("value"),
                "UTF-8 env name",
            ),
            (command, path("key"), bad, "UTF-8 env value"),
        ] {
            let env = BTreeMap::from([(key, value)]);
            let err = run(&Request {
                argv: &argv,
                cwd: tmp.path(),
                env: &env,
                stdout: &stdout,
                stderr: &stderr,
                timeout: 5.,
                maximum: 128,
            })
            .unwrap_err();
            assert_eq!(err.to_string(), expected);
            assert!(!stdout.exists() && !stderr.exists());
        }
        Ok(())
    }
}

// A private request returns a predefined process outcome without
// starting a child. Other tests continue to exercise their real input.
#[cfg(unix)]
fn trace_report(req: &crate::supervise::Request) -> Result<crate::supervise::Report> {
    if req.argv.first().is_none_or(|v| v != "trace-fixture") {
        return crate::supervise::run(req);
    }
    assert_eq!(req.argv.len(), 2);
    let mut report = crate::supervise::Report {
        returncode: Some(0),
        cleanup_verified: true,
        ..Default::default()
    };
    match req.argv[1].as_str() {
        "ok" => (),
        "exit" => {
            report.returncode = Some(1);
            report.failure = Some("child exit Some(1)".into());
        }
        "drop" => report.cleanup_verified = false,
        "cleanup" => report.cleanup_failure = Some("not retired".into()),
        "cancel" => report.cancelled = true,
        "timeout" => report.timed_out = true,
        "failed" => report.failure = Some("I/O".into()),
        _ => panic!("unknown transcript"),
    }
    Ok(report)
}

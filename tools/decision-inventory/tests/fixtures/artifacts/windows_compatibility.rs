// A complete first line must transfer control to the action or reject the
// address. Count observations without changing the parser or its replies.
#[cfg(unix)]
fn count_line(output: &Path) -> Result<Option<String>> {
    let line = ready_line(output)?;
    if line.is_some() {
        offline::COMPLETE.set(offline::COMPLETE.get() + 1);
    }
    Ok(line)
}

#[cfg(unix)]
mod offline {
    use super::*;
    use windows_process::Report;

    // A server may finish before the controller decides whether to stop it.
    // Read the controller's actual flag after the scoped worker has joined.
    thread_local! {
        static FINAL_STOP: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
        pub(super) static COMPLETE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    pub(super) struct Stop(AtomicBool);
    impl std::ops::Deref for Stop {
        type Target = AtomicBool;
        fn deref(&self) -> &AtomicBool {
            &self.0
        }
    }
    impl Drop for Stop {
        fn drop(&mut self) {
            FINAL_STOP.set(Some(self.0.load(Ordering::Relaxed)));
        }
    }
    pub(super) fn stop(initial: bool) -> Stop {
        FINAL_STOP.set(None);
        Stop(AtomicBool::new(initial))
    }
    pub(super) fn final_stop() -> Option<bool> {
        FINAL_STOP.take()
    }

    pub(super) fn runner(run: &Run) -> Result<PathBuf> {
        Ok(run.root.join("driver"))
    }
    pub(super) fn save(output: &Path, proof: &Value) -> Result<()> {
        fs::write(
            output.join("simulation.json"),
            serde_json::to_vec(&json!({"simulated":proof}))?,
        )?;
        Ok(())
    }
    pub(super) fn invoke(request: &Request<'_>) -> Result<Report> {
        let mut report = Report {
            exit: Some(0),
            cleanup_verified: true,
            pid: Some(91),
            ..Default::default()
        };
        let mut error = "";
        let output = match request.argv[0].to_str().context("command")? {
            "git" if request.argv[1] == "rev-parse" => "frozen\n",
            "git" => "",
            "whoami.exe" => "user,\"S-1-5-21\"\n",
            "icacls.exe" => {
                ensure!(request.argv[4] == "*S-1-5-21:(OI)(CI)F", "invalid owner");
                "restricted"
            }
            "refuse" | "refuse-leak" => {
                report.cleanup_verified = request.argv[0] != "refuse-leak";
                report.exit = Some(1);
                error = "missing fixture";
                ""
            }
            "custom" => {
                report.exit = Some(12);
                "stage"
            }
            "incomplete" => {
                report.cleanup_verified = false;
                ""
            }
            "launch" => anyhow::bail!("no launcher"),
            "pass" | "nonutf8" => "ready\n",
            _ => anyhow::bail!("unexpected command"),
        };
        fs::write(
            request.stdout,
            if request.argv[0] == "nonutf8" {
                &[255]
            } else {
                output.as_bytes()
            },
        )?;
        fs::write(request.stderr, error)?;
        Ok(report)
    }
    pub(super) fn server(req: &Request<'_>, stop: &AtomicBool) -> Result<Report> {
        let bad = req.argv[0] == "bad";
        let line = if bad {
            "ready 192.0.2.1:8000\n"
        } else {
            "ready 127.0.0.1:8000\n"
        };
        fs::write(
            req.stdout,
            if req.argv[0] == "long" {
                &[65; 512]
            } else {
                line.as_bytes()
            },
        )?;
        fs::write(req.stderr, [])?;
        let start = Instant::now();
        while !stop.load(Ordering::Relaxed) && !req.cwd.join("done").is_file() {
            ensure!(
                start.elapsed() < Duration::from_secs(2),
                "unreleased synthetic server"
            );
            thread::sleep(Duration::from_millis(2));
        }
        let stopped = stop.load(Ordering::Relaxed);
        Ok(Report {
            exit: Some(if stopped {
                windows_process::JOB_TERMINATION_EXIT.into()
            } else {
                0
            }),
            cleanup_verified: req.argv[0] != "leak" && req.argv[0] != "double",
            stopped,
            ..Default::default()
        })
    }
}

#[cfg(unix)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;
    fn setup() -> Result<(Scratch, Run)> {
        let temp = Scratch::new(&std::env::temp_dir(), "compatibility")?;
        let run = Run::new(temp.path().into());
        for name in INPUTS {
            let f = run.root.join(name);
            fs::create_dir_all(f.parent().unwrap())?;
            fs::write(f, name)?;
        }
        fs::write(run.root.join("driver"), "placeholder")?;
        Ok((temp, run))
    }
    fn saved(output: &Path) -> Result<Value> {
        assert!(!output.join("evidence.json").try_exists()?);
        let doc: Value = serde_json::from_slice(&fs::read(output.join("simulation.json"))?)?;
        Ok(doc["simulated"].clone())
    }

    #[test]
    fn shutdown_signal_is_reserved_for_unwinding() {
        let stop = AtomicBool::new(false);
        drop(StopOnUnwind(&stop));
        assert!(!stop.load(Ordering::Relaxed));
        let result = std::panic::catch_unwind(|| {
            let _guard = StopOnUnwind(&stop);
            panic!("simulated client failure");
        });
        assert!(result.is_err());
        assert!(stop.load(Ordering::Relaxed));
    }

    #[test]
    fn offline_capture_accepts_the_specified_exit_and_records_the_report() -> Result<()> {
        // Exercise capture directly. Campaign initialization would consume
        // the first exit-code check while reading its source identity.
        let tmp = Scratch::new(&std::env::temp_dir(), "compatibility-exit")?;
        let invocation = Invocation {
            args: cmd(["custom"]),
            name: "stage",
            cwd: tmp.path().to_owned(),
            stdout: tmp.path().join("stage.stdout"),
            stderr: tmp.path().join("stage.stderr"),
            timeout: 1.,
            maximum: 1024,
        };
        let captured = invocation.capture(&BTreeMap::new(), Exit::Code(12), None)?;
        assert_eq!(captured.record["passed"], true);
        assert_eq!(captured.output.ok().as_deref(), Some("stage"));
        assert_eq!(captured.record["expected_exit_code"], 12);
        assert_eq!(captured.record["pid"], 91);
        assert_eq!(captured.record["exit_code"], 12);
        assert_eq!(captured.record["cleanup_verified"], true);
        assert_eq!(
            captured.record["report"],
            json!(windows_process::Report {
                pid: Some(91),
                exit: Some(12),
                cleanup_verified: true,
                ..Default::default()
            })
        );
        Ok(())
    }

    #[test]
    fn offline_capture_stoppable_server_reports_the_termination_status() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "compatibility-server")?;
        let invocation = Invocation {
            args: cmd(["pass"]),
            name: "server",
            cwd: tmp.path().to_owned(),
            stdout: tmp.path().join("server.stdout"),
            stderr: tmp.path().join("server.stderr"),
            timeout: 1.,
            maximum: 1024,
        };
        // Request shutdown before entering the scripted server. A plain
        // invocation would return exit zero and a different stdout.
        let stop = AtomicBool::new(true);
        let captured = invocation.capture(&BTreeMap::new(), Exit::StoppedOrSuccess, Some(&stop))?;
        assert_eq!(captured.record["passed"], true);
        assert_eq!(
            captured.output.ok().as_deref(),
            Some("ready 127.0.0.1:8000")
        );
        assert_eq!(captured.record["report"]["stopped"], true);
        assert_eq!(
            captured.record["exit_code"],
            windows_process::JOB_TERMINATION_EXIT
        );
        assert_eq!(captured.record["cleanup_verified"], true);
        Ok(())
    }

    #[test]
    fn successful_exit_is_separate_from_output_and_readiness_validation() -> Result<()> {
        let (_temp, run) = setup()?;
        let mut c = Campaign::new(&run, Path::new("exit"), "scripted")?;
        let invocation = c.invocation(cmd(["pass"]), "natural-exit", 1., &run.root)?;
        let captured = invocation.capture(&c.env, Exit::StoppedOrSuccess, None)?;
        assert_eq!(captured.record["passed"], true);
        assert_eq!(captured.output.ok().as_deref(), Some("ready"));
        let bad = c.command(cmd(["nonutf8"]), "malformed", None, 1.);
        assert!(bad.is_err_and(|e| e.is::<std::io::Error>()));
        let too_long = c.loopback(
            cmd(["long"]),
            "oversized",
            (Duration::from_secs(1), 2.),
            false,
            |_, _| Ok(()),
        );
        assert_eq!(
            too_long.err().map(|e| e.to_string()).as_deref(),
            Some("oversized server readiness")
        );
        Ok(())
    }
    #[test]
    fn offline_scope_tracks_limits_status_and_input_hashes() -> Result<()> {
        let (_temp, run) = setup()?;
        let output = run.root.join("out");
        let mut c = Campaign::new(&run, &output, "simulation")?;
        assert!(Campaign::new(&run, &output, "duplicate").is_err());
        assert_eq!(c.evidence["source"], "frozen");
        assert_eq!(c.evidence["dirty"], false);
        assert!(c.limits(1, None).is_ok());
        for (limit, file) in [(0, None), (1, Some(1)), (64 * 1024 * 1024 + 1, None)] {
            assert!(c.limits(limit, file).is_err());
        }
        assert!(c.limits(64 * 1024 * 1024, None).is_ok());
        assert_eq!(c.command(cmd(["pass"]), "ok", None, 5.)?, "ready");
        assert_eq!(c.command_exit(cmd(["custom"]), "custom", 12, 5.)?, "stage");
        assert!(
            c.command(cmd(["refuse"]), "reject", Some("missing fixture"), 5.)
                .is_ok()
        );
        assert!(
            c.pair([("one", cmd(["pass"])), ("two", cmd(["pass"]))], 1.)
                .is_ok()
        );
        c.finish(Ok(()))?;
        let proof = saved(&output)?;
        assert_eq!(proof["passed"], true);
        assert_eq!(proof["commands"].as_array().unwrap().len(), 7);
        assert_eq!(proof["commands"][3]["expected_exit_code"], 12);
        assert_eq!(
            proof["commands"][4]["expected_assertion"],
            "missing fixture"
        );
        Ok(())
    }
    #[test]
    fn offline_private_campaign_restricts_each_directory_and_rejects_drift() -> Result<()> {
        let (_temp, run) = setup()?;
        let out = run.root.join("private");
        let mut c = Campaign::new_private(&run, &out, "scripted")?;
        for n in [0, 1, 2] {
            let paths = [("first", run.root.as_path()), ("second", out.as_path())];
            c.restrict_directories(&paths[..n])?;
        }
        fs::write(run.root.join(INPUTS[0]), "changed")?;
        assert!(c.finish(Ok(())).is_err());
        let proof = saved(&out)?;
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["output_creation"]["owner_sid"], "S-1-5-21");
        assert_eq!(proof["commands"].as_array().unwrap().len(), 8);
        assert_eq!(proof["commands"][7]["label"], "second-restrict-acl");
        assert_eq!(proof["error"], "compatibility qualification inputs changed");
        Ok(())
    }
    #[test]
    fn offline_rejections_keep_both_command_records() -> Result<()> {
        let (_temp, run) = setup()?;
        let out = run.root.join("reject");
        let mut c = Campaign::new(&run, &out, "simulated")?;
        assert!(c.command(cmd(["pass"]), "", None, 1.).is_err());
        assert!(c.command(cmd(["pass"]), "bad/name", None, 1.).is_err());
        for (name, marker) in [
            ("incomplete", None),
            ("pass", Some("missing")),
            ("refuse", Some("other")),
            ("launch", None),
        ] {
            assert!(c.command(cmd([name]), name, marker, 5.).is_err());
        }
        assert!(
            c.pair([("One", cmd(["pass"])), ("one", cmd(["pass"]))], 1.)
                .is_err()
        );
        for (a, b) in [("pass", "refuse"), ("refuse", "pass")] {
            assert!(
                c.pair([("left", cmd([a])), ("right", cmd([b]))], 1.)
                    .is_err()
            );
        }
        assert!(c.finish(Err(anyhow!("rejected"))).is_err());
        let proof = saved(&out)?;
        let rows = proof["commands"].as_array().unwrap();
        assert_eq!(rows.len(), 10);
        assert_eq!(rows[5]["error"], "no launcher");
        assert_eq!(rows[6]["passed"], true);
        assert_eq!(rows[7]["passed"], false);
        assert_eq!(rows[8]["passed"], false);
        assert_eq!(rows[9]["passed"], true);
        assert_eq!(proof["error"], "rejected");
        Ok(())
    }
    #[test]
    fn offline_matching_error_text_cannot_hide_a_cleanup_failure() -> Result<()> {
        let (_temp, run) = setup()?;
        let mut c = Campaign::new(&run, Path::new("reject-leak"), "scripted")?;
        for (mode, expected) in [("refuse", true), ("refuse-leak", false)] {
            let accepted = c.command(cmd([mode]), mode, Some("missing fixture"), 1.);
            assert_eq!(accepted.is_ok(), expected);
        }
        let result = c.loopback(
            cmd(["double"]),
            "double",
            (Duration::from_secs(1), 2.),
            false,
            |_, _| -> Result<()> { anyhow::bail!("client refused") },
        );
        assert!(result.is_err());
        let message = format!("{:#}", result.unwrap_err());
        assert!(message.starts_with("client refused; "), "{message}");
        Ok(())
    }
    #[test]
    fn stop_after_worker_exit_is_still_observable() {
        let stop = offline::stop(false);
        thread::scope(|scope| {
            let worker = scope.spawn(|| stop.load(Ordering::Relaxed));
            assert!(!worker.join().unwrap());
            stop.store(true, Ordering::Relaxed);
        });
        assert_eq!(offline::final_stop(), None);
        drop(stop);
        assert_eq!(offline::final_stop(), Some(true));
        assert_eq!(offline::final_stop(), None);
    }

    #[test]
    fn offline_loopback_requires_ready_address_and_clean_retirement() -> Result<()> {
        let (_temp, run) = setup()?;
        let mut c = Campaign::new(&run, Path::new("server"), "scripted")?;
        for mode in ["stop", "bad", "client", "leak", "done"] {
            let result = c.loopback(
                cmd([mode]),
                mode,
                (Duration::from_secs(1), 2.),
                mode == "done",
                |_, addr| {
                    assert_eq!(addr.to_string(), "127.0.0.1:8000");
                    if mode == "done" {
                        fs::write(run.root.join("done"), [])?;
                    }
                    ensure!(mode != "client", "client failed");
                    Ok(42)
                },
            );
            assert_eq!(result.ok(), matches!(mode, "done" | "stop").then_some(42));
            assert_eq!(offline::COMPLETE.take(), 1);
            assert_eq!(offline::final_stop(), Some(mode != "done"));
        }
        let rows = c.evidence["commands"].as_array().unwrap();
        assert_eq!(rows.len(), 7);
        assert_eq!(rows[2]["report"]["stopped"], true);
        assert_eq!(rows[5]["cleanup_verified"], false);
        assert_eq!(rows[6]["report"]["stopped"], false);
        Ok(())
    }
}

// Attribute the captured exit policy to the test that owns this scoped worker.
// Use the same scoped thread and the original closure, result and join handle.
#[cfg(all(test, unix))]
trait Named<'scope> {
    fn named<T: Send + 'scope>(
        &'scope self,
        task: impl FnOnce() -> T + Send + 'scope,
    ) -> thread::ScopedJoinHandle<'scope, T>;
}
#[cfg(all(test, unix))]
impl<'scope, 'env> Named<'scope> for thread::Scope<'scope, 'env> {
    fn named<T: Send + 'scope>(
        &'scope self,
        task: impl FnOnce() -> T + Send + 'scope,
    ) -> thread::ScopedJoinHandle<'scope, T> {
        let name = thread::current().name().expect("named caller").to_owned();
        thread::Builder::new()
            .name(name)
            .spawn_scoped(self, task)
            .unwrap()
    }
}

#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn two_covering_replies_per_peer_are_required_after_the_last_change() {
        let expected = (3, 201, 11, vec![2, 3]);
        let valid = "state 5 3 [201] [11] [2, 3]";
        let mut states = [valid, valid].map(|line| State::parse(line).unwrap());
        assert_eq!(states[0].json(), json!([5, 3, [201], [11], [2, 3]]));
        for invalid in [
            "state 5 4 [201] [11] [2, 3]",
            "state 5 3 [201,202] [11] [2, 3]",
            "state 5 3 [201] [11,12] [2, 3]",
            "state 5 3 [201] [11] [2]",
        ] {
            assert!(!State::parse(invalid).unwrap().matches(&expected));
        }
        for invalid in [
            "state 18446744073709551616 3 [201] [11] [2]",
            "state 5 18446744073709551616 [201] [11] [2]",
            "state 5 3 [201,] [11] [2]",
            "state 5 3 [201] [11,] [2]",
            "state 5 3 [201] [11] [2,]",
        ] {
            assert!(State::parse(invalid).is_err());
        }
        let mut covering = Covering::default();
        let ack = |a, b| [(a, Some(3)), (b, Some(3))];
        assert!(!covering.observe(&states, ack(2, 7), &expected));
        assert!(!covering.observe(&states, ack(4, 8), &expected));
        assert!(!covering.observe(&states, ack(3, 9), &expected));
        assert!(covering.observe(&states, ack(4, 9), &expected));
        states[1].revision += 1;
        assert!(!covering.observe(&states, ack(5, 10), &expected));
        assert!(!covering.observe(&states, [(7, None), (12, Some(3))], &expected));
        assert_eq!(covering.revisions, None);
        assert!(!covering.observe(&states, ack(8, 13), &expected));
        assert!(covering.observe(&states, ack(10, 15), &expected));
        states[0].goals.clear();
        assert!(!covering.observe(&states, ack(11, 16), &expected));
        assert_eq!(covering.revisions, None);
    }

    #[test]
    fn replies_cannot_invent_progress_or_drop_changes_from_the_event_log() {
        assert_eq!(peer_ack("peer 3 ack 7").unwrap(), (3, Some(7)));
        assert_eq!(peer_ack("peer 0 idle").unwrap(), (0, None));
        assert_eq!(peer_ack("peer 8 error busy").unwrap(), (8, None));
        for invalid in [
            "",
            "peer 2",
            "peer -1 idle",
            "peer 3 ack ",
            "peer 3 ack -1",
            "peer 3 error ",
            "peer 3 ok",
            "peer 3 ack 18446744073709551616",
        ] {
            assert!(peer_ack(invalid).is_err(), "{invalid}");
        }
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "offline-study").unwrap();
        let run = Run::new(temp.path().to_owned());
        let campaign = Campaign::detached(&run, &temp.path().join("proof"), "offline").unwrap();
        let path = campaign.output.join("events.jsonl");
        let mut expected = Vec::new();
        for event in [
            json!({"phase":"offline","note":"before\nafter"}),
            json!({"phase":"sync","revision":8}),
        ] {
            assert!(log_event(&campaign, &event).is_ok());
            expected.push(event);
            let rows = std::fs::read_to_string(&path)
                .unwrap()
                .lines()
                .map(|r| serde_json::from_str::<Value>(r).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(rows, expected);
        }
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(log_event(&campaign, &Value::Null).is_err());
    }
    #[test]
    fn container_exit_requires_exact_status_and_verified_cleanup() {
        let make = || Report {
            returncode: Some(137),
            failure: Some("child exit Some(137)".into()),
            cleanup_verified: true,
            ..Default::default()
        };
        assert!(Exit::ContainerKill.accepts(&make()));
        assert!(!Exit::Graceful.accepts(&make()));
        assert!(!Exit::NativeKill.accepts(&make()));
        for rejected in [
            Report {
                cleanup_verified: false,
                ..make()
            },
            Report {
                cleanup_failure: Some("timeout".into()),
                ..make()
            },
            Report {
                timed_out: true,
                ..make()
            },
            Report {
                cancelled: true,
                ..make()
            },
            Report {
                returncode: Some(1),
                ..make()
            },
            Report {
                failure: None,
                ..make()
            },
            Report {
                failure: Some("child exit Some(1)".into()),
                ..make()
            },
        ] {
            assert!(!Exit::ContainerKill.accepts(&rejected));
        }
        assert!(Exit::Graceful.accepts(&Report {
            returncode: Some(0),
            cleanup_verified: true,
            ..Default::default()
        }));
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests_local {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn wrong_filesystem_retires_the_staged_peer_without_claiming_a_round() {
        verify_host(false);
    }
    #[test]
    fn offline_archived_study_binds_copied_database_after_restart_and_removal() {
        verify_host(true);
    }
    fn verify_host(ext4: bool) {
        let _active = sim::reset(if ext4 { "ok" } else { "" });
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "study-soak-layout").unwrap();
        let root = tmp.path();
        let context = setup(
            root,
            r#"
while test "$1" != --target-dir;do shift;done
mkdir -p "$2/release"
cp "$FIXTURES/peer" "$2/release/study-peer"
"#,
        );
        let bin = root.join("transcripts");
        script(&bin.join("diskutil"), "echo fixture-volume");
        script(
            &bin.join("peer"),
            r#"
case "$1" in
keygen) mkdir "$2"; echo public > "$2/cert.der" ;;
init) echo original > "$2" ;;
*) exit 1 ;;
esac
"#,
        );
        script(
            &bin.join("docker"),
            r#"
case "$1" in
image) echo "$4" ;;
volume|ps|rm|run) exit 0 ;;
cp)
    case "$2" in
        *:/data/b.db) echo copied > "$3" ;;
        *) test -e "$2" ;;
    esac ;;
exec)
    case "$3" in
        sha256sum) echo '123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0  /data/build/release/study-peer' ;;
        findmnt) if test -f "$FIXTURES/ext4";then cat "$FIXTURES/ext4";else echo 'tmpfs /data';fi ;;
        *) echo fixture ;;
    esac ;;
*) exit 2 ;;
esac
"#,
        );
        let output = root.join("result");
        if ext4 {
            fs::write(bin.join("ext4"), "ext4 /dev/fixture /data").unwrap();
        }
        let result = run(
            &context,
            Options {
                output: output.clone(),
                source: "HEAD".into(),
                image: format!("sha256:{}", "a".repeat(64)),
                rounds: if ext4 { 2 } else { 3 },
                restart_every: if ext4 { 2 } else { 1 },
            },
        );
        if ext4 {
            assert_eq!(result.as_ref().err().map(|e| format!("{e:#}")), None);
            let proof = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(proof["verified"], true);
            assert_eq!(proof["docker"]["cleanup_verified"], true);
            assert_eq!(proof["rounds"][1]["restart_verified"], true);
            assert_eq!(proof["rounds"][1]["remote_ack_counts"], json!([6, 6]));
            assert_eq!(
                proof["final_database_sha256"]["b"],
                sha(&output.join("b.db")).unwrap()
            );
            assert_eq!(fs::read(output.join("b.db")).unwrap(), b"copied\n");
            let names = proof["commands"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["name"].as_str().unwrap())
                .collect::<Vec<_>>();
            for label in [
                "keygen-a",
                "keygen-b",
                "copy-linux-key",
                "copy-mac-cert",
                "copy-linux-database",
                "verify-linux-binary",
            ] {
                assert!(names.contains(&label));
            }
            return;
        }
        assert_eq!(
            result.unwrap_err().to_string(),
            "Linux study data must use ext4"
        );
        let receipt = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(receipt["verified"], false);
        assert_eq!(receipt["docker"]["cleanup_verified"], true);
        assert_eq!(receipt["rounds"], json!([]));
        assert_eq!(receipt["rounds_requested"], 3);
    }
}

// A private command transcript for two rounds, the second interrupted after
// convergence. Preserve command construction and parsing; no child or link.
#[cfg(test)]
use sim::Reply;

#[cfg(test)]
mod sim {
    use super::*;
    use std::cell::RefCell;
    // Each row pairs the two peers' [lesson, increment, goal, limit] commands.
    const EDITS: [[[u64; 4]; 2]; 2] = [
        [[2, 1, 101, 21], [3, 2, 201, 11]],
        [[4, 2, 102, 22], [5, 4, 202, 12]],
    ];
    #[derive(Default)]
    pub(super) struct Tape {
        pub fault: &'static str,
        clock: Duration,
        ports: u16,
        counter: [u64; 2],
        edits: [Vec<usize>; 2],
        pub labels: Vec<String>,
    }
    thread_local! {static TAPE:RefCell<Tape>=RefCell::default();}
    pub(super) struct Endpoint(u16);
    pub(super) fn endpoint(address: &str) -> Result<Endpoint> {
        ensure!(address == "127.0.0.1:0");
        Ok(TAPE.with_borrow_mut(|t| {
            t.ports += 1;
            Endpoint(7000 + t.ports)
        }))
    }
    impl Endpoint {
        pub(super) fn local_addr(&self) -> Result<SocketAddr> {
            Ok(SocketAddr::from(([127, 0, 0, 1], self.0)))
        }
    }
    pub(super) struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            TAPE.take();
        }
    }
    pub(super) fn reset(fault: &'static str) -> Reset {
        TAPE.replace(Tape {
            fault,
            ..Tape::default()
        });
        Reset
    }
    pub(super) fn labels() -> Vec<String> {
        TAPE.with_borrow(|t| t.labels.clone())
    }
    fn fault() -> &'static str {
        TAPE.with_borrow(|t| t.fault)
    }

    #[derive(PartialEq, PartialOrd)]
    pub(super) struct Tick(Duration);
    pub(super) fn clock() -> Tick {
        if fault().is_empty() {
            static START: OnceLock<Instant> = OnceLock::new();
            return Tick(START.get_or_init(Instant::now).elapsed());
        }
        Tick(TAPE.with_borrow(|t| t.clock))
    }
    impl Tick {
        pub(super) fn elapsed(&self) -> Duration {
            clock().0 - self.0
        }
    }
    impl std::ops::Add<Duration> for Tick {
        type Output = Self;
        fn add(self, d: Duration) -> Self {
            Self(self.0 + d)
        }
    }
    pub(super) fn delay(d: Duration) {
        if fault().is_empty() {
            return std::thread::sleep(d);
        }
        TAPE.with_borrow_mut(|t| t.clock += d);
    }

    pub(super) trait Reply {
        fn fixture(
            &mut self,
            args: Vec<OsString>,
            name: &str,
            expected: Option<&str>,
            timeout: f64,
        ) -> Result<String>;
    }
    impl Reply for Campaign<'_> {
        fn fixture(
            &mut self,
            args: Vec<OsString>,
            name: &str,
            expected: Option<&str>,
            timeout: f64,
        ) -> Result<String> {
            if fault().is_empty() {
                return self.command(args, name, expected, timeout);
            }
            ensure!(
                expected.is_none() && timeout > 0. && args[0] == "docker",
                "unrecognized input"
            );
            TAPE.with_borrow_mut(|t| t.labels.push(name.into()));
            let reply = match args[1].to_str().unwrap() {
                "exec" if args[3] == "getent" && fault() == "bad_callback" => {
                    "invalid STREAM host.docker.internal"
                }
                "exec" if args[3] == "getent" => "127.0.0.1 STREAM host.docker.internal",
                "inspect" if fault() == "unverified" => "0",
                "inspect" => "137",
                "run" | "kill" | "rm" => "",
                _ => anyhow::bail!("unexpected controller command"),
            };
            Ok(reply.into())
        }
    }
    pub(super) struct Job {
        // Pre-existing fixtures retain their own private shell transcripts.
        session: Option<crate::interactive::Session>,
        side: usize,
        pushed: bool,
        dirty: bool,
        quit: bool,
        reopened: bool,
    }
    impl Job {
        pub(super) fn start(req: crate::supervise::Request) -> Result<Self> {
            if fault().is_empty() {
                return Ok(Self {
                    session: Some(crate::interactive::Session::start(req)?),
                    side: 0,
                    pushed: false,
                    dirty: false,
                    quit: false,
                    reopened: false,
                });
            }
            let argv = &req.argv;
            ensure!(argv.last().unwrap() == "--no-push", "peer started online");
            let side = usize::from(argv[0] == "docker");
            ensure!(
                argv.iter().any(|arg| arg == ["a", "b"][side]),
                "unknown peer"
            );
            Ok(Self {
                session: None,
                side,
                pushed: false,
                dirty: false,
                quit: false,
                reopened: TAPE.with_borrow(|t| !t.edits[side].is_empty()),
            })
        }
        pub(super) fn line(&mut self) -> Result<String> {
            if let Some(s) = &mut self.session {
                return s.line();
            }
            if fault() == "bad_ready" {
                return Ok("ready not-an-address".to_owned());
            }
            let port = if fault() == "port" {
                7003
            } else {
                7001 + self.side
            };
            Ok(format!("ready 127.0.0.1:{port}"))
        }
        pub(super) fn command(&mut self, text: &str) -> Result<String> {
            if let Some(s) = &mut self.session {
                return s.command(text);
            }
            let i = self.side;
            TAPE.with_borrow_mut(|t| {
                let round = t.edits[i].len();
                let answer = match text {
                    "peer" => {
                        if self.pushed
                            || (self.dirty && t.fault == "early")
                            || t.fault == "busy"
                            || (t.fault == "late-reply"
                                && i == 1
                                && t.clock == Duration::from_millis(200))
                        {
                            t.counter[i] += 1;
                        }
                        let ack: u64 = if t.fault == "stale" {
                            0
                        } else {
                            t.edits[i]
                                .iter()
                                .flat_map(|&j| EDITS[j])
                                .map(|e| e[1])
                                .sum()
                        };
                        format!("peer {} ack {ack}", t.counter[i])
                    }
                    "show" => {
                        // Before push, the last edit on the other side is still private.
                        let rolled_back = self.reopened && t.fault == "rollback";
                        let n = round.saturating_sub(usize::from(rolled_back));
                        if n == 0 {
                            return Ok("state 1 0 [] [] []".to_owned());
                        }
                        let mut lessons = Vec::new();
                        let mut total = 0;
                        for (pos, &j) in t.edits[i][..n].iter().enumerate() {
                            for (side, [lesson, amount, _, _]) in EDITS[j].into_iter().enumerate() {
                                if self.dirty && pos + 1 == n && side != i {
                                    continue;
                                }
                                total += amount;
                                lessons.push(lesson);
                            }
                        }
                        let [_, _, goal, limit] =
                            EDITS[t.edits[i][n - 1]][if self.dirty { i } else { 1 }];
                        let rev = lessons.len() + 1;
                        format!("state {rev} {total} [{goal}] [{limit}] {lessons:?}")
                    }
                    "push on" => {
                        ensure!(
                            self.dirty && !self.pushed && t.edits[0] == t.edits[1],
                            "unexpected push"
                        );
                        self.pushed = true;
                        self.dirty = false;
                        text.into()
                    }
                    "push off" => {
                        self.pushed = false;
                        text.into()
                    }
                    _ => {
                        // A peer validates the edit itself. The controller's event
                        // assertions separately verify which lessons were issued.
                        let edit = EDITS
                            .iter()
                            .position(|pair| {
                                let [lesson, amount, goal, limit] = pair[i];
                                text == format!("edit {lesson} {amount} {goal} {limit}")
                            })
                            .context("unexpected edit")?;
                        ensure!(
                            !self.pushed
                                && !self.dirty
                                && t.edits[i].last().is_none_or(|&old| old < edit),
                            "unexpected edit"
                        );
                        self.dirty = true;
                        t.edits[i].push(edit);
                        format!(
                            "local {}",
                            if t.fault == "revision" {
                                42
                            } else {
                                2 * round + 2
                            }
                        )
                    }
                };
                Ok(answer)
            })
        }
        pub(super) fn idle(side: usize) -> Self {
            Self {
                session: None,
                side,
                pushed: false,
                dirty: false,
                quit: false,
                reopened: false,
            }
        }
        pub(super) fn send(&mut self, text: &str) -> Result<()> {
            if let Some(s) = &mut self.session {
                return s.send(text);
            }
            ensure!(text == "quit", "expected quit");
            self.quit = true;
            Ok(())
        }
        pub(super) fn close(self, kill: bool) -> Result<Report> {
            if let Some(s) = self.session {
                return s.close(kill);
            }
            ensure!(self.quit || kill == (self.side == 0), "wrong termination");
            let code = if self.quit {
                0
            } else if kill {
                -libc::SIGKILL
            } else {
                137
            };
            Ok(Report {
                stopped: kill,
                returncode: Some(code),
                cleanup_verified: fault() != "cleanup",
                failure: (code == 137).then(|| "child exit Some(137)".into()),
                ..Report::default()
            })
        }
    }
}
#[cfg(test)]
mod tests_artifacts {
    use super::*;
    #[test]
    fn an_in_flight_reply_restarts_the_whole_quiet_period() {
        for (fault, expected) in [("ok", 3500), ("late-reply", 3700)] {
            let _active = sim::reset(fault);
            let start = sim::clock();
            let mut peers = [0, 1].map(|i| Peer {
                label: format!("peer-{i}"),
                session: sim::Job::idle(i),
            });
            assert!(paused(&mut peers).is_ok());
            assert_eq!(start.elapsed(), Duration::from_millis(expected));
        }
    }
    fn exercise(fault: &'static str) -> Result<(Result<()>, Value, Vec<Value>)> {
        let _active = sim::reset(fault);
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "study-edits")?;
        let root = temp.path();
        let run = Run::new(root.to_owned());
        let mut c = Campaign::detached(&run, &root.join("proof"), "offline study controller")?;
        c.evidence["rounds"] = json!([]);
        c.evidence["offline_fixture"] = json!(true);
        let t = Topology {
            container: "test",
            volume: "scratch",
            image: "local",
            binary: &root.join("peer"),
            registry: root,
            source: root,
            mac_port: 7001,
            linux_port: 7002,
        };
        let opts = Options {
            output: c.output.clone(),
            source: "test".into(),
            image: "local".into(),
            rounds: 2,
            restart_every: 2,
        };
        let result = t.workload(&mut c, &opts);
        let path = c.output.join("events.jsonl");
        let mut rows = Vec::new();
        if path.exists() {
            for row in fs::read_to_string(path)?.lines() {
                rows.push(serde_json::from_str(row)?);
            }
        }
        c.evidence["labels"] = json!(sim::labels());
        Ok((result, c.evidence, rows))
    }
    #[test]
    fn offline_malformed_addresses_abort_before_the_first_local_edit() -> Result<()> {
        for fault in ["bad_callback", "bad_ready"] {
            let (result, c, rows) = exercise(fault)?;
            assert!(
                result
                    .err()
                    .is_some_and(|e| e.downcast_ref::<std::net::AddrParseError>().is_some())
            );
            assert!(rows.is_empty());
            assert_eq!(c["rounds"], json!([]));
            assert!(c["peer_commands"]["linux-peer-0"].is_null());
        }
        Ok(())
    }
    #[test]
    fn offline_restart_keeps_acknowledged_revisions_and_the_full_lesson_set() -> Result<()> {
        let (result, c, rows) = exercise("ok")?;
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(
            c["labels"],
            json!([
                "callback-0",
                "kill-linux-2",
                "inspect-kill-2",
                "retire-linux-2",
                "restart-linux-2",
                "callback-2"
            ])
        );
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0]["phase"], "local");
        assert_eq!(
            rows[0]["states"],
            json!([[2, 1, [101], [21], [2]], [2, 2, [201], [11], [3]]])
        );
        assert_eq!(rows[1]["remote_ack_counts"], json!([3, 3]));
        assert_eq!(rows[2]["prior_remote_ack_counts"], json!([3, 3]));
        assert_eq!(rows[3]["remote_ack_counts"], json!([6, 6]));
        assert_eq!(rows[3]["phase"], "converged");
        let expected = json!([5, 9, [202], [12], [2, 3, 4, 5]]);
        assert_eq!(rows[3]["states"], json!([expected, expected]));
        assert_eq!(rows[3]["restart_verified"], true);
        assert_eq!(c["rounds"].as_array().unwrap().len(), 2);
        for (name, code) in [
            ("mac-peer-0", -libc::SIGKILL),
            ("linux-peer-0", 137),
            ("mac-peer-2", 0),
            ("linux-peer-2", 0),
        ] {
            assert_eq!(c["peer_exits"][name]["returncode"], code);
            assert_eq!(c["peer_exits"][name]["cleanup_verified"], true);
        }
        Ok(())
    }
    #[test]
    fn offline_restart_rejects_early_ack_stale_or_rolled_back_state_and_bad_retirement()
    -> Result<()> {
        for (fault, message, complete) in [
            ("port", "study peer readiness port mismatch", 0),
            ("revision", "local study commit revision mismatch", 0),
            ("early", "paused peer acknowledged an offline edit", 0),
            ("busy", "outgoing study replies did not quiesce", 0),
            (
                "stale",
                "study convergence and covering replies did not qualify",
                0,
            ),
            ("unverified", "Linux container SIGKILL not observed", 1),
            (
                "cleanup",
                "unexpected peer terminal status in mac-peer-0",
                1,
            ),
            (
                "rollback",
                "acknowledged study state or revision lost on restart",
                1,
            ),
        ] {
            let (result, c, rows) = exercise(fault)?;
            assert_eq!(result.err().map(|e| e.to_string()), Some(message.into()));
            assert_eq!(c["rounds"].as_array().unwrap().len(), complete);
            assert!(!rows.iter().any(|e| e["restart_verified"] == true));
        }
        Ok(())
    }
}

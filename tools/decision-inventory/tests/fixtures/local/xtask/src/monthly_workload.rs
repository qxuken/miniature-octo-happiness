// The synthetic peer never starts a process or connects to a socket. All
// earlier real-command fixtures retain their usual Campaign dispatch.
#[cfg(all(unix, test))]
mod offline_calendar {
    use super::*;
    const PEER: &str = "calendar-transcript";
    impl Campaign<'_> {
        // The archived and prebuilt controller tests prepare the same inert
        // executable. Check the generated prefix before feeding Schedule the
        // same responses as the direct two-peer calendar.
        fn calendar_args(&self, mut args: Vec<OsString>) -> Result<Vec<OsString>> {
            if !self.run.root.join(PEER).is_file() {
                return Ok(args);
            }
            if args.first().is_some_and(|arg| arg == "docker") {
                ensure!(
                    args[1] == "exec"
                        && args[2] == self.evidence["docker"]["container"].as_str().unwrap()
                        && args[3] == "/build/release/monthly-workload"
                        && args[5] == "/data/server.wdb"
                        && args[6] == "0"
                );
                args.drain(..3);
            } else if args[0] != PEER {
                ensure!(
                    args[0] == path(self.run.root.join(PEER))
                        || args[0] == path(self.output.join("build/release/monthly-workload"))
                );
            }
            args[0] = PEER.into();
            Ok(args)
        }
        fn sample(&mut self, label: &str, role: usize) {
            self.evidence["commands"].as_array_mut().unwrap().push(json!({
                "name":label, "supervision":{"elapsed_seconds":0.125, "sampled_peak_rss_kib":32+role}
            }));
        }
        pub(super) fn respond(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            expect: Option<&str>,
            time: f64,
        ) -> Result<String> {
            let args = self.calendar_args(args)?;
            if args.first().is_none_or(|arg| arg != PEER) {
                return self.command(args, label, expect, time);
            }
            ensure!(time > 0. && expect.is_none(), "invalid phase");
            let phase = args[1].to_str().unwrap();
            let role = args[3].to_str().unwrap().parse::<usize>()?;
            let day = args[4].to_str().unwrap().parse::<u64>()?;
            let mut row = json!({"phase":phase,"role":role,"day":day,"elapsed_us":12,"memory_usage":{"peak":41}});
            match phase {
                "day" => {
                    let resumed = matches!(day, 7 | 14 | 21 | 28);
                    row["transaction_us"] = if resumed {
                        json!([19])
                    } else {
                        json!([11, 19])
                    };
                    row["commits"] = json!(if resumed { 1 } else { 3 });
                    row["conflicts"] = json!(u8::from(!resumed));
                    row["retries"] = json!(u8::from(!resumed));
                }
                "verify" => {
                    row["reopen_us"] = json!(22);
                    row["file_bytes"] = json!(4096 * day);
                }
                "backup" => {
                    row["backup_us"] = json!(41);
                    row["restore_us"] = json!(51);
                }
                "sync" | "serve" => {
                    row["commits"] = json!(u8::from(label.contains("-exchange-")));
                }
                "init" | "checkpoint" => {}
                _ => anyhow::bail!("unexpected phase"),
            }
            self.sample(label, role);
            Ok(row.to_string())
        }
        pub(super) fn reply_status(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            code: i32,
            time: f64,
        ) -> Result<String> {
            let args = self.calendar_args(args)?;
            if args.first().is_none_or(|arg| arg != PEER) {
                return self.command_exit(args, label, code, time);
            }
            ensure!(
                args[5] == "interrupt" && code == 70 && time > 0.,
                "wrong interruption"
            );
            self.sample(label, args[3].to_str().unwrap().parse()?);
            Ok(String::new())
        }
        pub(super) fn reply_started<T, R>(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            limits: (Duration, f64),
            wait: bool,
            ready: impl FnOnce(&str) -> Result<R>,
            action: impl FnOnce(&mut Self, R) -> Result<T>,
        ) -> Result<T> {
            let args = self.calendar_args(args)?;
            if args.first().is_none_or(|arg| arg != PEER) {
                return self.ready_process(args, label, limits, wait, ready, action);
            }
            ensure!(wait && args[1] == "serve", "wrong server");
            let client = action(self, ready("READY")?)?;
            let server = self.respond(args, label, None, limits.1)?;
            fs::write(self.output.join(format!("{label}.stdout.log")), server)?;
            Ok(client)
        }
    }
    #[cfg(test)]
    mod tests_local {
        use super::*;
        use crate::serialization_scale::offline_tools::{script, setup};
        use crate::support::Scratch;
        #[test]
        fn empty_and_single_month_samples_have_distinct_summaries() {
            assert_eq!(distribution(std::iter::empty()), Value::Null);
            assert_eq!(
                distribution([42].into_iter()),
                json!({"count":1,"min":42,"median":42,"p95":42,"p99":42,"max":42})
            );
        }

        #[test]
        fn offline_month_binds_a_prebuilt_binary_and_explicit_server() -> Result<()> {
            calendar_run(true, false)
        }
        #[test]
        fn offline_month_binds_archived_sources_without_the_live_budget() -> Result<()> {
            calendar_run(false, false)
        }
        #[cfg(target_os = "macos")]
        #[test]
        fn offline_month_binds_both_builds_and_retires_the_volume_after_copy() -> Result<()> {
            calendar_run(false, true)
        }
        fn calendar_run(prebuilt: bool, remote: bool) -> Result<()> {
            let temp = Scratch::new(&std::env::temp_dir(), "offline-calendar")?;
            let root = temp.path();
            let context = setup(
                root,
                r#"
test "$1" = build
while test "$1" != --target-dir; do shift;done
mkdir -p "$2/release"
cp "$FIXTURES/../calendar-transcript" "$2/release/monthly-workload"
"#,
            );
            for file in FILES {
                let source = root.join(file);
                fs::create_dir_all(source.parent().unwrap())?;
                fs::write(source, file)?;
            }
            let binary = root.join(PEER);
            fs::write(&binary, "inert calendar peer")?;
            script(
                &root.join("transcripts/docker"),
                r#"
case "$1" in
  image) printf 'sha256:%064d\n' 1 ;;
  volume|rm|ps) exit 0 ;;
  run) test "$2" = --pull=never ;;
  port) echo 127.0.0.1:18400 ;;
  cp) mkdir "$3";echo completed > "$3/server.log" ;;
  exec)
    if test "$2" = --workdir;then test "$3" = /source;exit 0;fi
    case "$3" in
      uname|rustc) echo fixture ;;
      findmnt) echo 'private ext4 rw' ;;
      sha256sum) printf '%064d  %s\n' 2 "$4" ;;
      *) exit 2 ;;
    esac ;;
  *) exit 3 ;;
esac
"#,
            );
            let directory = root.join("calendar");
            let opts = Options {
                directory: directory.clone(),
                binary: prebuilt.then_some(binary.clone()),
                source: None,
                image: remote.then(|| "fixture".to_owned()),
                live_budget: false,
                engine_source: "fixture".into(),
                server_command: prebuilt.then(|| json!([PEER]).to_string()),
                server_db: prebuilt.then(|| "private-server.wdb".to_owned()),
                server_listen: None,
                server_address: None,
                client_listen: None,
                client_address: None,
            };
            let result = run(&context, opts);
            assert!(result.is_ok(), "{result:#?}");
            let report = delivery::read_json(&directory.join("evidence.json"))?;
            let summary = delivery::read_json(&directory.join("summary.json"))?;
            assert_eq!(report["verified"], true);
            assert_eq!(
                report["summary_sha256"],
                sha(&directory.join("summary.json"))?
            );
            assert_eq!(summary["local_binary_sha256"], sha(&binary)?);
            assert_eq!(summary["latency_us"]["verify"]["count"], 60);
            assert_eq!(summary["latency_us"]["serve"]["count"], 120);
            if prebuilt {
                assert_eq!(summary["commands"][0], json!([OsString::from(PEER)]));
                assert_eq!(summary["paths"][0], "private-server.wdb");
                assert_eq!(summary["declared_engine_source"], "fixture");
            } else {
                assert_eq!(summary["declared_engine_source"], report["engine_revision"]);
                assert_eq!(report["driver_features"], json!([]));
            }
            if remote {
                assert_eq!(summary["addresses"][0], "127.0.0.1:18400");
                assert_eq!(report["docker"]["cleanup_verified"], true);
                assert_eq!(
                    fs::read(directory.join("linux-data/server.log"))?,
                    b"completed\n"
                );
            }
            Ok(())
        }

        #[test]
        fn replay_calendar_checks_every_daily_pair_and_receipt_resume() -> Result<()> {
            let temp = Scratch::new(&std::env::temp_dir(), "month-calendar")?;
            let root = temp.path();
            let context = Run::new(root.into());
            let binary = root.join(PEER);
            fs::write(&binary, "inert")?;
            let mut c = Campaign::detached(&context, &root.join("calendar"), "offline fixture")?;
            let peers = [0, 1].map(|role| Peer {
                prefix: vec![PEER.into()],
                database: root.join(format!("db-{role}")),
                listen: format!("listen-{role}"),
                address: format!("addr-{role}"),
            });
            let result = workload(&mut c, peers, "offline", &binary);
            assert!(result.is_ok(), "{result:?}");
            let summary = delivery::read_json(&c.output.join("summary.json"))?;
            assert_eq!(
                summary["successful_transaction_us"],
                json!({"count":112,"min":11,"median":19,"max":19,"p95":19,"p99":19})
            );
            assert_eq!(summary["sampled_child_max_rss_bytes"], 33 * 1024);
            assert_eq!(summary["file_bytes_by_day"].as_array().unwrap().len(), 60);
            assert_eq!(
                summary["core_memory_by_phase"].as_array().unwrap().len(),
                424
            );
            for (phase, count) in [
                ("day", 60),
                ("serve", 120),
                ("sync", 120),
                ("checkpoint", 60),
                ("verify", 60),
                ("backup", 2),
            ] {
                assert_eq!(summary["latency_us"][phase]["count"], count);
            }
            let log = fs::read_to_string(c.output.join("events.jsonl"))?;
            let mut rows = log
                .lines()
                .map(|line| delivery::json(line.as_bytes()).unwrap());
            for day in 0..=30 {
                let mut expect = |role: usize, phase: &str| {
                    let actual = rows.next().unwrap();
                    assert_eq!(actual["phase"], phase);
                    assert_eq!(actual["role"], role);
                    assert_eq!(actual["day"], day);
                    assert_eq!(actual["process_wall_ms"], 125.);
                };
                if day == 0 {
                    expect(0, "init");
                    expect(1, "init");
                    continue;
                }
                for role in [0, 1] {
                    if matches!(day, 7 | 14 | 21 | 28) {
                        expect(role, "interrupted-after-receipt");
                    }
                    expect(role, "day");
                }
                for _ in 0..2 {
                    expect(0, "sync");
                    expect(1, "serve");
                    expect(1, "sync");
                    expect(0, "serve");
                }
                for role in [0, 1] {
                    expect(role, "checkpoint");
                    expect(role, "verify");
                }
            }
            for role in [0, 1] {
                let last = rows.next().unwrap();
                assert_eq!(last["phase"], "backup");
                assert_eq!(last["role"], role);
            }
            assert!(rows.next().is_none());
            assert_eq!(
                fs::read_to_string(c.output.join("events.csv"))?
                    .lines()
                    .count(),
                433
            );
            assert!(!c.sample_rss);
            Ok(())
        }
    }
}

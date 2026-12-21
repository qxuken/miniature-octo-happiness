// The synthetic peer never starts a process or connects to a socket. All
// earlier real-command fixtures retain their usual Campaign dispatch.
#[cfg(all(unix, test))]
mod offline_calendar {
    use super::*;
    const PEER: &str = "calendar-transcript";
    impl Campaign<'_> {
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
        use crate::support::Scratch;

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

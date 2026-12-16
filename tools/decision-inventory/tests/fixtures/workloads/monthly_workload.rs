#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    #[test]
    fn schedule_keeps_each_roles_measurement_and_rejects_stale_commands() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "monthly-phase").unwrap();
        let run = Run::new(temp.path().to_owned());
        let mut c = Campaign::detached(&run, &temp.path().join("output"), "fixture").unwrap();
        c.sample_rss = true;
        assert!(command_sample(&c, "none").is_err());
        let script = temp.path().join("row");
        fs::write(
            &script,
            r#"printf '{"phase":"%s","role":%s,"day":%s,"elapsed_us":42}\n' "$1" "$3" "$4""#,
        )
        .unwrap();
        let peer = Peer {
            prefix: vec!["/bin/sh".into(), path(&script)],
            database: c.output.join("unused"),
            listen: String::new(),
            address: String::new(),
        };
        let file = c.output.join("events.jsonl");
        let mut schedule = Schedule {
            peers: [peer.clone(), peer],
            deadline: Instant::now() + Duration::from_secs(10),
            events: BufWriter::new(File::create(&file).unwrap()),
            rows: vec![],
            sampled_rss: 0,
        };
        for (role, day, label) in [(0, 7, "role-zero"), (1, 30, "role-one")] {
            let result = schedule.phase(&mut c, role, day, "checkpoint", &[], label);
            assert!(result.is_ok(), "{result:?}");
            let value = result.unwrap();
            assert_eq!(value["elapsed_us"], 42);
            assert_eq!(value["role"], role);
            assert_eq!(value["day"], day);
            assert!(command_sample(&c, label).is_ok());
            assert!(command_sample(&c, "stale").is_err());
        }
        assert_eq!(fs::read_to_string(file).unwrap().lines().count(), 2);
        for field in ["elapsed_seconds", "sampled_peak_rss_kib"] {
            let saved = c.evidence["commands"][1]["supervision"][field].take();
            assert!(command_sample(&c, "role-one").is_err());
            c.evidence["commands"][1]["supervision"][field] = saved;
        }
        schedule.deadline = Instant::now();
        assert!(
            schedule
                .phase(&mut c, 0, 8, "checkpoint", &[], "late")
                .is_err()
        );
        assert_eq!(schedule.rows.len(), 2);
        assert_eq!(c.evidence["commands"].as_array().unwrap().len(), 2);
    }
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn incomplete_first_day_cannot_publish_a_month_for_either_driver() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "month-drivers").unwrap();
        let root = tmp.path();
        let context = setup(
            root,
            r#"
test "$1" = build
while test "$1" != --target-dir;do shift; done
mkdir -p "$2/release"
cp "$FIXTURES/month" "$2/release/monthly-workload"
"#,
        );
        for file in FILES {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, file).unwrap();
        }
        let driver = root.join("transcripts/month");
        script(
            &driver,
            r#"printf '{"phase":"%s","role":%s,"day":%s,"elapsed_us":9}\n' "$1" "$3" "$4"
exec /bin/sleep 0.15"#,
        );
        for (name, binary) in [("prebuilt", Some(driver.clone())), ("archived", None)] {
            let directory = root.join(name);
            let result = run(
                &context,
                Options {
                    directory: directory.clone(),
                    binary,
                    source: None,
                    image: None,
                    live_budget: true,
                    engine_source: "offline".into(),
                    server_command: None,
                    server_db: None,
                    server_listen: None,
                    server_address: None,
                    client_listen: None,
                    client_address: None,
                },
            );
            assert_eq!(
                result.unwrap_err().to_string(),
                "stale driver transaction samples"
            );
            let proof = delivery::read_json(&directory.join("evidence.json")).unwrap();
            assert_eq!(proof["verified"], false);
            assert_eq!(proof["driver_overlay"].as_object().unwrap().len(), 3);
            assert_eq!(
                proof["workload_inputs"]["local_binary_sha256"],
                sha(&driver).unwrap()
            );
            assert_eq!(
                fs::read_to_string(directory.join("events.jsonl"))
                    .unwrap()
                    .lines()
                    .count(),
                2
            );
            if name == "archived" {
                assert_eq!(
                    proof["driver_features"],
                    json!(["--features", "live-budget"])
                );
            }
        }
    }
}

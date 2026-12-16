#[cfg(test)]
mod tests_workloads {
    use super::*;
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

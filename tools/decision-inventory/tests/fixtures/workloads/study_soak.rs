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
keygen) mkdir "$2" ;;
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
volume|ps|rm|run|cp) exit 0 ;;
exec)
    case "$3" in
        sha256sum) echo '123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0  /data/build/release/study-peer' ;;
        findmnt) echo 'tmpfs /data' ;;
        *) echo fixture ;;
    esac ;;
*) exit 2 ;;
esac
"#,
        );
        let output = root.join("result");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                source: "HEAD".into(),
                image: format!("sha256:{}", "a".repeat(64)),
                rounds: 3,
                restart_every: 1,
            },
        );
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

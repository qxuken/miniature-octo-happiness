#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    const STREAM: &str = "11111111111111111111111111111111";
    const ID: &str = "22222222222222222222222222222222";

    fn options(root: &Path) -> Options {
        Options {
            binary: root.join("client"),
            source: root.join("source"),
            stream: STREAM.into(),
            peer: "offline".into(),
            credentials: root.join("unused"),
            pin: root.join("unused"),
            ship: None,
            poll: true,
            capture: None,
            previous: None,
            save: None,
            attempts: 1,
            timeout: 10.,
            samples: None,
            interval_ms: None,
        }
    }

    #[test]
    fn saved_observation_replays_the_durable_receipt_and_preserves_failures() {
        let tmp = Scratch::new(&std::env::temp_dir(), "saved-progress").unwrap();
        let root = tmp.path();
        let first = root.join("first.json");
        let second = root.join("second.json");
        let failed = root.join("failed.json");
        let mut args = options(root);
        let launcher =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/replica-progress.sh");
        symlink(launcher, &args.binary).unwrap();
        let body = args.binary.with_added_extension("body");
        let script = |revision, digit: &str| {
            fs::write(&body,format!(r#"
case "$1" in
describe)
    printf '%s\n' 'local verified_revision=7 stream={STREAM} file_identity={ID}' 'weekend-replicate follower-init EMPTY_DIR {STREAM} {ID}' ;;
poll)
    printf '%s\n' 'local verified_revision=7' 'follower durable_revision={revision} stream={STREAM} digest={}' ;;
*) exit 1;;
esac
"#,digit.repeat(64))).unwrap()
        };
        script(4, "a");
        args.save = Some(first.clone());
        run(args).unwrap();
        let initial = prior_record(&first).unwrap();
        assert_eq!(initial.local.revision, Some(7));
        assert_eq!(initial.follower.revision, Some(4));
        assert_eq!(initial.follower.state, State::Durable);
        assert_eq!(initial.relation, Relation::NoCapture);
        assert_eq!(
            fs::metadata(&first).unwrap().permissions().mode() & 0o077,
            0
        );
        let frozen = fs::read(&first).unwrap();
        assert!(save(&first, b"bad").is_err());
        assert_eq!(fs::read(&first).unwrap(), frozen);

        let mut later = options(root);
        later.previous = Some(first.clone());
        later.save = Some(second.clone());
        script(6, "b");
        run(later).unwrap();
        let updated = prior_record(&second).unwrap();
        assert_eq!(updated.prior.state, PriorState::Superseded);
        assert_eq!(
            updated.prior.observed_at.as_ref(),
            Some(&initial.observed_at)
        );
        assert_eq!(updated.follower.revision, Some(6));
        let mut bad = options(root);
        bad.previous = Some(second.clone());
        bad.save = Some(failed.clone());
        script(6, "c");
        let error = run(bad).unwrap_err();
        assert!(error.to_string().contains("digest_conflict"), "{error}");
        let rejected: Record = serde_json::from_slice(&fs::read(failed).unwrap()).unwrap();
        assert_eq!(rejected.error, Some(Rejection::DigestConflict));
        assert_eq!(rejected.prior.state, PriorState::Rejected);
        assert_eq!(
            prior_record(&second).unwrap().follower.digest,
            Some("b".repeat(64))
        );
        assert_eq!(fs::read(first).unwrap(), frozen);
    }
    #[test]
    fn transport_failure_does_not_reuse_a_prior_as_a_current_observation() {
        let tmp = Scratch::new(&std::env::temp_dir(), "prior-failure").unwrap();
        let root = tmp.path();
        let mut opts = options(root);
        opts.save = Some(root.join("observation"));
        assert!(run(opts).is_err());
        let record: Record =
            serde_json::from_slice(&fs::read(root.join("observation")).unwrap()).unwrap();
        assert_eq!(record.error, Some(Rejection::CliFailure));
        assert_eq!(record.local.state, State::Unknown);
        assert_eq!(record.follower, Progress::empty(State::Unavailable));
        assert_eq!(record.capture, Progress::empty(State::None));
        let mut malformed = options(root);
        malformed.binary = "/bin/sh".into();
        malformed.previous = Some(root.join("broken"));
        fs::write(root.join("broken"), b"{}").unwrap();
        let prior = observe(&malformed).unwrap();
        assert_eq!(prior.error, Some(Rejection::PriorInvalid));
        assert_eq!(prior.prior.state, PriorState::Rejected);
        assert_eq!(prior.follower.revision, None);
    }

    #[test]
    fn prior_payload_must_match_the_enrollment_state_and_individual_limits() {
        let mut accepted = Record::new(STREAM, Action::Ship).unwrap();
        accepted.enrollment.file_identity = Some(ID.into());
        accepted.cli_sha256 = Some("a".repeat(64));
        accepted.local = Local {
            state: State::Verified,
            revision: Some(8),
        };
        accepted.capture = Progress::observed(State::Verified, 7, "b".repeat(64));
        accepted.follower = Progress::observed(State::Durable, 7, "b".repeat(64));
        accepted.relation = Relation::ExactCapture;
        assert!(accepted.valid());
        let bytes = serde_json::to_value(&accepted).unwrap();
        for (field, bad) in [
            ("/schema", serde_json::json!("unknown")),
            ("/version", serde_json::json!(2)),
            ("/observed_at", serde_json::json!("tomorrow")),
            ("/cli_sha256", serde_json::json!("z".repeat(64))),
            ("/cli_sha256", serde_json::Value::Null),
            ("/enrollment/stream", serde_json::json!("0".repeat(32))),
            ("/enrollment/file_identity", serde_json::json!("x")),
            ("/enrollment/file_identity", serde_json::Value::Null),
            ("/local/state", serde_json::json!("unknown")),
            ("/local/state", serde_json::json!("durable")),
            ("/local/revision", serde_json::Value::Null),
            ("/local/revision", serde_json::json!(6)),
            ("/capture/state", serde_json::json!("durable")),
            ("/capture/revision", serde_json::Value::Null),
            ("/capture/digest", serde_json::json!("b".repeat(63))),
            ("/follower/state", serde_json::json!("verified")),
            ("/follower/digest", serde_json::Value::Null),
            ("/prior/observed_at", serde_json::json!("never")),
            ("/relation", serde_json::json!("unknown")),
        ] {
            let mut changed = bytes.clone();
            *changed.pointer_mut(field).unwrap() = bad;
            let candidate: Record = serde_json::from_value(changed).unwrap();
            assert!(!candidate.valid(), "{field}");
        }
        for (revision, expected) in [
            (6, Relation::BehindCapture),
            (7, Relation::ExactCapture),
            (8, Relation::NewerThanCapture),
        ] {
            let mut current = accepted.clone();
            current.follower.revision = Some(revision);
            assert_eq!(current.relation(), expected);
            current.relation = expected;
            assert!(current.valid());
            match revision {
                6 => assert_eq!(
                    current.reconcile(Some(&accepted)),
                    Err(Rejection::FollowerRegression)
                ),
                7 | 8 => {
                    assert!(current.reconcile(Some(&accepted)).is_ok());
                    assert_eq!(
                        current.prior.state,
                        if revision == 7 {
                            PriorState::Consistent
                        } else {
                            PriorState::Superseded
                        }
                    );
                }
                _ => unreachable!(),
            }
        }
        let mut conflict = accepted.clone();
        conflict.follower.digest = Some("c".repeat(64));
        assert_eq!(conflict.reconcile(None), Err(Rejection::DigestConflict));
        assert_eq!(conflict.relation, Relation::DigestConflict);
        assert!(!conflict.valid());
        conflict.error = Some(Rejection::DigestConflict);
        assert!(conflict.valid());
        for (capture, follower, error) in [
            (9, 7, Rejection::LocalRollback),
            (7, 9, Rejection::FollowerRegression),
        ] {
            let mut ahead = accepted.clone();
            ahead.capture.revision = Some(capture);
            ahead.follower.revision = Some(follower);
            ahead.relation = ahead.relation();
            assert!(!ahead.valid());
            assert_eq!(ahead.reconcile(None), Err(error));
        }
    }

    #[test]
    fn local_and_remote_revision_fields_require_the_same_canonical_decimal() {
        let digest = "a".repeat(64);
        for (raw, expected) in [
            ("0", Some(0)),
            ("7", Some(7)),
            ("18446744073709551615", Some(u64::MAX)),
            ("18446744073709551616", None),
            ("100000000000000000000", None),
            ("", None),
            ("00", None),
            ("09", None),
            ("-1", None),
            ("a", None),
        ] {
            let local = format!("local {raw} stream={STREAM} file_identity={ID}");
            let remote = format!("follower durable_revision={raw} stream={STREAM} digest={digest}");
            let result = expected.ok_or(Rejection::ParseError);
            assert_eq!(revision(raw), result);
            assert_eq!(
                local_identity(&local, "local "),
                result.map(|n| (n, STREAM, ID))
            );
            assert_eq!(
                follower_receipt(&remote, STREAM),
                result.map(|n| Progress::observed(State::Durable, n, digest.clone()))
            );
        }
        for (stream, hash, reason) in [
            ("a", digest.as_str(), Rejection::ParseError),
            (STREAM, "00", Rejection::ParseError),
            (ID, digest.as_str(), Rejection::IdentityMismatch),
        ] {
            let value = format!("follower durable_revision=1 stream={stream} digest={hash}");
            assert_eq!(follower_receipt(&value, STREAM), Err(reason));
        }
        assert_eq!(
            follower_receipt("follower empty", STREAM),
            Ok(Progress::empty(State::Empty))
        );
    }
}

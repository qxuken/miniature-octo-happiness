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
}

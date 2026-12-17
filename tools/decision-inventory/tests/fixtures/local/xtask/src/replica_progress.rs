#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn utc_boundaries_do_not_admit_an_invalid_month_day_or_time() {
        for (year, month, max) in [
            (2023, 2, 28),
            (2024, 2, 29),
            (1900, 2, 28),
            (2000, 2, 29),
            (2024, 4, 30),
            (2024, 12, 31),
        ] {
            for day in [0, 1, max, max + 1] {
                let sample = format!("{year}-{month:02}-{day:02}T23:59:59.999999Z");
                assert_eq!(
                    valid_timestamp(&sample),
                    (1..=max).contains(&day),
                    "{sample}"
                );
            }
        }
        for sample in [
            "2024-00-01T00:00:00.000000Z",
            "2024-13-01T00:00:00.000000Z",
            "2024-01-01T24:00:00.000000Z",
            "2024-01-01T01:60:00.000000Z",
            "2024-01-01T01:00:60.000000Z",
            "2024-02-2XT01:00:00.000000Z",
            "0000-01-01T01:00:00.000000Z",
        ] {
            assert!(!valid_timestamp(sample), "{sample}");
        }
    }

    #[test]
    fn local_identity_and_follower_ack_have_independent_formats_and_stream_checks() {
        let stream = "12".repeat(16);
        let other = "34".repeat(16);
        let digest = "56".repeat(32);
        let prefix = "local revision=";
        let local = format!("{prefix}13 stream={stream} file_identity={other}");
        let ack = format!("follower durable_revision=12 stream={stream} digest={digest}");
        assert_eq!(
            local_identity(&local, prefix),
            Ok((13, stream.as_str(), other.as_str()))
        );
        assert_eq!(
            follower_receipt(&ack, &stream),
            Ok(Progress::observed(State::Durable, 12, digest.clone()))
        );
        assert_eq!(
            follower_receipt(&ack, &other),
            Err(Rejection::IdentityMismatch)
        );
        assert_eq!(
            follower_receipt("follower empty", &other),
            Ok(Progress::empty(State::Empty))
        );
        for malformed in [
            ack.clone(),
            local.replace(" stream=", " "),
            local.replace(" file_identity=", " "),
            local.replace("13 ", "013 "),
            local.replace(&stream, "z"),
            local.replace(&other, "z"),
        ] {
            assert_eq!(
                local_identity(&malformed, prefix),
                Err(Rejection::ParseError),
                "{malformed}"
            );
        }
        for malformed in [
            local,
            ack.replace(" stream=", " "),
            ack.replace(" digest=", " "),
            ack.replace("12 ", "012 "),
            ack.replace(&stream, "z"),
            ack.replace(&digest, "z"),
        ] {
            assert_eq!(
                follower_receipt(&malformed, &stream),
                Err(Rejection::ParseError),
                "{malformed}"
            );
        }
    }

    #[test]
    fn only_consistent_or_newer_receipts_can_supersede_durable_history() {
        let mut prior = Record::new(&"12".repeat(16), Action::Poll).unwrap();
        prior.local = Local {
            state: State::Verified,
            revision: Some(7),
        };
        prior.enrollment.file_identity = Some("34".repeat(16));
        prior.cli_sha256 = Some("56".repeat(32));
        prior.capture = Progress::observed(State::Verified, 5, "ab".repeat(32));
        prior.follower = Progress::observed(State::Durable, 5, "ab".repeat(32));
        assert_eq!(prior.reconcile(None), Ok(()));
        assert!(prior.valid());
        for (r, state, relation, error) in [
            (5, PriorState::Consistent, Relation::ExactCapture, None),
            (6, PriorState::Superseded, Relation::NewerThanCapture, None),
            (
                4,
                PriorState::Rejected,
                Relation::BehindCapture,
                Some(Rejection::FollowerRegression),
            ),
        ] {
            let mut next = prior.clone();
            next.follower.revision = Some(r);
            assert_eq!(next.reconcile(Some(&prior)).err(), error);
            assert_eq!(next.prior.state, state);
            assert_eq!(next.relation, relation);
            assert_eq!(next.prior.observed_at.as_ref(), Some(&prior.observed_at));
        }
        let mut next = prior.clone();
        next.capture = Progress::empty(State::None);
        next.follower.digest = Some("cd".repeat(32));
        assert_eq!(next.reconcile(Some(&prior)), Err(Rejection::DigestConflict));
        assert_eq!(next.prior.state, PriorState::Rejected);
        assert_eq!(next.relation, Relation::NoCapture);
        for (local, capture, follower, error) in [
            (7, 8, 5, Rejection::LocalRollback),
            (7, 5, 8, Rejection::FollowerRegression),
            (4, 4, 4, Rejection::LocalRollback),
        ] {
            let mut next = prior.clone();
            next.local.revision = Some(local);
            next.capture.revision = Some(capture);
            next.follower.revision = Some(follower);
            assert_eq!(next.reconcile(Some(&prior)), Err(error));
        }
    }

    #[test]
    fn capture_hash_requires_a_regular_file_within_the_byte_limit_and_deadline() {
        let dir = crate::support::Scratch::new(&std::env::temp_dir(), "digest-probe").unwrap();
        let path = dir.path().join("file");
        let invalid = Rejection::CaptureInvalid;
        let end = Instant::now() + std::time::Duration::from_secs(10);
        assert_eq!(digest_file(&path, 3, end, invalid), Err(invalid));
        fs::write(&path, b"abc").unwrap();
        assert_eq!(
            digest_file(&path, 3, end, invalid),
            Ok("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into())
        );
        assert_eq!(digest_file(&path, 2, end, invalid), Err(invalid));
        assert_eq!(
            digest_file(&path, 3, Instant::now(), invalid),
            Err(Rejection::Timeout)
        );
    }
}

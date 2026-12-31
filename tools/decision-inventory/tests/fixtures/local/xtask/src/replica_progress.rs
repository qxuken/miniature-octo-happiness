#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn month_lengths_and_invalid_months_are_distinct() {
        for (month, day, valid) in [
            (2, 30, false),
            (4, 31, false),
            (1, 31, true),
            (13, 1, false),
        ] {
            assert_eq!(
                valid_timestamp(&format!("2026-{month:02}-{day:02}T00:00:00.000000Z")),
                valid
            );
        }
    }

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
            "2024-02-29T01:00:00.000000z",
            "2024-02-29 01:00:00.000000Z",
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

    #[test]
    fn historical_availability_is_distinct_from_a_fresh_receipt() {
        let mut prior = Record::new(&"12".repeat(16), Action::Poll).unwrap();
        prior.local = Local {
            state: State::Verified,
            revision: Some(7),
        };
        prior.cli_sha256 = Some("34".repeat(32));
        prior.enrollment.file_identity = Some("56".repeat(16));
        prior.follower = Progress::empty(State::Empty);
        assert!(prior.valid());
        let mut fresh = prior.clone();
        fresh.follower = Progress::observed(State::Durable, 6, "78".repeat(32));
        assert_eq!(fresh.reconcile(Some(&prior)), Ok(()));
        assert_eq!(fresh.prior.state, PriorState::HistoricalOnly);
        assert_eq!(fresh.relation, Relation::NoCapture);
        assert!(fresh.valid());
        let mut next = fresh.clone();
        next.follower = Progress::empty(State::Unavailable);
        assert_eq!(next.reconcile(Some(&fresh)), Ok(()));
        assert_eq!(next.prior.state, PriorState::HistoricalOnly);
        assert!(!next.valid());
        next.error = Some(Rejection::Timeout);
        assert!(next.valid());
        next.follower = Progress::empty(State::Empty);
        assert_eq!(
            next.reconcile(Some(&fresh)),
            Err(Rejection::FollowerRegression)
        );
        assert_eq!(next.prior.state, PriorState::Rejected);
    }

    #[test]
    fn rejected_records_cannot_smuggle_a_payload_without_an_identity() {
        let mut empty = Record::new(&"12".repeat(16), Action::Poll).unwrap();
        empty.error = Some(Rejection::CliFailure);
        assert!(empty.valid());
        let digest = "aa".repeat(32);
        let mut record = empty.clone();
        record.capture.digest = Some(digest.clone());
        assert!(!record.valid());
        record.capture.digest = None;
        record.capture.revision = Some(5);
        assert!(!record.valid());
        record.capture = Progress::observed(State::Verified, 5, digest.clone());
        assert!(!record.valid());
        record.enrollment.file_identity = Some("34".repeat(16));
        assert!(record.valid());

        let mut durable = empty;
        durable.follower = Progress::observed(State::Durable, 5, digest);
        assert!(!durable.valid());
        durable.enrollment.file_identity = Some("34".repeat(16));
        assert!(durable.valid());
        durable.relation = Relation::ExactCapture;
        assert!(!durable.valid());
        durable.relation = Relation::Unknown;
        durable.local = Local {
            state: State::Verified,
            revision: Some(8),
        };
        durable.cli_sha256 = Some("aa".repeat(32));
        durable.error = None;
        assert!(!durable.valid());
        durable.relation = Relation::NoCapture;
        assert!(durable.valid());
    }

    #[test]
    fn rejected_local_state_must_agree_with_its_revision() {
        let mut record = Record::new(&"12".repeat(16), Action::Poll).unwrap();
        record.error = Some(Rejection::CliFailure);
        record.enrollment.file_identity = Some("34".repeat(16));
        for (state, revision, valid) in [
            (State::Unknown, None, true),
            (State::Unknown, Some(0), false),
            (State::Verified, Some(0), true),
            (State::Verified, None, false),
            (State::Unavailable, Some(0), false),
            (State::Error, None, false),
        ] {
            record.local = Local { state, revision };
            assert_eq!(record.valid(), valid);
        }
    }

    #[test]
    fn accepted_receipts_need_verified_local_state_and_file_even_without_revisions() {
        let mut record = Record::new(&"12".repeat(16), Action::Poll).unwrap();
        record.follower = Progress::empty(State::Empty);
        record.cli_sha256 = Some("56".repeat(32));
        assert!(!record.valid());
        record.enrollment.file_identity = Some("34".repeat(16));
        assert!(!record.valid());
        record.local = Local {
            state: State::Verified,
            revision: Some(0),
        };
        assert!(record.valid());
        for state in [State::Unknown, State::Error, State::Unavailable] {
            record.follower = Progress::empty(state);
            assert!(!record.valid());
        }
    }
}

// Interleave a single filesystem change with the real file reads in the
// same thread. Opening, hashing, both stat calls and reopening stay intact.
#[cfg(all(test, unix))]
use changing_file::{Poll, post_read};
#[cfg(all(test, unix))]
mod changing_file {
    use super::*;
    use std::cell::RefCell;
    #[derive(Clone, Copy)]
    enum Change {
        Grow,
        EarlyEof,
        AfterEof,
        Replace,
    }
    thread_local! {
        static STEP:RefCell<Option<(PathBuf,Change,usize)>>=const{RefCell::new(None)};
    }
    fn fixed_time() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000)
    }
    pub(super) fn post_read(file: &File) -> Result<FileSignature> {
        let captured = file_signature(file)?;
        // Restore the bytes and timestamp *after* the second stat. With no
        // permanent change, only the in-flight handle check can reject this row.
        STEP.with_borrow(|slot| -> io::Result<()> {
            if let Some((path, Change::AfterEof, _)) = slot {
                let handle = OpenOptions::new().write(true).open(path)?;
                handle.set_len(3)?;
                handle.set_modified(fixed_time())?;
            }
            Ok(())
        })?;
        Ok(captured)
    }
    pub(super) trait Poll {
        fn poll(&mut self, dst: &mut [u8]) -> io::Result<usize>;
    }
    impl Poll for File {
        fn poll(&mut self, dst: &mut [u8]) -> io::Result<usize> {
            STEP.with_borrow_mut(|slot| {
                let Some((path, change, calls)) = slot else {
                    return self.read(dst);
                };
                *calls += 1;
                if *calls == 1 {
                    match change {
                        Change::Grow => OpenOptions::new()
                            .append(true)
                            .open(&*path)?
                            .write_all(b"d")?,
                        Change::EarlyEof => return Ok(0),
                        _ => {}
                    }
                }
                let count = self.read(dst)?;
                if count == 0 {
                    match change {
                        Change::AfterEof => OpenOptions::new()
                            .append(true)
                            .open(&*path)?
                            .write_all(b"d")?,
                        Change::Replace => {
                            fs::rename(&*path, path.with_extension("old"))?;
                            fs::write(&*path, b"abc")?;
                        }
                        _ => {}
                    }
                }
                Ok(count)
            })
        }
    }
    mod tests_local {
        use super::*;
        #[test]
        fn digest_rejects_growth_early_eof_changed_handle_and_replaced_path() {
            let root = Scratch::new(&std::env::temp_dir(), "changing-file").unwrap();
            let path = root.path().join("payload");
            let deadline = Instant::now() + Duration::from_secs(10);
            let invalid = Rejection::CaptureInvalid;
            for (change, calls, bytes) in [
                (Change::Grow, 1, "abcd"),
                (Change::EarlyEof, 1, "abc"),
                (Change::AfterEof, 2, "abc"),
                (Change::Replace, 2, "abc"),
            ] {
                fs::write(&path, "abc").unwrap();
                OpenOptions::new()
                    .write(true)
                    .open(&path)
                    .unwrap()
                    .set_modified(fixed_time())
                    .unwrap();
                let before = file_signature(&File::open(&path).unwrap()).unwrap();
                STEP.set(Some((path.clone(), change, 0)));
                let result = digest_file(&path, 4, deadline, invalid);
                let (_, _, observed) = STEP.take().unwrap();
                assert_eq!(result, Err(invalid));
                assert_eq!(observed, calls);
                assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
                let reopened = file_signature(&File::open(&path).unwrap()).unwrap();
                assert_eq!(
                    before == reopened,
                    matches!(change, Change::EarlyEof | Change::AfterEof)
                );
            }
            assert_eq!(fs::read(path.with_extension("old")).unwrap(), b"abc");
        }
    }
}

#[cfg(all(test, unix))]
use transcript::pause;

#[cfg(all(test, unix))]
mod transcript {
    use super::*;
    use crate::supervise::Report;
    use std::{cell::RefCell, collections::VecDeque};

    // Only the disposable observer redirects its supervisor call here.
    // A script that runs out of replies is a failure, never a real command.
    type Reply = (Report, String);
    thread_local! {
        static REPLIES: RefCell<Option<VecDeque<Reply>>> = const { RefCell::new(None) };
    }

    thread_local! {
        static WAITS:RefCell<Option<Vec<Duration>>> = const { RefCell::new(None) };
    }
    pub(super) fn pause(interval: Duration) {
        WAITS.with_borrow_mut(|waits| match waits {
            Some(waits) => waits.push(interval),
            None => std::thread::sleep(interval),
        })
    }

    pub(super) fn go(request: &Request) -> Result<Report> {
        REPLIES.with(|cell| {
            let mut pending = cell.borrow_mut();
            let Some(queue) = pending.as_mut() else {
                return supervise::run(request);
            };
            if request.argv.get(1).is_some_and(|s| s == "ship") {
                assert_eq!(request.argv[request.argv.len() - 2..], ["--attempts", "1"]);
            }
            let (report, text) = queue.pop_front().context("unexpected observer request")?;
            fs::write(&request.stdout, text)?;
            Ok(report)
        })
    }

    fn scripted<T>(replies: impl IntoIterator<Item = Reply>, f: impl FnOnce() -> T) -> T {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                REPLIES.take();
            }
        }
        let _reset = Reset;
        REPLIES.set(Some(replies.into_iter().collect()));
        f()
    }

    mod tests_local {
        use super::*;
        const STREAM: &str = "11111111111111111111111111111111";
        const ID: &str = "22222222222222222222222222222222";
        const OTHER: &str = "33333333333333333333333333333333";
        const DIGEST: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

        fn options(root: &Path) -> Options {
            let binary = root.join("inert");
            fs::write(&binary, b"abc").unwrap();
            Options {
                binary,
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

        fn clean() -> Report {
            Report {
                returncode: Some(0),
                cleanup_verified: true,
                ..Default::default()
            }
        }

        fn description(rev: u64, id: &str) -> String {
            format!(
                "local verified_revision={rev} stream={STREAM} file_identity={id}\nweekend-replicate follower-init EMPTY_DIR {STREAM} {id}\n"
            )
        }

        fn observe_lines(opts: &Options, replies: Vec<String>) -> Record {
            scripted(replies.into_iter().map(|text| (clean(), text)), || {
                observe(opts)
            })
            .unwrap()
        }

        #[test]
        fn command_results_require_full_cleanup_and_consistent_exit_status() {
            let temp = Scratch::new(&std::env::temp_dir(), "offline-status").unwrap();
            let opts = options(temp.path());
            let mut probe = Probe {
                options: &opts,
                directory: temp.path(),
                deadline: Instant::now(),
                command: 0,
            };
            let invoke = |p: &mut Probe<'_>, report: Report| {
                scripted([(report, "sample".into())], || p.invoke(&["poll".as_ref()]))
            };
            assert_eq!(invoke(&mut probe, clean()), Err(Rejection::Timeout));
            assert_eq!(probe.command, 0);
            probe.deadline = Instant::now() + Duration::from_secs(10);
            let nonzero = || Report {
                returncode: Some(2),
                failure: Some("child exit Some(2)".into()),
                ..clean()
            };
            assert_eq!(invoke(&mut probe, clean()), Ok((0, vec!["sample".into()])));
            assert_eq!(
                invoke(&mut probe, nonzero()),
                Ok((2, vec!["sample".into()]))
            );
            for report in [
                Report {
                    cleanup_verified: false,
                    ..clean()
                },
                Report {
                    cleanup_failure: Some("reap".into()),
                    ..clean()
                },
                Report {
                    cancelled: true,
                    ..nonzero()
                },
                Report {
                    stopped: true,
                    ..clean()
                },
                Report {
                    returncode: None,
                    ..clean()
                },
                Report {
                    failure: None,
                    ..nonzero()
                },
                Report {
                    failure: Some("child exit Some(3)".into()),
                    ..nonzero()
                },
            ] {
                assert_eq!(invoke(&mut probe, report), Err(Rejection::CliFailure));
            }
            assert_eq!(
                scripted([(clean(), "λ".into())], || probe
                    .invoke(&["poll".as_ref()])),
                Err(Rejection::ParseError)
            );
        }

        #[test]
        fn description_requires_two_lines_one_stream_and_the_exact_bootstrap_command() {
            let temp = Scratch::new(&std::env::temp_dir(), "offline-description").unwrap();
            let opts = options(temp.path());
            let mut probe = Probe {
                options: &opts,
                directory: temp.path(),
                deadline: Instant::now() + Duration::from_secs(10),
                command: 0,
            };
            let mut describe =
                |report, text| scripted([(report, text)], || probe.describe(&opts.source));
            let good = description(7, ID);
            assert_eq!(describe(clean(), good.clone()), Ok((7, ID.into())));
            assert_eq!(
                describe(
                    Report {
                        returncode: Some(1),
                        failure: Some("child exit Some(1)".into()),
                        ..clean()
                    },
                    good.clone()
                ),
                Err(Rejection::CliFailure)
            );
            for bad in [
                good.lines().next().unwrap().into(),
                format!("{good}extra\n"),
                good.replacen(STREAM, OTHER, 1),
                description(7, &"0".repeat(32)),
                good.replace("EMPTY_DIR", "OTHER_DIR"),
            ] {
                assert_eq!(describe(clean(), bad), Err(Rejection::ParseError));
            }
        }

        #[test]
        fn polling_binds_the_prior_capture_and_checks_the_source_after_the_receipt() {
            let temp = Scratch::new(&std::env::temp_dir(), "offline-poll").unwrap();
            let mut opts = options(temp.path());
            opts.capture = Some(opts.binary.clone());
            let poll = format!(
                "local verified_revision=8\nfollower durable_revision=6 stream={STREAM} digest={DIGEST}"
            );
            let check = |capture: String, reply: &str, latest: String| {
                observe_lines(
                    &opts,
                    vec![description(7, ID), capture, reply.into(), latest],
                )
            };
            let accepted = check(description(6, ID), &poll, description(9, ID));
            assert_eq!(accepted.error, None);
            assert_eq!(accepted.local.revision, Some(8));
            assert_eq!(
                accepted.capture,
                Progress::observed(State::Verified, 6, DIGEST.into())
            );
            assert_eq!(
                accepted.follower,
                Progress::observed(State::Durable, 6, DIGEST.into())
            );
            assert_eq!(accepted.relation, Relation::ExactCapture);
            for (capture, latest) in [
                (description(6, OTHER), description(9, ID)),
                (description(6, ID), description(9, OTHER)),
                (description(6, ID), description(7, ID)),
            ] {
                assert_eq!(
                    check(capture, &poll, latest).error,
                    Some(Rejection::IdentityMismatch)
                );
            }
            for reply in ["", "local verified_revision=8", &format!("{poll}\nextra")] {
                assert_eq!(
                    check(description(6, ID), reply, description(9, ID)).error,
                    Some(Rejection::ParseError)
                );
            }
        }

        #[test]
        fn shipment_requires_matching_capture_header_file_and_revision() {
            let temp = Scratch::new(&std::env::temp_dir(), "offline-ship").unwrap();
            let mut opts = options(temp.path());
            opts.poll = false;
            opts.ship = Some(opts.binary.clone());
            let check = |stream: &str, file: &str, rev| {
                observe_lines(
                    &opts,
                    vec![
                        description(5, ID),
                        format!(
                            "local captured_revision=6 stream={stream} file_identity={file}\nfollower durable_revision=5 stream={STREAM} digest={DIGEST}"
                        ),
                        description(rev, ID),
                        description(7, ID),
                    ],
                )
            };
            let result = check(STREAM, ID, 6);
            assert_eq!(result.error, None);
            assert_eq!(result.local.revision, Some(6));
            assert_eq!(
                result.capture,
                Progress::observed(State::Verified, 6, DIGEST.into())
            );
            assert_eq!(result.follower.revision, Some(5));
            assert_eq!(result.relation, Relation::BehindCapture);
            assert_eq!(check(OTHER, ID, 6).error, Some(Rejection::IdentityMismatch));
            assert_eq!(
                check(STREAM, OTHER, 6).error,
                Some(Rejection::IdentityMismatch)
            );
            assert_eq!(check(STREAM, ID, 5).error, Some(Rejection::CaptureInvalid));
        }

        #[test]
        fn polling_stops_at_a_rolled_back_source_before_requesting_a_receipt() {
            let temp = Scratch::new(&std::env::temp_dir(), "prior-source").unwrap();
            let opts = options(temp.path());
            let prior = observe_lines(
                &opts,
                vec![
                    description(8, ID),
                    format!(
                        "local verified_revision=8\nfollower durable_revision=6 stream={STREAM} digest={DIGEST}"
                    ),
                    description(9, ID),
                ],
            );
            assert_eq!(prior.error, None);
            let current = scripted([(clean(), description(7, ID))], || {
                observe_with_prior(&opts, Some(&prior))
            })
            .unwrap();
            assert_eq!(current.error, Some(Rejection::LocalRollback));
            assert_eq!(current.prior.state, PriorState::Rejected);
            assert_eq!(current.follower.state, State::Unavailable);
        }

        #[test]
        fn sampled_polling_enforces_its_own_bounds_and_save_creates_the_receipt() {
            let temp = Scratch::new(&std::env::temp_dir(), "poll-bounds").unwrap();
            for samples in [0, 1, 64, 65] {
                let mut opts = options(temp.path());
                opts.samples = Some(samples);
                assert_eq!(admit(&opts).is_ok(), (1..=64).contains(&samples));
            }
            let mut opts = options(temp.path());
            let path = temp.path().join("saved");
            opts.save = Some(path.clone());
            let result = scripted(
                [
                    (clean(), description(8, ID)),
                    (
                        clean(),
                        format!(
                            "local verified_revision=8\nfollower durable_revision=6 stream={STREAM} digest={DIGEST}"
                        ),
                    ),
                    (clean(), description(9, ID)),
                ],
                || run(opts),
            );
            assert!(result.is_ok());
            assert!(path.is_file());
            let record = prior_record(&path).unwrap();
            assert_eq!(record.local.revision, Some(8));
            assert_eq!(record.follower.revision, Some(6));
        }

        #[test]
        fn monitor_waits_only_between_polls_and_writes_both_receipts() -> Result<()> {
            let tmp = Scratch::new(&std::env::temp_dir(), "monitor-interval")?;
            let mut opts = options(tmp.path());
            opts.interval_ms = Some(155);
            opts.samples = Some(2);
            let replies=(0..2).flat_map(|_| [
                (clean(), description(8,ID)),
                (clean(), format!("local verified_revision=8\nfollower durable_revision=6 stream={STREAM} digest={DIGEST}")),
                (clean(), description(8,ID)),
            ]);
            let mut output = Vec::new();
            WAITS.set(Some(Vec::new()));
            let result = scripted(replies, || monitor::run(&opts, 2, &mut output));
            assert!(result.is_ok());
            assert_eq!(WAITS.take(), Some(vec![Duration::from_millis(155)]));
            let rows = std::str::from_utf8(&output)?
                .lines()
                .map(|line| crate::delivery::json(line.as_bytes()))
                .collect::<Result<Vec<_>>>()?;
            assert_eq!(rows.len(), 2);
            for (row, n) in rows.iter().zip([1, 2]) {
                assert_eq!(row["sample"], n);
                assert_eq!(row["accepted"], true);
                assert_eq!(row["revision_gap"], 2);
            }
            Ok(())
        }

        #[test]
        fn sampled_and_single_poll_errors_have_distinct_reports() {
            let temp = Scratch::new(&std::env::temp_dir(), "offline-observer").unwrap();
            let mut opts = options(temp.path());
            opts.save = Some(PathBuf::from(format!(
                "absent-sample-{}",
                std::process::id()
            )));
            assert!(admit(&opts).is_ok());
            for (samples, expected) in [
                (None, "replica observation failed"),
                (Some(1), "last replica observation failed"),
            ] {
                let mut opts = options(temp.path());
                opts.samples = samples;
                let error = scripted([(clean(), String::new())], || run(opts)).unwrap_err();
                assert_eq!(error.to_string(), format!("{expected}: \"parse_error\""));
            }
        }
    }
}

#[cfg(all(test, unix))]
mod inert {
    use super::*;
    // Keep the portable report's exit qualification and supply the three
    // extra native flags independently. Never run the supplied argv.
    pub(super) struct Status {
        result: crate::trace_process::Report,
        pub stopped: bool,
        pub timed_out: bool,
        pub output_exceeded: bool,
    }
    impl std::ops::Deref for Status {
        type Target = crate::trace_process::Report;
        fn deref(&self) -> &Self::Target {
            &self.result
        }
    }
    pub(super) fn report(req: &crate::trace_process::Request<'_>) -> Result<Status> {
        let kind = req.argv[0].to_str().context("invalid input")?;
        anyhow::ensure!(
            req.maximum == TEXT_MAX && req.timeout == 2. && req.stdout != req.stderr,
            "unexpected request"
        );
        let failure = match kind {
            "output" | "unconfirmed" => "command output limit",
            "other" | "different" => "other",
            "error" => anyhow::bail!("inert report unavailable"),
            _ => "",
        };
        Ok(Status {
            result: crate::trace_process::Report {
                cleanup_verified: kind != "dirty",
                failure: (!failure.is_empty()).then(|| failure.into()),
                exit: match kind {
                    "missing" => None,
                    "overflow" => Some(i64::MAX),
                    "exit" => Some(23),
                    _ => Some(0),
                },
                ..Default::default()
            },
            stopped: kind == "stopped",
            timed_out: kind == "timeout",
            output_exceeded: matches!(kind, "output" | "different"),
        })
    }

    mod tests_local {
        use super::*;
        #[test]
        fn windows_reports_distinguish_output_exhaustion_and_rejected_cleanup() {
            let invoke = |label: &str| {
                Probe::win_cli(
                    &[label.into()],
                    Path::new("out"),
                    Path::new("err"),
                    Duration::from_secs(2),
                )
            };
            assert_eq!(invoke("ok"), Ok(0));
            assert_eq!(invoke("exit"), Ok(23));
            assert_eq!(invoke("timeout"), Err(Rejection::Timeout));
            assert_eq!(invoke("output"), Err(Rejection::ParseError));
            for label in [
                "dirty",
                "stopped",
                "error",
                "overflow",
                "missing",
                "other",
                "different",
                "unconfirmed",
            ] {
                assert_eq!(invoke(label), Err(Rejection::CliFailure));
            }
        }
    }

    #[test]
    fn oldest_wait_survives_intervening_commits_until_the_follower_catches_up() -> Result<()> {
        use serde_json::{Value, json};
        use std::time::Duration;
        let mut monitor = monitor::Monitor::default();
        let mut observe = |number: u8, ms: u64, local: u64, follower: u64| -> Result<Value> {
            let mut record = Record::new(&"11".repeat(16), Action::Poll)?;
            record.cli_sha256 = Some("aa".repeat(32));
            record.enrollment.file_identity = Some("22".repeat(16));
            record.local = Local {
                state: State::Verified,
                revision: Some(local),
            };
            record.follower =
                Progress::observed(State::Durable, follower, format!("{follower:064x}"));
            record.relation = Relation::NoCapture;
            assert!(record.valid());
            Ok(monitor.sample(number, Duration::from_millis(ms), Duration::ZERO, record))
        };
        let first = observe(1, 5, 7, 4)?;
        assert_eq!(
            first["waiting_for"],
            json!({"revision":7,"observed_for_ms":0})
        );
        let pending = observe(2, 12, 9, 6)?;
        assert_eq!(
            pending["waiting_for"],
            json!({"revision":7,"observed_for_ms":7})
        );
        assert_eq!(pending["caught_up"], Value::Null);
        let partial = observe(3, 20, 9, 7)?;
        assert_eq!(
            partial["caught_up"],
            json!({"revision":7,"observed_after_ms":15})
        );
        assert_eq!(
            partial["waiting_for"],
            json!({"revision":9,"observed_for_ms":0})
        );
        let done = observe(4, 25, 9, 9)?;
        assert_eq!(
            done["caught_up"],
            json!({"revision":9,"observed_after_ms":5})
        );
        assert_eq!(done["waiting_for"], Value::Null);
        assert_eq!(done["revision_gap"], 0);
        Ok(())
    }
}

// A failed poll before the CLI identity is known can report the failure.
// It cannot claim a valid observation or fabricate a capture relationship.
#[test]
fn early_poll_failure_requires_an_error_and_an_unknown_relation() {
    let mut record = Record::new(&"12".repeat(16), Action::Poll).unwrap();
    assert!(!record.valid());
    record.error = Some(Rejection::CliFailure);
    assert!(record.valid());
    record.relation = Relation::ExactCapture;
    assert!(!record.valid());
}

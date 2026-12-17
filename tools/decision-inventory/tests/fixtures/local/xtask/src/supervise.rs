#[cfg(test)]
mod tests_local {
    use super::*;

    // Never invoke the supervisor or signal a process. Vary one piece of
    // evidence at a time, keeping the other requirements satisfied.
    #[test]
    fn classification_requires_the_matching_exit_and_complete_retirement() {
        for kind in 0..3 {
            for changed in 0..8 {
                let mut r = Report {
                    cleanup_verified: true,
                    stopped: kind == 2,
                    returncode: Some([0, 7, -libc::SIGKILL][kind]),
                    failure: (kind == 1).then(|| "child exit Some(7)".into()),
                    ..Default::default()
                };
                match changed {
                    0 => {}
                    1 => r.returncode = None,
                    2 => r.failure = Some("different".into()),
                    3 => r.cleanup_failure = Some("incomplete".into()),
                    4 => r.cleanup_verified = false,
                    5 => r.timed_out = true,
                    6 => r.cancelled = true,
                    7 => r.stopped = !r.stopped,
                    _ => unreachable!(),
                }
                assert_eq!(r.success(), kind == 0 && changed == 0);
                assert_eq!(r.exited_with_error(7), kind == 1 && changed == 0);
                assert_eq!(r.stopped_cleanly(), kind == 2 && changed == 0);
            }
        }
        let report = Report {
            returncode: Some(0),
            cleanup_verified: true,
            failure: Some("child exit Some(0)".into()),
            ..Default::default()
        };
        assert!(!report.exited_with_error(0));
    }
}

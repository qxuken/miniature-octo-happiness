#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn bounded_poll_frames_preserve_the_last_accepted_receipt() {
        let prior = DurableAck {
            stream_id: STREAM,
            revision: 1,
            digest: [3; 32],
        };
        assert_eq!(expected_poll(&[], prior), Err(Error::Io));
        for (tag, error) in [
            (0, Error::Conflict),
            (1, Error::Conflict),
            (2, Error::Io),
            (3, Error::UnsupportedFormat),
            (4, Error::ForeignStore),
            (5, Error::Conflict),
            (6, Error::Limit),
            (7, Error::Corrupt),
            (8, Error::RecoveryRequired),
            (9, Error::Invalid),
            (10, Error::Io),
            (11, Error::UnsupportedFormat),
        ] {
            assert_eq!(expected_poll(&[tag], prior), Err(error));
        }
        let bytes = [1; 4097];
        let too_large = v::collect(|| snapshot_frames(&bytes));
        too_large.absent("primary.poll");
        let accepted = v::collect(|| snapshot_frames(&bytes[..4096]));
        accepted.expect("primary.poll", 3);
    }
    #[test]
    fn query_install_retry_and_cleanup_reopen_every_version() {
        // Empty progress query, lost response flush, duplicate offer,
        // next revision, inactive cleanup and a final progress query.
        let requests = [[10, 0], [8, 128], [8, 0], [1, 0], [12, 0], [10, 0]];
        let c = v::collect(|| snapshot_install_schedule(requests.as_flattened()));
        c.expect("follower.progress()", requests.len());
        c.expect("follower.serve_authenticated", 2);
        c.expect("observed.as_ref()", 3);
        c.expect("channel.flushes,flushes", 2);
        c.expect("replica.retained_ids()", requests.len() - 1);
        let partial = v::collect(|| snapshot_install_schedule(&[0]));
        partial.absent("follower.progress()");
    }
    #[test]
    fn malformed_offers_and_interrupted_uploads_leave_no_retained_database() {
        let requests = [[14, 0], [14, 1], [14, 2], [14, 3], [2, 1], [4, 1]];
        let c = v::collect(|| snapshot_install_schedule(requests.as_flattened()));
        c.expect("follower.progress()", requests.len());
        c.expect("observed.as_ref()", requests.len());
        c.absent("replica.retained_ids()");
    }
}

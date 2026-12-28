// Model both creation and retirement for the scripted attempts. A changed
// match arm may return a guard for a directory it never acquired. No scripted
// path may reach the filesystem, including during unwinding.
#[cfg(all(test, unix))]
#[derive(Default)]
struct DirectoryScript {
    failure: Option<io::ErrorKind>,
    attempts: Vec<PathBuf>,
    retired: Vec<PathBuf>,
}
#[cfg(all(test, unix))]
thread_local! {
    static SCRIPT:std::cell::RefCell<Option<DirectoryScript>> = const {std::cell::RefCell::new(None)};
}
#[cfg(all(test, unix))]
fn mkdir(path: &std::path::Path) -> io::Result<()> {
    SCRIPT.with_borrow_mut(|script| {
        let Some(script) = script else {
            return fs::create_dir(path);
        };
        script.attempts.push(path.to_owned());
        if let Some(kind) = script.failure.take() {
            return Err(io::Error::new(kind, "scripted mkdir failure"));
        }
        Ok(())
    })
}
#[cfg(all(test, unix))]
fn retire_dir(path: &std::path::Path) -> io::Result<()> {
    SCRIPT.with_borrow_mut(|script| {
        let Some(script) = script else {
            return fs::remove_dir_all(path);
        };
        script.retired.push(path.to_owned());
        Ok(())
    })
}
#[cfg(test)]
mod tests_local {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn denied_creation_returns_no_directory_to_retire() {
        SCRIPT.set(Some(DirectoryScript {
            failure: Some(io::ErrorKind::PermissionDenied),
            ..Default::default()
        }));
        let refused = std::panic::catch_unwind(Directory::new);
        assert!(refused.is_err());
        let message = refused.err().unwrap();
        assert_eq!(
            message.downcast_ref::<String>().map(String::as_str),
            Some("scripted mkdir failure")
        );
        let script = SCRIPT.take().unwrap();
        assert_eq!(script.attempts.len(), 1);
        assert!(script.retired.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn only_a_name_collision_allows_a_retry() {
        SCRIPT.set(Some(DirectoryScript {
            failure: Some(io::ErrorKind::AlreadyExists),
            ..Default::default()
        }));
        let dir = Directory::new();
        let selected = dir.0.clone();
        drop(dir);
        let script = SCRIPT.take().unwrap();
        assert_eq!(script.attempts.len(), 2);
        assert_ne!(script.attempts[0], selected);
        assert_eq!(script.attempts[1], selected);
        assert_eq!(script.retired, [selected]);
    }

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

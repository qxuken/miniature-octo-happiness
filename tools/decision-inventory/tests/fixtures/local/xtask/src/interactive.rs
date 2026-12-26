#[cfg(all(test, unix))]
mod tests_local {
    use super::*;

    // No process is launched. The worker is a finite in-memory stand-in.
    fn session(worker: Option<JoinHandle<Result<Report>>>) -> Result<Session> {
        Ok(Session {
            input: io::pipe()?.1,
            stdout: PathBuf::new(),
            offset: 0,
            stop: Arc::new(AtomicBool::new(false)),
            worker,
        })
    }

    #[test]
    fn supervisor_close_only_requests_a_stop_for_forced_exit() -> Result<()> {
        for kill in [true, false] {
            let child = session(Some(thread::spawn(|| {
                Ok(Report {
                    cleanup_verified: true,
                    returncode: Some(23),
                    ..Report::default()
                })
            })))?;
            let stop = child.stop.clone();
            let outcome = child.close(kill);
            assert_eq!(outcome.ok().and_then(|r| r.returncode), Some(23));
            assert_eq!(stop.load(Ordering::Relaxed), kill);
        }
        Ok(())
    }

    #[test]
    fn closing_without_a_report_distinguishes_each_supervisor_failure() -> Result<()> {
        for (worker, message) in [
            (None, "interactive supervisor missing"),
            (
                Some(thread::spawn(|| anyhow::bail!("worker failed"))),
                "worker failed",
            ),
            (
                Some(thread::spawn(|| panic!("worker panic"))),
                "interactive supervisor panicked",
            ),
        ] {
            let child = session(worker)?;
            let result = child.close(false);
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some(message)
            );
        }
        Ok(())
    }

    #[test]
    fn dropping_a_session_requests_stop_only_with_an_attached_worker() -> Result<()> {
        for attached in [true, false] {
            let child = session(attached.then(|| thread::spawn(|| Ok(Report::default()))))?;
            let stop = child.stop.clone();
            drop(child);
            assert_eq!(stop.load(Ordering::Relaxed), attached);
        }
        Ok(())
    }
}

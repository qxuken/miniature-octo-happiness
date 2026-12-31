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
    fn expired_close_stops_and_joins_the_worker_even_without_a_kill_request() -> Result<()> {
        let mut child = session(None)?;
        let stop = child.stop.clone();
        let observed = stop.clone();
        child.worker = Some(thread::spawn(move || {
            let bound = Instant::now() + Duration::from_secs(2);
            while !observed.load(Ordering::Relaxed) && Instant::now() < bound {
                thread::sleep(TICK);
            }
            Ok(Report {
                cleanup_verified: true,
                ..Report::default()
            })
        }));
        // The first poll is before the deadline. The next one expires.
        CLOSE_AT.set(Some((Instant::now(), 0)));
        let result = child.close(false);
        assert_eq!(CLOSE_AT.take().map(|(_, polls)| polls), Some(2));
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("interactive process exceeded exit deadline")
        );
        assert!(stop.load(Ordering::Relaxed));
        Ok(())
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

thread_local! {
    static CLOSE_AT: std::cell::Cell<Option<(Instant, usize)>> = const { std::cell::Cell::new(None) };
}

fn close_clock() -> Instant {
    let Some((start, polls)) = CLOSE_AT.get() else {
        return Instant::now();
    };
    CLOSE_AT.set(Some((start, polls + 1)));
    if polls == 0 {
        start
    } else {
        start + 2 * CLOSE_WAIT
    }
}

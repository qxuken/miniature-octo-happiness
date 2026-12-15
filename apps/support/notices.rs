//! One bounded sink per service. Optional diagnostics must never hold an
//! admission slot, a database lease or a retry behind a slow reader.
use std::{
    fmt,
    fs::File,
    io::{self, Write},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::Duration,
};

pub(crate) struct Notices {
    sender: Option<SyncSender<String>>,
    dropped: AtomicUsize,
    done: Mutex<Receiver<()>>,
}

impl Notices {
    pub(crate) fn stderr() -> Self {
        // A private descriptor avoids holding Rust's shared stderr lock across
        // a blocked write. Failure to duplicate it disables optional reports.
        #[cfg(unix)]
        let file = {
            use std::os::fd::AsFd;
            io::stderr().as_fd().try_clone_to_owned().map(File::from)
        };
        #[cfg(windows)]
        let file = {
            use std::os::windows::io::AsHandle;
            io::stderr()
                .as_handle()
                .try_clone_to_owned()
                .map(File::from)
        };
        Self::new(move |line| {
            file.as_ref()
                .is_ok_and(|mut f| f.write_all(line.as_bytes()).is_ok())
        })
    }

    fn new(mut emit: impl FnMut(&str) -> bool + Send + 'static) -> Self {
        let (sender, pending) = mpsc::sync_channel::<String>(16);
        let (finished, done) = mpsc::channel();
        let _ = thread::Builder::new()
            .name("service-notices".into())
            .spawn(move || {
                for line in pending {
                    if !emit(&line) {
                        break;
                    }
                }
                let _ = finished.send(());
            });
        Self {
            sender: Some(sender),
            dropped: AtomicUsize::new(0),
            done: Mutex::new(done),
        }
    }

    pub(crate) fn report(&self, line: String) {
        // Callers format only fixed labels, counters and local error kinds.
        if line.len() > 4096
            || self
                .sender
                .as_ref()
                .is_none_or(|s| s.try_send(line).is_err())
        {
            self.dropped.fetch_add(1, Relaxed);
        }
    }
    pub(crate) fn dropped(&self) -> usize {
        self.dropped.load(Relaxed)
    }
}

impl Write for &Notices {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.report(String::from_utf8_lossy(bytes).into_owned());
        Ok(bytes.len())
    }
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        self.report(args.to_string());
        Ok(())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Notices {
    fn drop(&mut self) {
        self.sender.take();
        // Give healthy output a chance to drain. A stalled sink owns no
        // service resources and cannot prevent process exit.
        if let Ok(done) = self.done.get_mut() {
            let _ = done.recv_timeout(Duration::from_millis(25));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_limit_and_failed_sink_account_for_drops_independently() {
        let (observed, lines) = mpsc::channel();
        let mut notices = Notices::new(move |line| {
            observed.send(line.to_owned()).unwrap();
            line != "stop"
        });
        let limit = "é".repeat(2048);
        notices.report(format!("{limit}!"));
        assert_eq!(notices.dropped(), 1);
        notices.report(limit.clone());
        assert_eq!(notices.dropped(), 1);
        let timeout = Duration::from_secs(5);
        assert_eq!(lines.recv_timeout(timeout).unwrap(), limit);

        notices.report("stop".into());
        assert_eq!(lines.recv_timeout(timeout).unwrap(), "stop");
        notices
            .done
            .get_mut()
            .unwrap()
            .recv_timeout(timeout)
            .unwrap();
        assert_eq!(notices.dropped(), 1);
        notices.report("after shutdown".into());
        assert_eq!(notices.dropped(), 2);
    }

    #[test]
    fn stalled_sink_has_bounded_queue_and_shutdown() {
        let (entered, started) = mpsc::channel();
        let (release, stalled) = mpsc::channel();
        let worker = thread::spawn(move || {
            let notices = Notices::new(move |_| {
                entered.send(()).unwrap();
                let _ = stalled.recv_timeout(Duration::from_secs(10));
                false
            });
            notices.report("first".into());
            started.recv_timeout(Duration::from_secs(3)).unwrap();
            for n in 0..100 {
                writeln!(&notices, "{n}").unwrap();
            }
            assert_eq!(notices.dropped(), 84);
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !worker.is_finished() && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        let finished = worker.is_finished();
        let _ = release.send(());
        worker.join().unwrap();
        assert!(finished);
    }
}

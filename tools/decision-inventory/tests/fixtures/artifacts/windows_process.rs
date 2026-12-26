// The adapted owned() uses in-memory pipes, an inert job and a scripted
// child with no process handle. Only the controller can observe this report.
#[cfg(unix)]
pub(crate) use offline::Report;
#[cfg(unix)]
use offline::{Job, launch};
#[cfg(unix)]
mod offline {
    use super::*;
    use std::io::{self, Cursor};
    #[derive(Default, Debug, serde::Serialize)]
    pub(crate) struct Report {
        pub pid: Option<u32>,
        pub exit: Option<i64>,
        pub seconds: f64,
        pub cleanup_verified: bool,
        pub failure: Option<String>,
        pub creation_time_100ns: Option<u64>,
        pub stopped: bool,
        pub timed_out: bool,
        pub output_exceeded: bool,
    }
    impl Report {
        pub(crate) fn qualifies(&self, any: bool) -> bool {
            !self.stopped
                && self.exit.is_some_and(|n| any || n == 0)
                && self.cleanup_verified
                && self.failure.is_none()
        }
        pub(crate) fn stopped_cleanly(&self) -> bool {
            self.stopped
                && self.exit == Some(JOB_TERMINATION_EXIT.into())
                && self.cleanup_verified
                && self.failure.is_none()
        }
    }
    pub(super) fn metadata(p: &Path) -> (Vec<u16>, Vec<u16>, u32, u32, u16, u16) {
        let name = match p.to_str() {
            Some("no-root-end") => vec![88],
            Some("bad-root") => vec![0xd800, 0],
            _ => "Z:\\\0".encode_utf16().collect(),
        };
        let fs = match p.to_str() {
            Some("no-fs-end") => vec![70],
            Some("bad-fs") => vec![0xd800, 0],
            Some("foreign") => "FAT\0".encode_utf16().collect(),
            _ => "NTFS\0".encode_utf16().collect(),
        };
        (name, fs, 1, 2, 0, 0x8664)
    }
    pub(super) fn drive(p: &Path) -> u32 {
        if p == Path::new("remote") { 4 } else { 3 }
    }
    pub(super) struct Job(bool);
    impl Job {
        pub(super) fn own_and_resume(child: &Child) -> Result<Self> {
            ensure!(child.mode != "assign", "assignment refused");
            Ok(Self(child.mode == "retire"))
        }
        pub(super) fn retire(&self) -> Result<()> {
            ensure!(!self.0, "job still active");
            Ok(())
        }
    }
    #[allow(non_snake_case)]
    pub(super) struct Stamp {
        pub dwHighDateTime: u32,
        pub dwLowDateTime: u32,
    }
    pub(super) enum Diagnostics {
        Data(Cursor<Vec<u8>>),
        Error,
        Panic,
    }
    impl Read for Diagnostics {
        fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
            match self {
                Self::Data(cursor) => cursor.read(bytes),
                Self::Error => Err(io::Error::other("broken diagnostics")),
                Self::Panic => panic!("simulated reader failure"),
            }
        }
    }
    pub(super) struct Child {
        pub stdout: Option<Cursor<Vec<u8>>>,
        pub stderr: Option<Diagnostics>,
        killed: bool,
        mode: String,
        polls: usize,
    }
    #[derive(Debug)]
    pub(super) struct Exit(i32);
    impl Exit {
        pub(super) fn code(&self) -> Option<i32> {
            Some(self.0)
        }
    }
    impl Child {
        pub(super) fn id(&self) -> u32 {
            99
        }
        pub(super) fn created(&self) -> Stamp {
            Stamp {
                dwHighDateTime: 1,
                dwLowDateTime: 2,
            }
        }
        pub(super) fn try_wait(&mut self) -> io::Result<Option<Exit>> {
            // Bound even a trial that inverts the deadline while polling.
            self.polls += 1;
            if self.polls > 4 {
                return Err(io::Error::other("script exhausted"));
            }
            match self.mode.as_str() {
                "pending" if self.polls == 1 || self.polls == 3 => Ok(None),
                "active" | "active-error" if !self.killed => Ok(None),
                "active" | "active-error" => Ok(Some(Exit(JOB_TERMINATION_EXIT as i32))),
                "wait" => Err(io::Error::other("poll error")),
                "rejected" => Ok(Some(Exit(7))),
                _ => Ok(Some(Exit(0))),
            }
        }
        pub(super) fn kill(&mut self) -> io::Result<()> {
            self.killed = true;
            Ok(())
        }
    }
    pub(super) fn launch(req: &Request<'_>) -> Result<Child> {
        let mode = req.argv[0].to_str().context("mode")?;
        ensure!(mode != "spawn", "launch refused");
        let output = if mode == "whoami.exe" {
            req.env
                .get(std::ffi::OsStr::new("fixture-sid"))
                .and_then(|s| s.to_str())
                .unwrap_or("user,S-1-5-21")
        } else {
            "sample"
        };
        Ok(Child {
            stdout: Some(Cursor::new(output.as_bytes().to_vec())),
            stderr: Some(match mode {
                "pipe-error" | "active-error" => Diagnostics::Error,
                "pipe-panic" => Diagnostics::Panic,
                _ => Diagnostics::Data(Cursor::new(b"diag".to_vec())),
            }),
            mode: mode.to_owned(),
            killed: false,
            polls: 0,
        })
    }
}
#[cfg(unix)]
mod tests_artifacts {
    use super::*;
    use crate::support::{Scratch, cmd};
    use std::{collections::BTreeMap, fs};
    fn observe(mode: &str, name: &str, max: u64, stop: bool) -> Result<Report> {
        let scratch = Scratch::new(&std::env::temp_dir(), "job")?;
        let stdout = scratch.path().join("stdout");
        let stderr = scratch.path().join("stderr");
        let request = Request {
            argv: &cmd([mode]),
            cwd: scratch.path(),
            env: &BTreeMap::new(),
            stdout: &stdout,
            stderr: &stderr,
            timeout: if stop || mode == "pending" { 1. } else { 0. },
            maximum: max,
        };
        if name == "existing" {
            fs::write(&stderr, [])?;
        }
        let r = run(&request, Some(&AtomicBool::new(stop)))?;
        if mode != "assign" {
            assert_eq!(r.creation_time_100ns, Some((1u64 << 32) + 2));
            assert_eq!(fs::read(stdout)?, &b"sample"[..6.min(max as usize)]);
            assert_eq!(fs::read(stderr)?, &b"diag"[..4.min(max as usize)]);
        }
        Ok(r)
    }
    #[test]
    fn offline_inline_drain_tracks_every_source_and_sink_outcome() {
        reader::scoped(reader::Mode::Inline, check_drain_outcomes);
    }

    #[test]
    fn offline_reader_retirement_requires_both_finished_handles_before_deadline() -> Result<()> {
        for mode in [reader::Mode::Delayed, reader::Mode::Expired] {
            let r = reader::scoped(mode, || observe("ok", "pipe-clock", 6, false))?;
            assert_eq!(r.exit, Some(0));
            assert_eq!(r.cleanup_verified, mode == reader::Mode::Delayed);
            if mode == reader::Mode::Expired {
                assert_eq!(
                    r.failure.as_deref(),
                    Some("command pipes remain open; command pipes remain open")
                );
            } else {
                assert!(r.qualifies(false));
            }
        }
        let expired = reader::scoped(reader::Mode::Expired, || {
            observe("pending", "pending-clock", 6, false)
        })?;
        assert!(!expired.cleanup_verified);
        assert!(
            expired
                .failure
                .as_deref()
                .is_some_and(|s| s.contains("child retirement failed: Ok(None)"))
        );
        Ok(())
    }

    #[test]
    fn offline_capture_errors_stop_active_polling_before_timeout() -> Result<()> {
        for (mode, limit, reason) in [
            ("active", 3, "command output limit"),
            ("active-error", 6, "pipe capture: broken diagnostics"),
        ] {
            let scratch = Scratch::new(&std::env::temp_dir(), "capture-first")?;
            let request = Request {
                argv: &cmd([mode]),
                cwd: scratch.path(),
                env: &BTreeMap::new(),
                stdout: &scratch.path().join("out"),
                stderr: &scratch.path().join("err"),
                timeout: 0.,
                maximum: limit,
            };
            let r = reader::scoped(reader::Mode::Inline, || run(&request, None))?;
            assert_eq!(r.exit, Some(JOB_TERMINATION_EXIT.into()));
            assert_eq!(r.failure.as_deref(), Some(reason));
            assert!(r.cleanup_verified && !r.timed_out);
            assert_eq!(r.output_exceeded, mode == "active");
        }
        Ok(())
    }

    #[test]
    fn offline_capture_failure_on_second_reader_changes_the_report() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "reader-failure")?;
        for (mode, reason, clean) in [
            ("pipe-error", "pipe capture: broken diagnostics", true),
            ("pipe-panic", "capture thread panicked", false),
        ] {
            let output = scratch.path().join(mode);
            fs::create_dir(&output)?;
            let request = Request {
                argv: &cmd([mode]),
                cwd: &output,
                env: &BTreeMap::new(),
                stdout: &output.join("stdout"),
                stderr: &output.join("stderr"),
                timeout: 5.,
                maximum: 6,
            };
            let report = run(&request, None)?;
            assert_eq!(report.exit, Some(0));
            assert_eq!(report.cleanup_verified, clean);
            assert_eq!(report.failure.as_deref(), Some(reason));
            assert!(!report.qualifies(false));
            assert_eq!(fs::read(request.stdout)?, b"sample");
            assert_eq!(fs::read(request.stderr)?, b"");
        }
        Ok(())
    }

    #[test]
    fn offline_drain_distinguishes_read_write_flush_and_overflow() {
        check_drain_outcomes();
    }

    fn check_drain_outcomes() {
        use std::io;
        struct Source {
            reads: usize,
            fault: &'static str,
        }
        impl Read for Source {
            fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
                self.reads += 1;
                match self.reads {
                    1 => {
                        dst[..2].copy_from_slice(b"ab");
                        Ok(2)
                    }
                    2 if self.fault == "read" => Err(io::Error::other("read")),
                    2 => {
                        dst[..2].copy_from_slice(b"cd");
                        Ok(2)
                    }
                    3 => Ok(0),
                    _ => Err(io::Error::other("read past EOF")),
                }
            }
        }
        struct Sink {
            fault: &'static str,
            bytes: Arc<Mutex<Vec<u8>>>,
        }
        impl Write for Sink {
            fn write(&mut self, src: &[u8]) -> io::Result<usize> {
                if self.fault == "write" {
                    return Err(io::Error::other("write"));
                }
                self.bytes.lock().unwrap().extend_from_slice(src);
                Ok(src.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                if self.fault == "flush" {
                    return Err(io::Error::other("flush"));
                }
                Ok(())
            }
        }
        for (fault, max, expected) in [
            ("", 4, "abcd"),
            ("", 3, "abc"),
            ("read", 4, "ab"),
            ("write", 4, ""),
            ("flush", 4, "abcd"),
        ] {
            let overflow = Arc::new(AtomicBool::new(false));
            let failed = Arc::new(AtomicBool::new(false));
            let errors = Arc::new(Mutex::new(Vec::new()));
            let bytes = Arc::new(Mutex::new(Vec::new()));
            let thread = drain(
                Source { reads: 0, fault },
                Sink {
                    fault,
                    bytes: bytes.clone(),
                },
                max,
                overflow.clone(),
                failed.clone(),
                errors.clone(),
            );
            assert!(thread.join().is_ok());
            assert_eq!(overflow.load(Ordering::Relaxed), max < 4);
            assert_eq!(failed.load(Ordering::Relaxed), !fault.is_empty());
            assert_eq!(*bytes.lock().unwrap(), expected.as_bytes());
            let messages: Vec<_> = (!fault.is_empty())
                .then(|| format!("pipe capture: {fault}"))
                .into_iter()
                .collect();
            assert_eq!(*errors.lock().unwrap(), messages);
        }
    }

    #[test]
    fn offline_drive_name_and_sid_validation() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "drive-name")?;
        let file = scratch.path().join("private");
        for bad in [
            "no-root-end",
            "bad-root",
            "no-fs-end",
            "bad-fs",
            "foreign",
            "remote",
        ] {
            assert!(volume(Path::new(bad)).is_err());
        }
        assert_eq!(volume(scratch.path())?["filesystem"], "NTFS");
        assert!(create_private_directory(&file, "S-2-1").is_err());
        assert!(create_private_directory(&file, "S-1--1").is_err());
        assert!(!file.try_exists()?);
        assert!(create_private_directory(&file, "S-1-5-21").is_ok());
        assert!(file.is_dir());
        assert!(create_private_directory(&file, "S-1-5-21").is_err());
        Ok(())
    }
    #[test]
    fn offline_delayed_exit_is_observed_before_and_after_retirement() -> Result<()> {
        let report = observe("pending", "pending", 6, false)?;
        assert!(report.qualifies(false));
        assert_eq!(report.exit, Some(0));
        assert!(!report.stopped && !report.timed_out);
        Ok(())
    }
    #[test]
    fn offline_job_ownership_and_retirement() -> Result<()> {
        assert!(observe("ok", "normal", 6, false)?.qualifies(false));
        assert!(observe("active", "stop", 10, true)?.stopped_cleanly());
        let slow = observe("active", "expired", 10, false)?;
        assert!(slow.timed_out && !slow.stopped && slow.cleanup_verified && !slow.qualifies(true));
        let short = observe("ok", "short", 3, false)?;
        assert!(short.output_exceeded && short.cleanup_verified && !short.qualifies(true));
        assert!(observe("spawn", "launch", 10, false).is_err());
        assert!(observe("ok", "existing", 10, false).is_err());
        for (mode, needle) in [
            ("assign", "assignment refused"),
            ("retire", "job retirement"),
            ("wait", "child retirement failed"),
        ] {
            let r = observe(mode, "failed", 10, false)?;
            assert!(!r.cleanup_verified);
            assert!(r.failure.as_deref().is_some_and(|s| s.contains(needle)));
        }
        Ok(())
    }
    #[test]
    fn offline_sid_requires_complete_numeric_fields() -> Result<()> {
        let mut env = BTreeMap::new();
        let cwd = Path::new(".");
        assert_eq!(current_user_sid(cwd, &env)?, "S-1-5-21");
        for reply in ["missing", "user,S-2-5", "user,S-1--5", "user,S-1-5x"] {
            env.insert("fixture-sid".into(), reply.into());
            assert!(current_user_sid(cwd, &env).is_err());
        }
        assert!(capture_private(&cmd(["rejected"]), cwd, &env, 1.).is_err());
        Ok(())
    }
}

// Existing threaded tests still use real readers. Separate transcript tests
// run in memory on the fixture thread so they can inspect every read, control
// exactly when a completion becomes visible and check the retirement deadline.
#[cfg(unix)]
mod reader {
    use super::*;
    use std::cell::Cell;
    #[derive(Clone, Copy, PartialEq)]
    pub(super) enum Mode {
        Threaded,
        Inline,
        Delayed,
        Expired,
    }
    thread_local! {
        static MODE: Cell<Mode> = const { Cell::new(Mode::Threaded) };
    }
    pub(super) fn scoped<T>(mode: Mode, f: impl FnOnce() -> T) -> T {
        struct Restore(Mode);
        impl Drop for Restore {
            fn drop(&mut self) {
                MODE.set(self.0);
            }
        }
        let _guard = Restore(MODE.replace(mode));
        f()
    }
    pub(super) fn time() -> Instant {
        let now = Instant::now();
        if MODE.get() == Mode::Expired {
            now + Duration::from_secs(6)
        } else {
            now
        }
    }
    pub(super) enum JoinHandle<T> {
        Threaded(thread::JoinHandle<T>),
        Inline(T, Cell<usize>),
    }
    impl<T> JoinHandle<T> {
        pub(super) fn is_finished(&self) -> bool {
            match self {
                Self::Threaded(t) => t.is_finished(),
                Self::Inline(_, pending) => {
                    let polls = pending.get();
                    pending.set(polls.saturating_sub(1));
                    polls == 0
                }
            }
        }
        pub(super) fn join(self) -> thread::Result<T> {
            match self {
                Self::Threaded(t) => t.join(),
                Self::Inline(value, _) => Ok(value),
            }
        }
    }
    pub(super) fn spawn<T: Send + 'static>(
        work: impl FnOnce() -> T + Send + 'static,
    ) -> JoinHandle<T> {
        match MODE.get() {
            Mode::Threaded => JoinHandle::Threaded(thread::spawn(work)),
            Mode::Inline => JoinHandle::Inline(work(), Cell::new(0)),
            Mode::Delayed | Mode::Expired => JoinHandle::Inline(work(), Cell::new(2)),
        }
    }
}

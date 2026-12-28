// The adapted owned() uses in-memory pipes, an inert job and a scripted
// child with no process handle. Only the controller can observe this report.
#[cfg(unix)]
pub(crate) use crate::trace_process::Report;
#[cfg(unix)]
use offline::{Child, Handle, THREADENTRY32, launch};
#[cfg(unix)]
mod offline {
    use super::*;
    use std::io::{self, Cursor};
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
    #[allow(non_snake_case)]
    #[derive(Default)]
    pub(super) struct THREADENTRY32 {
        pub dwSize: u32,
        pub th32OwnerProcessID: u32,
        pub th32ThreadID: u32,
    }
    #[allow(non_snake_case)]
    pub(super) struct Info {
        pub ActiveProcesses: u32,
    }
    // A synthetic thread table, followed by a bounded virtual clock. There
    // are no OS resources or child processes in this transcript.
    pub(super) struct Handle {
        mode: String,
        step: std::cell::Cell<usize>,
    }
    impl Handle {
        pub(super) fn new(child: &Child, kind: &str) -> Result<Self> {
            ensure!(child.mode != kind, "refused {kind}");
            Ok(Self {
                mode: child.mode.clone(),
                step: Default::default(),
            })
        }
        pub(super) fn next(&self, entry: &mut THREADENTRY32) -> u32 {
            assert_eq!(entry.dwSize, std::mem::size_of_val(entry) as u32);
            let rows: &[(u32, u32)] = match self.mode.as_str() {
                "no-threads" => &[],
                "foreign" => &[(88, 7)],
                "duplicate" => &[(99, 8), (99, 9)],
                _ => &[(88, 7), (99, 8), (77, 9)],
            };
            let i = self.step.get();
            assert!(i <= rows.len());
            self.step.set(i + 1);
            match rows.get(i) {
                Some(&(pid, tid)) => {
                    entry.dwSize = 0;
                    entry.th32OwnerProcessID = pid;
                    entry.th32ThreadID = tid;
                    1
                }
                None => 0,
            }
        }
        pub(super) fn complete(&self) -> bool {
            self.mode != "partial"
        }
        pub(super) fn resume(&self, tid: u32) -> u32 {
            assert_eq!(tid, 8);
            u32::from(self.mode != "resume")
        }
        pub(super) fn terminate(&self) -> bool {
            self.mode != "terminate"
        }
        pub(super) fn time(&self) -> usize {
            self.step.get()
        }
        pub(super) fn tick(&self) {
            assert!(self.time() < 2);
            self.step.set(self.time() + 1);
        }
        pub(super) fn query(&self) -> Info {
            Info {
                ActiveProcesses: u32::from(
                    self.mode == "retire" || (self.mode == "draining" && self.time() < 2),
                ),
            }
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
        pub(super) mode: String,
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
                "stopping" if !self.killed || self.polls == 2 => Ok(None),
                "stopping" => Ok(Some(Exit(JOB_TERMINATION_EXIT as i32))),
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
        if matches!(
            mode,
            "assign"
                | "job"
                | "snapshot"
                | "no-threads"
                | "foreign"
                | "duplicate"
                | "partial"
                | "thread"
                | "resume"
        ) {
            assert_eq!(r.creation_time_100ns, None);
            assert!(fs::read(stdout)?.is_empty());
            assert!(fs::read(stderr)?.is_empty());
        } else {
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
        // Expiration is reported for each pipe, even after the child exits.
        let expired = reader::scoped(reader::Mode::Expired, || {
            observe("ok", "pipe-clock", 6, false)
        })?;
        assert_eq!(
            expired.failure.as_deref(),
            Some("command pipes remain open; command pipes remain open")
        );
        assert!(!expired.cleanup_verified);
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
    fn offline_child_exit_after_stop_requires_the_final_poll_and_retirement() -> Result<()> {
        // No exit status is available during execution or on the first
        // poll after kill. Only the second retirement poll can supply it.
        let stopped = observe("stopping", "stop", 10, true)?;
        assert_eq!(stopped.exit, Some(i64::from(JOB_TERMINATION_EXIT)));
        assert!(stopped.stopped && stopped.cleanup_verified);
        assert_eq!(stopped.failure, None);
        let failed = observe("retire", "failed", 10, false)?;
        assert_eq!(failed.exit, Some(0));
        assert!(!failed.cleanup_verified);
        assert_eq!(
            failed.failure.as_deref(),
            Some("job retirement: job children remain active")
        );
        let poll = observe("wait", "failed", 10, false)?;
        assert!(!poll.cleanup_verified);
        assert_eq!(poll.exit, None);
        assert!(poll.failure.as_deref().is_some_and(
            |s| s.contains("child retirement failed: Err(") && s.contains("poll error")
        ));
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
    fn offline_job_requires_one_owned_thread_and_eventual_zero_accounting() -> Result<()> {
        let drained = observe("draining", "normal", 10, false)?;
        assert!(drained.qualifies(false));
        for (mode, expected) in [
            ("job", "refused job"),
            ("snapshot", "refused snapshot"),
            ("no-threads", "one suspended primary thread required"),
            ("foreign", "one suspended primary thread required"),
            ("duplicate", "one suspended primary thread required"),
            ("partial", "incomplete primary thread enumeration"),
            ("thread", "refused thread"),
            ("resume", "cannot resume owned primary thread"),
            ("retire", "job children remain active"),
            ("terminate", "terminate job"),
        ] {
            let failed = observe(mode, "failed", 10, false)?;
            assert!(!failed.cleanup_verified && !failed.qualifies(false));
            assert!(
                failed
                    .failure
                    .as_deref()
                    .is_some_and(|s| s.contains(expected)),
                "{mode}: {failed:?}"
            );
        }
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

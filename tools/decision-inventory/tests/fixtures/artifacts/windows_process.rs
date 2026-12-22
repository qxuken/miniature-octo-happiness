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
    pub(super) struct Child {
        pub stdout: Option<Cursor<Vec<u8>>>,
        pub stderr: Option<Cursor<Vec<u8>>>,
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
                "active" if !self.killed => Ok(None),
                "active" => Ok(Some(Exit(JOB_TERMINATION_EXIT as i32))),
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
            stderr: Some(Cursor::new(b"diag".to_vec())),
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

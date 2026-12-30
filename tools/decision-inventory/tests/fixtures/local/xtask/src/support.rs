// Keep the warning visible and let a test inspect just this thread's last
// failure without redirecting process-wide stderr.
#[cfg(all(test, unix))]
thread_local! {
    static RETIREMENT_WARNING: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}
#[cfg(all(test, unix))]
fn report_retirement(path: &Path, error: &anyhow::Error) {
    let warning = format!("xtask: could not retire {}: {error}", path.display());
    eprintln!("{warning}");
    RETIREMENT_WARNING.set(Some(warning));
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;

    #[test]
    fn windows_controller_capture_validates_the_command_before_private_execution() -> Result<()> {
        let dir = Scratch::new(&env::temp_dir(), "capture-script")?;
        let mut context = Run::new(dir.path().to_owned());
        context.env.clear();
        windows_controller(|| {
            assert_eq!(
                context.capture_private(&[]).unwrap_err().to_string(),
                "empty command"
            );
            assert!(context.commands.is_empty());
            assert_eq!(
                context.capture_private(&cmd(["ok"])).ok().as_deref(),
                Some(&b"sample"[..])
            );
            assert_eq!(context.commands, vec![serde_json::json!(["ok"])]);
        });
        assert_eq!(fs::read_dir(dir.path())?.count(), 0);
        Ok(())
    }

    #[test]
    fn active_scratch_retires_on_drop_but_explicit_keep_preserves_it() -> Result<()> {
        let owner = Scratch::new(&env::temp_dir(), "owner")?;
        for keep in [false, true] {
            let mut tmp = Scratch::new(owner.path(), "nested")?;
            let path = tmp.path().to_owned();
            if keep {
                tmp.keep();
            }
            drop(tmp);
            assert_eq!(path.exists(), keep);
        }
        assert_eq!(RETIREMENT_WARNING.take(), None);
        let invalid = Scratch::new(owner.path(), "already-retired")?;
        fs::remove_dir(invalid.path())?;
        let error = fs::metadata(invalid.path()).unwrap_err();
        let expected = format!(
            "xtask: could not retire {}: {error}",
            invalid.path().display()
        );
        drop(invalid);
        assert_eq!(RETIREMENT_WARNING.take(), Some(expected));
        Ok(())
    }

    #[test]
    fn fallback_capture_kills_and_waits_only_on_timeout() {
        let tmp = Scratch::new(&env::temp_dir(), "fallback").unwrap();
        let mut run = Run::new(tmp.path().to_owned());
        run.log_dir = Some(tmp.path().to_owned());
        for mode in ["done", "refused", "late", "pending"] {
            let (result, events) = shot::capture(&mut run, mode);
            assert_eq!(result.is_ok(), matches!(mode, "done" | "pending"));
            if mode == "late" {
                assert_eq!(events, ["start", "poll", "kill", "wait"]);
            } else if mode == "pending" {
                assert_eq!(events, ["start", "poll", "poll"]);
            } else {
                assert_eq!(events, ["start", "poll"]);
            }
        }
        assert_eq!(run.commands.len(), 4);
        assert_eq!(fs::read(tmp.path().join("checks.log")).ok(), Some(vec![]));
    }
    #[test]
    fn copied_tree_preserves_nested_contents_and_rejects_aliases_before_creation() {
        let dir = Scratch::new(&env::temp_dir(), "source-copy").unwrap();
        let root = dir.path().join("tree");
        let dest = dir.path().join("copy");
        fs::create_dir_all(root.join("nested")).unwrap();
        for file in ["manifest.json", "nested/one", "nested/two"] {
            fs::write(root.join(file), file).unwrap();
        }
        assert!(copy_qualification_tree(&root, &dest).is_ok());
        for file in ["manifest.json", "nested/one", "nested/two"] {
            assert_eq!(
                fs::read(dest.join(file)).ok().as_deref(),
                Some(file.as_bytes())
            );
        }
        let result = hash_tree(&dest);
        assert!(matches!(&result, Ok(tree) if tree.len() == 2), "{result:?}");
        let hashed = result.unwrap();
        assert!(!hashed.contains_key("manifest.json"));
        assert!(copy_qualification_tree(&root, &dest).is_err());
        let refused = dir.path().join("refused");
        std::os::unix::fs::symlink("two", root.join("nested/link")).unwrap();
        assert!(hash_tree(&root).is_err());
        assert!(copy_qualification_tree(&root, &refused).is_err());
        assert!(!refused.exists());
        assert_eq!(
            qualification_inventory(&root, &["nested"]).unwrap().len(),
            1
        );
    }
    #[test]
    fn private_output_stays_out_of_the_public_command_log() {
        let temp = Scratch::new(&env::temp_dir(), "capture-contract").unwrap();
        let root = temp.path();
        let mut run = Run::new(root.to_owned());
        run.env.clear();
        run.log_dir = Some(root.to_owned());
        let echo = |text: &str| cmd(["/bin/sh", "-c", text]);
        assert!(run.capture(&[]).is_err());
        assert_eq!(run.capture(&echo("printf 'public\\n'")).unwrap(), "public");
        assert_eq!(
            run.capture_private(&echo("printf internal")).unwrap(),
            b"internal"
        );
        assert!(run.capture_private(&echo("exit 2")).is_err());
        // A change bypassing the log can send the child output to the
        // harness. Keep the test verdict on a separate line in that case.
        run.status_in(&echo("printf 'item\\n'"), root).unwrap();
        assert!(run.status(&echo("exit 3")).is_err());
        assert_eq!(
            run.bounded_capture(&echo("printf bound"), 5.).unwrap(),
            "bound"
        );
        assert!(run.bounded_capture(&echo("exit 4"), 5.).is_err());
        assert_eq!(
            fs::read(root.join("checks.log")).unwrap(),
            b"public\nitem\nbound"
        );
        assert_eq!(run.commands.len(), 7);
    }
    #[test]
    fn platform_names_and_build_paths_are_independent_of_host_defaults() {
        for (p, name) in [
            (Platform::Mac, "libweekend_db.dylib"),
            (Platform::Linux, "libweekend_db.so"),
            (Platform::Windows, "weekend_db.dll"),
            (Platform::Other, "libweekend_db.so"),
        ] {
            assert_eq!(p.library(), name);
        }
        let mut run = Run::new(PathBuf::from("/project"));
        run.env.clear();
        assert_eq!(run.target(), Path::new("/project/target"));
        run.env.insert(path("CARGO_TARGET_DIR"), path("build"));
        assert_eq!(run.target(), Path::new("/project/build"));
        run.env.insert(path("CARGO_TARGET_DIR"), path("/build"));
        assert_eq!(run.target(), Path::new("/build"));
        let remove = [
            "RUSTFLAGS",
            "CARGO_BUILD_JOBS",
            "CARGO_PROFILE_TEST_DEBUG",
            "LLVM_PROFILE_FILE",
        ];
        for name in remove
            .into_iter()
            .chain(["PATH", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"])
        {
            run.env.insert(path(name), path("sample"));
        }
        let clean = cargo_build_env(&run.env);
        assert_eq!(clean.len(), 4);
        for key in ["RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "PATH"] {
            assert_eq!(clean[OsStr::new(key)], "sample");
        }
        assert_eq!(clean[OsStr::new("CARGO_INCREMENTAL")], "0");
    }
}

// Script the non-Unix fallback without executing the command. The capture
// path still creates, reads and closes its real scratch file.
#[cfg(all(test, unix))]
use shot::{Trial, fake};
#[cfg(all(test, unix))]
mod shot {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        io,
        os::unix::process::ExitStatusExt,
        process::ExitStatus,
    };
    thread_local! {
        static PLAN: Cell<Option<&'static str>> = const { Cell::new(None) };
        static LOG: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }
    pub(super) fn fake() -> bool {
        PLAN.get().is_some()
    }
    pub(super) struct Child(&'static str);
    pub(super) trait Trial {
        fn trial(&self) -> io::Result<Child>;
    }
    impl Trial for Command {
        fn trial(&self) -> io::Result<Child> {
            assert_eq!(self.get_program(), "fixture-tool");
            LOG.with_borrow_mut(|events| events.push("start"));
            Ok(Child(PLAN.get().unwrap()))
        }
    }
    pub(super) struct Clock;
    pub(super) fn time() -> Clock {
        Clock
    }
    impl Clock {
        pub(super) fn elapsed(&self) -> std::time::Duration {
            std::time::Duration::from_secs(2)
        }
    }
    impl Child {
        pub(super) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
            let polls = LOG.with_borrow_mut(|v| {
                v.push("poll");
                v.len()
            });
            assert!(polls <= 3, "unbounded poll");
            Ok(match self.0 {
                "pending" if polls == 2 => None,
                "pending" => Some(ExitStatus::from_raw(0)),
                "late" => None,
                "refused" => Some(ExitStatus::from_raw(256)),
                "done" => Some(ExitStatus::from_raw(0)),
                _ => unreachable!(),
            })
        }
        pub(super) fn kill(&mut self) -> io::Result<()> {
            LOG.with_borrow_mut(|v| v.push("kill"));
            Ok(())
        }
        pub(super) fn wait(&mut self) -> io::Result<()> {
            LOG.with_borrow_mut(|v| v.push("wait"));
            Ok(())
        }
    }
    pub(super) fn capture(
        run: &mut Run,
        mode: &'static str,
    ) -> (Result<String>, Vec<&'static str>) {
        assert!(PLAN.replace(Some(mode)).is_none());
        let result = run.bounded_capture(
            &cmd(["fixture-tool", mode]),
            if mode == "pending" { 3. } else { 1. },
        );
        PLAN.take();
        (result, LOG.take())
    }
}

// This switch belongs to private transcripts, independent of the compile
// target and the platform advertised by an individual command plan.
#[cfg(all(test, unix))]
thread_local! {
    static WINDOWS_CONTROLLER: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}
#[cfg(all(test, unix))]
pub(crate) fn win() -> bool {
    WINDOWS_CONTROLLER.get()
}
#[cfg(all(test, unix))]
pub(crate) fn windows_controller<T>(f: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            WINDOWS_CONTROLLER.set(self.0);
        }
    }
    let _restore = Restore(WINDOWS_CONTROLLER.replace(true));
    f()
}
#[cfg(all(test, unix))]
fn deadline() -> Option<std::time::Instant> {
    None
}

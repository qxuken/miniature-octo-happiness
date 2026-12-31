// Only the disposable test crate calls main with scripted dry runs.
thread_local! {
    static EXIT: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
    static TRACKED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

fn dry_cli() -> Cli {
    Cli::try_parse_from(["xtask", "clean", "--dry-run"]).unwrap()
}

fn dry_exit(code: i32) {
    assert_eq!(EXIT.replace(Some(code)), None);
}

impl Run {
    fn tracked(&mut self, args: &[OsString]) -> Result<String> {
        assert_eq!(args, cmd(["git", "ls-files", "-z"]));
        anyhow::ensure!(TRACKED.take() == Some(true), "no tracked files available");
        Ok("Cargo.toml\0".into())
    }
}

#[cfg(test)]
mod tests_local {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn dry_run_dispatch_reports_only_failed_commands() {
        for available in [true, false] {
            TRACKED.set(Some(available));
            main();
            assert_eq!(TRACKED.take(), None);
            assert_eq!(EXIT.take(), (!available).then_some(1));
        }
        let check = Cli::try_parse_from(["xtask", "check", "--skip-odin", "--dry-run"]).unwrap();
        assert!(execute(check).is_ok());
    }

    #[test]
    fn build_command_keeps_requested_flags_and_order() {
        for (release, features, all_features, target, expected) in [
            (
                true,
                Some("schema,replication"),
                false,
                Some("aarch64-apple-darwin"),
                &[
                    "--release",
                    "--features",
                    "schema,replication",
                    "--target",
                    "aarch64-apple-darwin",
                ][..],
            ),
            (false, None, true, None, &["--all-features"]),
            (false, None, false, None, &[]),
        ] {
            let flags = Build {
                release,
                features: features.map(String::from),
                all_features,
                target: target.map(String::from),
            }
            .command();
            let mut command = cmd(["cargo", "build", "--offline", "--locked", "--workspace"]);
            command.extend(expected.iter().map(OsString::from));
            assert_eq!(flags, command);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn offline_guest_dispatch_returns_before_normal_commands() {
        let guest = Cli {
            task: Task::QuotaGuest(quota_guest::Options { uid: 1001 }),
        };
        let result = execute(guest);
        assert_eq!(quota_guest::RECEIVED.take(), Some(1001));
        assert!(result.is_ok(), "{result:#?}");
        assert_eq!(TRACKED.take(), None);
    }
}

// The guest itself is Linux-only. Use a copyable opaque argument in the
// private macOS checkout so suppressing an if-let binding can fall through.
#[cfg(all(test, target_os = "macos"))]
mod quota_guest {
    #[derive(Clone, Copy, clap::Args)]
    pub(super) struct Options {
        pub(super) uid: u32,
    }
    thread_local! {
        pub(super) static RECEIVED: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    }
    pub(super) fn run(options: Options) -> anyhow::Result<()> {
        assert_eq!(RECEIVED.replace(Some(options.uid)), None);
        Ok(())
    }
}
#[cfg(all(test, target_os = "macos"))]
fn late_guest() -> Result<()> {
    anyhow::bail!("early guest dispatch was skipped")
}

// Vary only worker argument construction. Each fixture uses a transcript
// for the selected command. The rest of the process keeps its native OS.
thread_local! {
    static LINUX_ARGS: std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(target_os="linux")) };
}
fn linux_args() -> bool {
    LINUX_ARGS.get()
}

fn expect_filesystem_args(args: &[OsString], output: &std::path::Path) {
    let expected = if linux_args() {
        let mut cmd = cmd(["findmnt", "-T"]);
        cmd.push(output.as_os_str().into());
        cmd.extend(crate::support::cmd(["-n", "-o", "FSTYPE,SOURCE,TARGET"]));
        cmd
    } else {
        let mut cmd = cmd(["df", "-P"]);
        cmd.push(output.as_os_str().into());
        cmd
    };
    assert_eq!(args, expected);
}

#[cfg(unix)]
fn expect_filesystem_receipt(proof: &serde_json::Value, path: &std::path::Path) {
    let rows: Vec<_> = proof["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["name"] == "filesystem")
        .collect();
    assert_eq!(rows.len(), 1);
    let argv: Vec<_> = rows[0]["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| OsString::from(v.as_str().unwrap()))
        .collect();
    expect_filesystem_args(&argv, path);
}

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
}

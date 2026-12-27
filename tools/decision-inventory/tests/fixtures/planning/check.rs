#[cfg(unix)]
thread_local! {
    static PLAN: std::cell::Cell<Option<String>> = const { std::cell::Cell::new(None) };
}

#[cfg(unix)]
fn planned(text: String) {
    println!("{text}");
    PLAN.set(Some(text));
}

#[cfg(test)]
mod tests_planning {
    use super::*;
    #[test]
    fn unsupported_linux_arch_still_runs_memory_and_threads_but_never_file() {
        let commands = |platform, arch: &str| {
            profile(
                Path::new("repo"),
                Path::new("target"),
                platform,
                arch,
                true,
                OsStr::new("xtask"),
                Path::new("scratch"),
                false,
            )
            .into_iter()
            .filter(|row| row[0] == "cc")
            .map(|row| row.last().unwrap().clone())
            .collect::<Vec<_>>()
        };
        let all = ["c-memory", "c-threads", "c-file"]
            .map(|name| path(Path::new("target/debug").join(name)));
        assert_eq!(commands(Platform::Linux, "riscv64"), all[..2]);
        assert_eq!(commands(Platform::Mac, "other"), all);
        for arch in ["aarch64", "x86_64"] {
            assert_eq!(commands(Platform::Linux, arch), all);
        }
    }

    #[test]
    fn dry_run_never_invokes_a_command_or_creates_build_outputs() {
        let tmp = Scratch::new(&std::env::temp_dir(), "dry-run").unwrap();
        let root = tmp.path();
        let mut runner = Run::new(root.to_owned());
        runner.env.insert(path("PATH"), path(root.join("missing")));
        runner
            .env
            .insert(path("CARGO_TARGET_DIR"), path("relative target"));
        for platform in [Platform::Mac, Platform::Linux, Platform::Windows] {
            run(&mut runner, platform, false, true).unwrap();
            #[cfg(unix)]
            {
                let commands: Vec<Vec<String>> =
                    serde_json::from_str(&PLAN.take().unwrap()).unwrap();
                let tests = commands
                    .iter()
                    .filter(|args| {
                        args.first().is_some_and(|a| a == "cargo")
                            && args.get(1).is_some_and(|a| a == "test")
                    })
                    .collect::<Vec<_>>();
                assert_eq!(
                    tests,
                    [
                        &[
                            "cargo",
                            "test",
                            "--offline",
                            "--workspace",
                            "--all-features"
                        ][..],
                        &[
                            "cargo",
                            "test",
                            "--offline",
                            "--workspace",
                            "--all-features",
                            "--release"
                        ][..],
                    ]
                );
            }
            assert!(runner.commands.is_empty());
            assert_eq!(std::fs::read_dir(root).unwrap().count(), 0);
        }
    }
}

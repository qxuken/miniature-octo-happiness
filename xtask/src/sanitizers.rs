use crate::{
    assurance::{self, Campaign},
    instrumentation::environment,
    support::{Run, cmd, path, sha},
};
use anyhow::{Context, Result, ensure};
use clap::{Args, ValueEnum};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Kind {
    Address,
    Thread,
}
impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Address => "address",
            Self::Thread => "thread",
        }
    }
}
#[derive(Debug, Args)]
pub struct Options {
    #[arg(value_enum)]
    pub kind: Kind,
    #[arg(long, default_value = "nightly")]
    pub toolchain: String,
    #[arg(long)]
    pub target: Option<String>,
    #[arg(long)]
    pub output: Option<PathBuf>,
    /// Use an explicit Darwin arm64 ThreadSanitizer runtime for this diagnostic.
    #[arg(long, requires = "runtime_sha256")]
    pub runtime: Option<PathBuf>,
    #[arg(long, requires = "runtime")]
    pub runtime_sha256: Option<String>,
}

fn runtime_flags(runtime: &Path, pin: &str, flags: &mut Vec<String>) -> Result<()> {
    let file = runtime
        .to_str()
        .context("non-UTF-8 ThreadSanitizer runtime path")?;
    let parent = runtime
        .parent()
        .and_then(Path::to_str)
        .context("runtime parent path")?;
    ensure!(
        runtime
            .file_name()
            .is_some_and(|name| name == "libclang_rt.tsan_osx_dynamic.dylib")
            && !file.contains([',', '\u{1f}'])
            && runtime.is_file()
            && sha(runtime)? == pin,
        "invalid path or SHA-256 mismatch for the Darwin ThreadSanitizer runtime"
    );
    flags.extend([
        "-Zexternal-clangrt".to_owned(),
        format!("-Clink-arg={file}"),
        format!("-Clink-arg=-Wl,-rpath,{parent}"),
    ]);
    Ok(())
}

fn calibrate_runtime(
    campaign: &mut Campaign<'_>,
    toolchain: &str,
    target: &str,
    build: &Path,
    runtime: &Path,
) -> Result<()> {
    let runtime_path = runtime.to_str().context("non-UTF-8 runtime path")?;
    let source = campaign.output.join("runtime-control");
    fs::create_dir(&source)?;
    fs::write(
        source.join("main.rs"),
        include_str!("../../tools/macos-tsan/calibration.rs"),
    )?;
    let manifest = source.join("Cargo.toml");
    fs::write(
        &manifest,
        r#"[package]
name = "macos-tsan-calibration"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[[bin]]
name = "macos-tsan-calibration"
path = "main.rs"
"#,
    )?;
    fs::write(
        source.join("Cargo.lock"),
        r#"version = 4

[[package]]
name = "macos-tsan-calibration"
version = "0.0.0"
"#,
    )?;
    let mut args = cmd([
        "cargo",
        toolchain,
        "build",
        "--locked",
        "-Zbuild-std",
        "--target",
        target,
        "--manifest-path",
    ]);
    args.push(path(&manifest));
    campaign.command(args, "runtime-calibration-build", None, 300.)?;
    let binary = build.join(target).join("debug/macos-tsan-calibration");
    let expected = "WARNING: ThreadSanitizer: data race";
    campaign
        .env
        .insert("DYLD_PRINT_LIBRARIES".into(), "1".into());
    for (case, marker) in [
        ("errno-reuse", None),
        ("race", Some(expected)),
        ("errno-race", Some(expected)),
    ] {
        let name = format!("runtime-{case}");
        calibration_case(
            campaign,
            vec![path(&binary), path(case)],
            &name,
            runtime_path,
            marker,
        )?;
    }
    campaign
        .env
        .remove(std::ffi::OsStr::new("DYLD_PRINT_LIBRARIES"));
    campaign.evidence["runtime_calibration_sha256"] = json!(sha(&binary)?);
    Ok(())
}

fn calibration_matches(stderr: &str, runtime: &str, marker: Option<&str>) -> bool {
    let loaded = stderr.lines().any(|line| {
        line.starts_with("dyld[")
            && line
                .split_once("> ")
                .is_some_and(|(_, path)| path == runtime)
    });
    let diagnostic = match marker {
        Some(expected) => stderr.contains(expected) && stderr.contains("write_volatile"),
        None => !stderr.contains("ThreadSanitizer: data race"),
    };
    loaded && diagnostic
}

fn workspace_command(kind: Kind, toolchain: &str, target: &str) -> (Vec<std::ffi::OsString>, f64) {
    let mut args = cmd([
        "cargo",
        toolchain,
        "test",
        "--locked",
        "-Zbuild-std",
        "--workspace",
        "--all-features",
        "--target",
        target,
    ]);
    let timeout = match kind {
        Kind::Thread => {
            // Proof replay repeatedly hashes large fixtures and the runner itself.
            // Keep TSan on sha2 and leave all workspace crates in debug mode.
            args.extend(cmd(["--config", "profile.test.package.sha2.opt-level=3"]));
            45. * 60.
        }
        Kind::Address => 1200.,
    };
    (args, timeout)
}

pub fn run(run: &Run, options: Options) -> Result<()> {
    let output = options.output.unwrap_or_else(|| {
        PathBuf::from(format!("target/sanitizer-{}-evidence", options.kind.name()))
    });
    let mut c = Campaign::new(
        run,
        &output,
        "Workspace sanitizer with instrumented std, including xtask; diagnostic artifact only",
    )?;
    let result = (|| {
        let toolchain = format!("+{}", options.toolchain);
        let version = c.command(
            cmd(["rustc", &toolchain, "-vV"]),
            "rustc-version",
            None,
            30.,
        )?;
        let host = assurance::host(&version)?;
        let target = options.target.as_deref().unwrap_or(host);
        c.evidence["rustc"] = json!(version);
        let mut flags = vec![format!("-Zsanitizer={}", options.kind.name())];
        let runtime = if let Some(file) = &options.runtime {
            ensure!(
                cfg!(target_os = "macos")
                    && matches!(options.kind, Kind::Thread)
                    && host == "aarch64-apple-darwin"
                    && target == host,
                "external ThreadSanitizer runtime requires native macOS arm64"
            );
            let file = dunce::canonicalize(file)?;
            let pin = options
                .runtime_sha256
                .as_deref()
                .context("missing runtime SHA-256")?;
            runtime_flags(&file, pin, &mut flags)?;
            c.evidence["runtime"] = json!({"path":file,"sha256":pin});
            Some((file, pin))
        } else {
            None
        };
        let build = run
            .root
            .join(format!("target/sanitizer-{}", options.kind.name()));
        c.env = environment(&run.env, &build, &flags);
        if let Some((file, _)) = &runtime {
            c.env
                .retain(|key, _| !key.to_string_lossy().starts_with("DYLD_"));
            calibrate_runtime(&mut c, &toolchain, target, &build, file)?;
        }
        let (args, timeout) = workspace_command(options.kind, &toolchain, target);
        c.command(args, "workspace", None, timeout)?;
        if let Some((file, pin)) = runtime {
            ensure!(
                sha(&file)? == pin,
                "external ThreadSanitizer runtime changed during tests"
            );
        }
        Ok(())
    })();
    c.finish(result)
}

fn calibration_case(
    campaign: &mut Campaign<'_>,
    args: Vec<std::ffi::OsString>,
    name: &str,
    runtime: &str,
    marker: Option<&str>,
) -> Result<()> {
    if marker.is_some() {
        // Darwin normally raises SIGABRT on a report. Require an ordinary,
        // exact exit instead, so a crash cannot satisfy the negative control.
        const RACE_EXIT: i32 = 66;
        let key = path("TSAN_OPTIONS");
        campaign.env.insert(
            key.clone(),
            path(format!("abort_on_error=0:exitcode={RACE_EXIT}")),
        );
        let result = campaign.command_exit(args, name, RACE_EXIT, 30.);
        // The sanitizer environment strips inherited overrides. Leave the
        // workspace and the clean control on the runtime's default policy.
        campaign.env.remove(&key);
        result?;
    } else {
        campaign.command(args, name, None, 30.)?;
    }
    let stderr = fs::read_to_string(campaign.output.join(format!("{name}.stderr.log")))?;
    ensure!(
        calibration_matches(&stderr, runtime, marker),
        "unexpected loaded runtime or diagnostic for {name}"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deliberate_races_require_a_controlled_exit_and_diagnostic() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "tsan-control")?;
        let run = Run::new(tmp.path().to_owned());
        let mut campaign = Campaign::detached(&run, &tmp.path().join("reports"), "TSan")?;
        campaign.env.remove(std::ffi::OsStr::new("TSAN_OPTIONS"));
        let marker = "WARNING: ThreadSanitizer: data race";
        let runtime = "/fixture/runtime";
        for (name, expected, code, warning, accepted) in [
            ("clean", None, 0, "", true),
            ("bad-clean-exit", None, 66, "", false),
            ("race", Some(marker), 66, marker, true),
            ("wrong-exit", Some(marker), 1, marker, false),
            ("missing-warning", Some(marker), 66, "", false),
            ("unexpected-race", None, 0, marker, false),
        ] {
            let options = if expected.is_some() {
                "abort_on_error=0:exitcode=66"
            } else {
                ""
            };
            let script = format!(
                r#"test "$TSAN_OPTIONS" = "{options}" || exit 7
echo 'dyld[12]: <uuid> {runtime}' >&2
echo '{warning} write_volatile' >&2
exit {code}"#
            );
            let result = calibration_case(
                &mut campaign,
                cmd(["sh", "-c", &script]),
                name,
                runtime,
                expected,
            );
            assert_eq!(result.is_ok(), accepted, "{name}: {result:?}");
            assert!(
                !campaign
                    .env
                    .contains_key(std::ffi::OsStr::new("TSAN_OPTIONS"))
            );
        }
        Ok(())
    }

    #[test]
    fn calibration_binds_the_loader_and_expected_diagnostic() {
        let runtime = "/tmp/dir with spaces/runtime.dylib";
        let load = format!("dyld[12]: <uuid> {runtime}");
        let race = "WARNING: ThreadSanitizer: data race";
        let trace = format!("{race}\n    #0 write_volatile");
        for (line, accepted) in [
            (load.clone(), true),
            (load.replace("dyld[", "other["), false),
            (load.replace("> ", ":"), false),
            (format!("{load}.old"), false),
        ] {
            assert_eq!(calibration_matches(&line, runtime, None), accepted);
            assert_eq!(
                calibration_matches(&format!("{line}\n{trace}"), runtime, Some(race)),
                accepted
            );
        }
        assert!(!calibration_matches(
            &format!("{load}\n{trace}"),
            runtime,
            None
        ));
        for fragment in ["write_volatile", race, ""] {
            assert!(!calibration_matches(
                &format!("{load}\n{fragment}"),
                runtime,
                Some(race)
            ));
        }
        assert!(calibration_matches(
            &format!("other\n{load}\n{trace}"),
            runtime,
            Some(race)
        ));
    }

    #[test]
    fn workspace_profiles_keep_scope_flags_and_deadlines() {
        let base = cmd([
            "cargo",
            "+pinned",
            "test",
            "--locked",
            "-Zbuild-std",
            "--workspace",
            "--all-features",
            "--target",
            "native",
        ]);
        assert_eq!(Kind::Address.name(), "address");
        assert_eq!(Kind::Thread.name(), "thread");
        assert_eq!(
            workspace_command(Kind::Address, "+pinned", "native"),
            (base.clone(), 1200.)
        );
        let mut thread = base;
        thread.extend(cmd(["--config", "profile.test.package.sha2.opt-level=3"]));
        assert_eq!(
            workspace_command(Kind::Thread, "+pinned", "native"),
            (thread, 2700.)
        );
    }
}

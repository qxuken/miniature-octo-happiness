//! Recheck a Unix worker from its saved process reports and both streams.
use super::{Case, FIXTURE, command, parse_inventory, select_cases, test_verdict};
use crate::{
    assurance,
    supervise::Report,
    support::{Run, sha},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path};

pub(crate) fn source(run: &Run, revision: &str) -> Result<Value> {
    let git = |args: &[&str]| -> Result<String> {
        let out = std::process::Command::new("git")
            .current_dir(&run.root)
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .args(args)
            .output()?;
        ensure!(out.status.success(), "Git identity lookup failed");
        Ok(String::from_utf8(out.stdout)?)
    };
    ensure!(
        git(&["rev-parse", "HEAD"])?.trim() == revision
            && git(&["status", "--porcelain", "--untracked-files=all"])?.is_empty(),
        "run from a clean checkout of the planned commit"
    );
    ensure!(
        fs::read_to_string(run.root.join("xtask/tests/mutations.json"))? == FIXTURE,
        "rebuild xtask for this registry"
    );
    let mut copied = serde_json::Map::new();
    let files = git(&["ls-tree", "-r", "--name-only", "-z", revision])?;
    for name in files.split_terminator('\0') {
        let file = run.root.join(name);
        ensure!(
            file.symlink_metadata()?.is_file(),
            "expected regular input {name}"
        );
        copied.insert(name.to_owned(), json!(sha(&file)?));
    }
    let rustc = std::process::Command::new("rustc")
        .args(["+1.100.0", "-vV"])
        .output()?;
    ensure!(rustc.status.success(), "cannot identify Rust 1.100.0");
    let compiler = String::from_utf8(rustc.stdout)?;
    ensure!(compiler.starts_with("rustc 1.100.0 "), "unexpected rustc");
    Ok(json!({"source":revision, "copied_source_sha256":copied,
        "source_hashes":assurance::snapshot(&run.root)?, "rustc":compiler.trim_end(),
        "runner_sha256":sha(&std::env::current_exe()?)?}))
}

struct Logs<'a> {
    dir: &'a Path,
    commands: std::slice::Iter<'a, Value>,
}
impl Logs<'_> {
    fn check(&mut self, label: &str, argv: Value, mutant: bool) -> Result<Report> {
        let row = self.commands.next().context("missing stage")?;
        let report: Value =
            serde_json::from_slice(&fs::read(self.dir.join(format!("{label}.process.json")))?)?;
        ensure!(
            row["name"] == label
                && row["argv"] == argv
                && row["passed"] == true
                && row["invocation_error"].is_null()
                && row["supervision"] == report
                && row["exit_code"] == report["returncode"],
            "stage mismatch {label}"
        );
        let p: Report = serde_json::from_value(report)?;
        ensure!(
            p.pid.is_some_and(|v| v > 0)
                && !p.cancelled
                && !p.stopped
                && !p.timed_out
                && if mutant {
                    p.exited_with_error(101)
                } else {
                    p.success()
                },
            "invalid process outcome {label}"
        );
        for (stream, len) in [("stdout", p.stdout_bytes), ("stderr", p.stderr_bytes)] {
            let name = format!("{label}.{stream}.log");
            ensure!(
                row[stream] == name && fs::metadata(self.dir.join(name))?.len() == len,
                "bad {stream} for {label}"
            );
        }
        Ok(p)
    }

    fn test(&mut self, c: &Case, args: &[String], mutant: bool) -> Result<()> {
        let label = if mutant {
            c.name.clone()
        } else {
            format!("{}-baseline", c.name)
        };
        if mutant {
            let row = self
                .commands
                .as_slice()
                .first()
                .context("missing mutation stage")?;
            let marker = c.exact_test.as_ref().map_or_else(
                || "test result: FAILED".to_owned(),
                |test| format!("test {test} ... FAILED"),
            );
            ensure!(
                row["expected_assertion"] == marker
                    && row["expected_assertion_stream"] == "stdout"
                    && row["expected_exit"] == 101,
                "wrong expected outcome {label}"
            );
        }
        let p = self.check(&label, json!(args), mutant)?;
        ensure!(
            test_verdict(c, &p, self.dir, &label, mutant)?,
            "invalid test verdict for {label}"
        );
        Ok(())
    }
}

pub(crate) struct Replay<'a> {
    pub source: Value,
    pub host: &'a str,
    pub registry: &'a str,
    pub hosted: bool,
}
impl Replay<'static> {
    pub fn local(source: Value) -> Self {
        Self {
            source,
            host: std::env::consts::OS,
            registry: FIXTURE,
            hosted: false,
        }
    }
}

pub(crate) fn replay(dir: &Path, input: &Replay<'_>, list: &str, release: bool) -> Result<()> {
    let source = &input.source;
    let evidence: Value = serde_json::from_slice(&fs::read(dir.join("evidence.json"))?)?;
    ensure!(
        evidence["passed"] == true
            && evidence["dirty"] == false
            && evidence["cancelled"] == false
            && evidence["error"].is_null()
            && evidence["git_identity_available"] == true
            && evidence["profile"] == if release { "release" } else { "debug" },
        "incomplete or wrong profile"
    );
    for (key, value) in source.as_object().context("worker identity")? {
        ensure!(evidence[key] == *value, "worker identity changed at {key}");
    }
    let host = input.host;
    let names: Vec<_> = list.lines().collect();
    let wanted: BTreeSet<_> = names.iter().copied().collect();
    let cases: Vec<_> = select_cases(&parse_inventory(input.registry)?.cases, &[], host)
        .into_iter()
        .filter(|c| wanted.contains(c.name.as_str()))
        .collect();
    ensure!(
        !cases.is_empty()
            && cases
                .iter()
                .map(|c| c.name.as_str())
                .eq(names.iter().copied()),
        "wrong registry order or platform"
    );
    ensure!(
        evidence["selection"]
            == json!({"host_os":host,"prefixes":[],"shard_index":0,"shard_count":1,
        "matching_cases":names,"selected_cases":names}),
        "case selection mismatch"
    );
    let commands = evidence["commands"].as_array().context("commands")?;
    let cwd = |i: usize| {
        commands
            .get(i)
            .and_then(|row| row["cwd"].as_str())
            .context("missing cwd")
    };
    let (root, copy) = (cwd(0)?, cwd(4)?);
    ensure!(
        root != copy
            && if input.hosted {
                Path::new(root).is_absolute()
                    && copy == format!("{root}/target/r1/mutations/source")
            } else {
                Path::new(copy).ends_with("worker/source")
            }
            && commands
                .iter()
                .enumerate()
                .all(|(i, row)| row["cwd"] == if i < 4 { root } else { copy }),
        "inconsistent isolated checkout"
    );
    let mut logs = Logs {
        dir,
        commands: commands.iter(),
    };
    for (label, args) in [
        ("source", json!(["git", "rev-parse", "HEAD"])),
        ("dirty", json!(["git", "status", "--porcelain"])),
        ("rustc-version", json!(["rustc", "+1.100.0", "-vV"])),
        (
            "git-source",
            json!([
                "git",
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z"
            ]),
        ),
    ] {
        logs.check(label, args, false)?;
    }
    let log = |name: &str| fs::read_to_string(dir.join(format!("{name}.stdout.log")));
    ensure!(
        log("source")?.trim_end() == source["source"]
            && log("dirty")?.is_empty()
            && log("rustc-version")?.trim_end() == source["rustc"],
        "source or toolchain output mismatch"
    );
    let files = log("git-source")?;
    ensure!(
        files
            .split_terminator('\0')
            .eq(source["copied_source_sha256"]
                .as_object()
                .context("files")?
                .keys()
                .map(String::as_str)),
        "file list mismatch"
    );
    let mut seen = BTreeSet::new();
    for c in &cases {
        let args = command(c, Some("1.100.0"), release);
        if seen.insert(args.clone()) {
            logs.test(c, &args, false)?;
        }
    }
    let results = evidence["results"].as_array().context("results")?;
    ensure!(results.len() == cases.len(), "result count mismatch");
    for (c, result) in cases.iter().zip(results) {
        let args = command(c, Some("1.100.0"), release);
        let mut expected = json!(c);
        expected["caught"] = json!(true);
        expected["command"] = json!(args);
        ensure!(&expected == result, "case result mismatch {}", c.name);
        let mut clean = vec![
            "cargo",
            "+1.100.0",
            "clean",
            "--offline",
            "--locked",
            "-p",
            &c.package,
        ];
        if let Some(path) = &c.manifest {
            clean.extend(["--manifest-path", path.to_str().context("manifest")?]);
        }
        logs.check(&format!("{}-clean", c.name), json!(clean), false)?;
        logs.test(c, &args, true)?;
        logs.check(&format!("{}-restore-clean", c.name), json!(clean), false)?;
    }
    ensure!(logs.commands.next().is_none(), "unexpected worker stage");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn recheck_requires_matching_command_streams_and_exact_exit_reason() {
        let temp = Scratch::new(&std::env::temp_dir(), "receipt").unwrap();
        let dir = temp.path();
        let p = json!({"pid":42,"returncode":101,"elapsed_seconds":1.0,
            "failure":"child exit Some(101)","cleanup_failure":null,"timed_out":false,"cancelled":false,
            "stdout_bytes":4,"stderr_bytes":0,"rss_samples_kib":[],"sampled_peak_rss_kib":0,
            "cleanup_verified":true,"owned_descendants":[]});
        fs::write(dir.join("case.stdout.log"), "test").unwrap();
        fs::write(dir.join("case.stderr.log"), "").unwrap();
        let check = |report: &Value, saved: &Value, args: Value| {
            fs::write(dir.join("case.process.json"), saved.to_string()).unwrap();
            let row = json!({"name":"case","passed":true,"argv":args,"exit_code":101,
                "stdout":"case.stdout.log","stderr":"case.stderr.log","supervision":report});
            Logs {
                dir,
                commands: std::slice::from_ref(&row).iter(),
            }
            .check("case", json!(["test"]), true)
        };
        assert!(check(&p, &p, json!(["test"])).is_ok());
        assert!(check(&p, &p, json!(["other"])).is_err());
        for (key, value) in [
            ("cleanup_verified", json!(false)),
            ("failure", json!("compiler failed")),
            ("stopped", json!(true)),
            ("timed_out", json!(true)),
            ("cancelled", json!(true)),
            ("returncode", json!(0)),
            ("stdout_bytes", json!(3)),
            ("stderr_bytes", json!(1)),
        ] {
            let mut altered = p.clone();
            altered[key] = value;
            assert!(check(&p, &altered, json!(["test"])).is_err(), "{key}");
            assert!(check(&altered, &altered, json!(["test"])).is_err(), "{key}");
        }
    }
}

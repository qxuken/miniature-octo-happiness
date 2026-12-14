//! Safe guard mutations in an owned source copy. Compilation failures, empty
//! selections and supervision failures never count as a detected mutant.
use crate::support::{Run, sha};
#[cfg(unix)]
use crate::support::{cmd, path};
#[cfg(unix)]
use crate::{
    assurance::{self, Campaign},
    instrumentation,
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path, PathBuf},
};
#[cfg(unix)]
const FIXTURE: &str = include_str!("../tests/mutations.json");
#[cfg(windows)]
const FIXTURE: &str = include_str!("../tests/mutations-windows.json");
#[cfg(unix)]
pub(crate) mod preview;
#[cfg(any(windows, unix))]
#[path = "mutations_windows.rs"]
mod windows;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum CaseOs {
    Linux,
    Macos,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    file: PathBuf,
    old: String,
    new: String,
    test: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    exact_test: Option<String>,
    target: String,
    occurrence: usize,
    matches: Option<usize>,
    package: String,
    manifest: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    os: Option<CaseOs>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventory {
    source_commit: String,
    source_sha256: String,
    cases: Vec<Case>,
}
#[derive(Debug, Args)]
pub struct Options {
    #[arg(long = "case")]
    pub prefixes: Vec<String>,
    #[arg(long)]
    pub list: bool,
    /// Require exactly the listed case names after applying platform and prefix filters.
    #[arg(long)]
    pub cases_file: Option<PathBuf>,
    /// Select a single Windows profile (the standalone default still runs both).
    #[cfg(windows)]
    #[arg(long, value_enum)]
    pub profile: Option<Profile>,
    #[arg(long)]
    pub output: Option<PathBuf>,
    #[arg(long)]
    pub toolchain: Option<String>,
    /// Use optimized tests on Unix (Windows already qualifies both profiles).
    #[arg(long)]
    pub release: bool,
    /// Zero-based Unix shard within the prefix-filtered registry.
    #[arg(long, default_value_t = 0)]
    pub shard_index: usize,
    /// Number of disjoint Unix shards; defaults to the complete selection.
    #[arg(long, default_value_t = 1)]
    pub shard_count: usize,
}
#[cfg(windows)]
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Profile {
    Debug,
    Release,
}

fn exact_cases(cases: Vec<Case>, file: Option<&Path>) -> Result<Vec<Case>> {
    let Some(file) = file else { return Ok(cases) };
    let text = fs::read_to_string(file)?;
    let mut names = BTreeSet::new();
    for name in text.lines() {
        ensure!(
            !name.is_empty() && names.insert(name),
            "empty or duplicate case in selection"
        );
    }
    ensure!(!names.is_empty(), "empty case file");
    let selected: Vec<_> = cases
        .into_iter()
        .filter(|c| names.remove(c.name.as_str()))
        .collect();
    ensure!(names.is_empty(), "unknown or ineligible cases: {names:?}");
    Ok(selected)
}
fn parse_inventory(fixture: &str) -> Result<Inventory> {
    let data: Inventory = serde_json::from_str(fixture)?;
    ensure!(
        !data.source_commit.is_empty() && data.source_sha256.len() == 64,
        "mutation fixture provenance"
    );
    let mut names = BTreeSet::new();
    for c in &data.cases {
        ensure!(
            names.insert(&c.name)
                && !c.name.is_empty()
                && c.name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-'),
            "invalid or duplicate mutation name"
        );
        ensure!(
            !c.file.as_os_str().is_empty()
                && c.file
                    .components()
                    .all(|p| matches!(p, Component::Normal(_)))
                && c.file.extension().is_some_and(|s| s == "rs"),
            "unsafe source path"
        );
        ensure!(
            !c.old.is_empty()
                && c.old != c.new
                && c.occurrence > 0
                && c.matches.is_none_or(|n| n > 0)
                && matches!(
                    c.target.as_str(),
                    "--lib" | "--test" | "--bin" | "--bins" | "--example"
                )
                && match (&c.manifest, c.package.as_str()) {
                    (
                        None,
                        "weekend-db" | "weekend-db-typed" | "weekend-db-macros" | "study-peer"
                        | "write-coordinator" | "weekend-replicate" | "weekend-tasks" | "xtask",
                    ) => true,
                    (Some(manifest), "weekend-decision-inventory") =>
                        manifest == Path::new("tools/decision-inventory/Cargo.toml"),
                    (Some(manifest), "weekend-sqlite-baseline") =>
                        manifest == Path::new("tools/sqlite-baseline/Cargo.toml"),
                    (Some(manifest), "weekend-db-fuzz") => manifest == Path::new("fuzz/Cargo.toml"),
                    _ => false,
                }
                && !c.test.is_empty(),
            "invalid mutation contract"
        );
        ensure!(
            c.exact_test.as_deref().is_none_or(|name| {
                (matches!(c.target.as_str(), "--test" | "--bin" | "--example")
                    || (c.target == "--lib" && c.test == name))
                    && name.split("::").all(|part| {
                        !part.is_empty()
                            && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    })
            }),
            "invalid exact test for {}",
            c.name
        );
    }
    ensure!(!data.cases.is_empty(), "empty mutation inventory");
    Ok(data)
}
fn inventory() -> Result<Inventory> {
    parse_inventory(FIXTURE)
}
const TEST_MARKER: &str = "#[cfg(test)]\nmod ";
fn split_source(original: &str) -> (&str, Option<&str>) {
    let marker = TEST_MARKER;
    // An external `mod tests;` does not end production source. Only an inline
    // test module owns the remaining body in the supported source layout.
    let boundary = original.match_indices(marker).find_map(|(at, _)| {
        let tail = &original[at + marker.len()..];
        tail.find(['{', ';'])
            .filter(|end| tail.as_bytes()[*end] == b'{')
            .map(|_| at)
    });
    boundary.map_or((original, None), |at| {
        (&original[..at], Some(&original[at + marker.len()..]))
    })
}
fn apply(case: &Case, original: &str) -> Result<String> {
    let (production, tests) = split_source(original);
    let parts: Vec<_> = production.split(&case.old).collect();
    let expected = case
        .matches
        .unwrap_or(if case.file == Path::new("src/storage/mod.rs") {
            2
        } else {
            1
        });
    ensure!(
        parts.len() == expected + 1 && case.occurrence < parts.len(),
        "source expression changed for {}: expected {expected}, found {}",
        case.name,
        parts.len() - 1
    );
    let n = case.occurrence;
    let mut out = parts[..n].join(&case.old);
    out.push_str(&case.new);
    out.push_str(&parts[n..].join(&case.old));
    if let Some(tests) = tests {
        out.push_str(TEST_MARKER);
        out.push_str(tests);
    }
    Ok(out)
}
fn command(case: &Case, toolchain: Option<&str>, release: bool) -> Vec<String> {
    let mut args = vec!["cargo".into()];
    if let Some(t) = toolchain {
        args.push(format!("+{t}"));
    }
    args.extend(
        [
            "test",
            "--offline",
            "--locked",
            "-p",
            &case.package,
            "--all-features",
            &case.target,
            &case.test,
        ]
        .into_iter()
        .map(str::to_owned),
    );
    if release {
        args.push("--release".into());
    }
    if let Some(manifest) = &case.manifest {
        args.extend([
            "--manifest-path".into(),
            manifest.to_string_lossy().into_owned(),
        ]);
    }
    if let Some(test) = &case.exact_test {
        if case.target != "--lib" {
            args.push(test.clone());
        }
        args.extend(["--".into(), "--exact".into()]);
    }
    args
}
fn exact_test_result(log: &str, test: &str, outcome: &str) -> bool {
    let progress = format!("test {test} has been running for over 60 seconds");
    let mut results = log
        .lines()
        .filter(|line| line.starts_with("running ") || line.starts_with("test "))
        .enumerate()
        // Only the slot between the single-test heading and its result is optional.
        .filter(|(index, line)| *index != 1 || *line != progress)
        .map(|(_, line)| line);
    let expected = format!("test {test} ... {outcome}");
    if results.next() != Some("running 1 test") || results.next() != Some(expected.as_str()) {
        return false;
    }
    let Some(summary) = results.next() else {
        return false;
    };
    let prefix = match outcome {
        "ok" => "test result: ok. 1 passed; 0 failed; ",
        "FAILED" => "test result: FAILED. 0 passed; 1 failed; ",
        _ => return false,
    };
    let suffix = regex::Regex::new(
        r"^0 ignored; 0 measured; [0-9]+ filtered out; finished in [0-9]+(?:\.[0-9]+)?s$",
    )
    .unwrap();
    results.next().is_none()
        && summary
            .strip_prefix(prefix)
            .is_some_and(|s| suffix.is_match(s))
}
#[cfg(unix)]
fn expected_test_outcome(case: &Case, stdout: &[u8], outcome: &str) -> bool {
    case.exact_test
        .as_ref()
        .is_none_or(|test| exact_test_result(&String::from_utf8_lossy(stdout), test, outcome))
}
#[cfg(unix)]
fn baseline(report: &crate::supervise::Report, log: &str) -> bool {
    assurance::qualifies(report, log, None)
        && regex::Regex::new(r"(?m)^test result: ok\. ([1-9]\d*) passed; 0 failed;")
            .unwrap()
            .is_match(log)
        && !log.contains("running 0 tests")
}
#[cfg(unix)]
fn caught(report: &crate::supervise::Report, log: &str) -> bool {
    report.returncode == Some(101)
        && assurance::qualifies(report, log, Some("test result: FAILED"))
        && regex::Regex::new(r"(?m)^test result: FAILED\. \d+ passed; [1-9]\d* failed;")
            .unwrap()
            .is_match(log)
        && !log.contains("running 0 tests")
}
#[cfg(unix)]
fn test_verdict(
    case: &Case,
    report: &crate::supervise::Report,
    output: &Path,
    label: &str,
    mutant: bool,
) -> Result<bool> {
    let stdout = fs::read(output.join(format!("{label}.stdout.log")))?;
    let stderr = fs::read(output.join(format!("{label}.stderr.log")))?;
    if String::from_utf8_lossy(&stderr).contains("running 0 tests") {
        return Ok(false);
    }
    let log = String::from_utf8_lossy(&stdout);
    Ok(if mutant {
        expected_test_outcome(case, &stdout, "FAILED") && caught(report, &log)
    } else {
        expected_test_outcome(case, &stdout, "ok") && baseline(report, &log)
    })
}
fn copy_source(root: &Path, output: &Path, names: &str) -> Result<Value> {
    let checkout = output.join("source");
    fs::create_dir(&checkout)?;
    let mut hashes = serde_json::Map::new();
    for name in names.split('\0').filter(|s| !s.is_empty()) {
        let relative = Path::new(name);
        ensure!(
            relative
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
            "unsafe Git source path"
        );
        let file = root.join(relative);
        if file.starts_with(output) {
            continue;
        }
        let meta = match fs::symlink_metadata(&file) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        ensure!(!meta.file_type().is_symlink(), "source symlink: {name}");
        #[cfg(windows)]
        ensure!(
            !crate::delivery::reparse(&meta),
            "source reparse point: {name}"
        );
        if !meta.is_file() {
            continue;
        }
        ensure!(
            dunce::canonicalize(&file)?.starts_with(root),
            "source escaped checkout"
        );
        let dest = checkout.join(relative);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(&file, &dest)?;
        hashes.insert(name.into(), json!(sha(&dest)?));
    }
    Ok(Value::Object(hashes))
}
#[cfg(windows)]
pub fn run(run: &Run, options: Options) -> Result<()> {
    ensure!(
        options.shard_index == 0 && options.shard_count == 1,
        "native Windows RNG controls are not sharded"
    );
    windows::run(run, options)
}
#[cfg(unix)]
fn shard(cases: &[Case], index: usize, count: usize) -> Result<Vec<Case>> {
    ensure!(count > 0 && index < count, "invalid mutation shard");
    ensure!(count <= cases.len(), "more shards than selected cases");
    Ok(cases
        .iter()
        .enumerate()
        .filter(|(i, _)| i % count == index)
        .map(|(_, case)| case.clone())
        .collect())
}
#[cfg(unix)]
fn select_cases(cases: &[Case], prefixes: &[String], host: &str) -> Vec<Case> {
    let platform = match host {
        "linux" => Some(CaseOs::Linux),
        "macos" => Some(CaseOs::Macos),
        _ => None,
    };
    cases
        .iter()
        .filter(|c| c.os.is_none_or(|os| Some(os) == platform))
        .filter(|c| prefixes.is_empty() || prefixes.iter().any(|p| c.name.starts_with(p)))
        .cloned()
        .collect()
}

#[cfg(unix)]
pub fn run(run: &Run, options: Options) -> Result<()> {
    campaign(run, options, inventory()?, Mode::Qualification)
}

// The local qualification worker replays and seals the logs before it
// retires its own scratch. A direct CLI run has no separate sealing step.
#[cfg(unix)]
pub(crate) fn run_worker(run: &Run, options: Options) -> Result<()> {
    campaign(run, options, inventory()?, Mode::Worker)
}

#[cfg(unix)]
enum Mode {
    Qualification,
    Worker,
    Preview { cold: bool },
}

#[cfg(unix)]
fn finish_output(mode: Mode, output: &Path, result: Result<()>) -> Result<()> {
    if matches!(mode, Mode::Preview { .. })
        || (matches!(mode, Mode::Qualification) && result.is_ok())
    {
        for name in ["build", "source"] {
            let dir = output.join(name);
            match fs::remove_dir_all(&dir) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e).with_context(|| format!("remove {}", dir.display())),
            }
        }
    }
    result
}

#[cfg(unix)]
fn campaign(run: &Run, options: Options, inventory: Inventory, mode: Mode) -> Result<()> {
    let preview = matches!(mode, Mode::Preview { .. });
    let host = std::env::consts::OS;
    let matching = exact_cases(
        select_cases(&inventory.cases, &options.prefixes, host),
        options.cases_file.as_deref(),
    )?;
    ensure!(!matching.is_empty(), "no mutation cases selected");
    let selected = shard(&matching, options.shard_index, options.shard_count)?;
    if options.list {
        for c in selected {
            println!("{}", c.name);
        }
        return Ok(());
    }
    // Fail source drift before copying or compiling anything, not halfway through
    // an expensive campaign. Application below still validates the copied bytes.
    for case in &selected {
        apply(case, &fs::read_to_string(run.root.join(&case.file))?)?;
    }
    let output = options.output.unwrap_or_else(|| {
        PathBuf::from(format!(
            "target/mutation-evidence/{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    });
    let mut c = Campaign::new(
        run,
        &output,
        if preview {
            "Incremental local preview only. Ineligible for qualification."
        } else {
            "Safe guard mutants in an isolated source copy; successful nonempty baselines and genuine test failures required"
        },
    )?;
    c.evidence["selection"] = json!({
        "host_os": host,
        "prefixes":options.prefixes,
        "shard_index":options.shard_index,
        "shard_count":options.shard_count,
        "matching_cases":matching.iter().map(|case| &case.name).collect::<Vec<_>>(),
        "selected_cases":selected.iter().map(|case| &case.name).collect::<Vec<_>>()
    });
    let mut cache = None;
    let result = (|| {
        let mut compiler = cmd(["rustc"]);
        if let Some(t) = &options.toolchain {
            compiler.push(path(format!("+{t}")));
        }
        compiler.push(path("-vV"));
        let version = c.command(compiler, "rustc-version", None, 30.)?;
        c.evidence["rustc"] = json!(version);
        c.evidence["fixture_provenance"] = json!({"source_commit":inventory.source_commit,"source_sha256":inventory.source_sha256});
        c.evidence["profile"] = json!(if preview {
            "preview"
        } else if options.release {
            "release"
        } else {
            "debug"
        });
        let names = c.command(
            cmd([
                "git",
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
            ]),
            "git-source",
            None,
            30.,
        )?;
        c.evidence["copied_source_sha256"] = copy_source(&run.root, &c.output, &names)?;
        c.evidence["results"] = json!([]);
        c.save()?;
        if matches!(mode, Mode::Preview { cold: false }) {
            cache = preview::Cache::acquire(&run.root, &c.output)?;
        }
        let mut checkout = c.output.join("source");
        let mut build = c.output.join("build");
        if let Some(slot) = &cache {
            slot.prepare(&checkout, &c.evidence["copied_source_sha256"])?;
            checkout = slot.source();
            build = slot.build();
        }
        c.env = instrumentation::environment(&run.env, &build, &[]);
        if preview {
            c.evidence["preview_build"] = json!(match &cache {
                Some(slot) if slot.reused() => "warm",
                Some(_) => "initial",
                None => "disposable",
            });
            c.env.insert(path("CARGO_BUILD_BUILD_DIR"), path(&build));
            c.env.insert(path("CARGO_INCREMENTAL"), path("1"));
            c.env.insert(path("CARGO_PROFILE_TEST_DEBUG"), path("0"));
            eprintln!("Local preview only. Logs in {}", c.output.display());
        }
        let test_command = |case: &Case| {
            let mut args = command(case, options.toolchain.as_deref(), options.release);
            if preview {
                let index = args.iter().position(|arg| arg == "test").unwrap();
                args.insert(index + 1, "--message-format=json-render-diagnostics".into());
            }
            args
        };
        let mut baselines = BTreeSet::new();
        let mut built = BTreeSet::new();
        // Run baselines on the pristine copy so Cargo can reuse the test binaries
        // across named assertions before the first mutant invalidates a package.
        for case in &selected {
            let args = test_command(case);
            if baselines.insert(args.clone()) {
                let name = format!("{}-baseline", case.name);
                c.command_at(cmd(&args), &name, None, 600., &checkout)?;
                if preview {
                    ensure!(
                        preview::rebuilt(
                            &c.output,
                            &name,
                            case,
                            preview::Builds::Baseline(&mut built)
                        )?,
                        "preview baseline {name} did not rebuild, retry with --cold"
                    );
                }
                let report: crate::supervise::Report = serde_json::from_value(
                    c.evidence["commands"].as_array().unwrap().last().unwrap()["supervision"]
                        .clone(),
                )?;
                ensure!(
                    test_verdict(case, &report, &c.output, &name, false)?,
                    "baseline failed or matched no intended test for {}",
                    case.name
                );
            }
        }
        let total = selected.len();
        let mut missed = 0;
        for case in selected {
            let args = test_command(&case);
            let file = checkout.join(&case.file);
            let original = fs::read_to_string(&file)?;
            let changed = apply(&case, &original)?;
            // Force this package to rebuild from the mutant even on a coarse
            // timestamp filesystem. The target directory is owned by this run.
            let mut clean = cmd(["cargo"]);
            if let Some(t) = &options.toolchain {
                clean.push(path(format!("+{t}")));
            }
            clean.extend(cmd(["clean", "--offline", "--locked", "-p", &case.package]));
            if let Some(manifest) = &case.manifest {
                clean.extend(cmd([path("--manifest-path"), path(manifest)]));
            }
            let outcome: Result<bool> = (|| {
                fs::write(&file, changed)?;
                if preview {
                    preview::invalidate(&file)?;
                } else {
                    c.command_at(
                        clean.clone(),
                        &format!("{}-clean", case.name),
                        None,
                        120.,
                        &checkout,
                    )?;
                }
                let _ = c.command_at(cmd(&args), &case.name, None, 120., &checkout);
                let row = c.evidence["commands"].as_array().unwrap().last().unwrap();
                let report: crate::supervise::Report =
                    serde_json::from_value(row["supervision"].clone())
                        .context("mutant process report")?;
                let detected = test_verdict(&case, &report, &c.output, &case.name, true)?
                    && (!preview
                        || preview::rebuilt(
                            &c.output,
                            &case.name,
                            &case,
                            preview::Builds::Mutant(&built),
                        )?);
                let row = c.evidence["commands"]
                    .as_array_mut()
                    .unwrap()
                    .last_mut()
                    .unwrap();
                row["passed"] = json!(detected);
                row["expected_exit"] = json!(101);
                if let Some(test) = &case.exact_test {
                    row["expected_assertion"] = json!(format!("test {test} ... FAILED"));
                } else {
                    row["expected_assertion"] = json!("test result: FAILED");
                }
                row["expected_assertion_stream"] = json!("stdout");
                Ok(detected)
            })();
            fs::write(&file, &original)
                .with_context(|| format!("restore isolated source {}", file.display()))?;
            ensure!(
                fs::read_to_string(&file)? == original,
                "isolated source restoration failed"
            );
            if preview {
                preview::invalidate(&file)?;
            } else {
                c.command_at(
                    clean,
                    &format!("{}-restore-clean", case.name),
                    None,
                    120.,
                    &checkout,
                )?;
            }
            let detected = outcome?;
            let mut row = serde_json::to_value(&case)?;
            row["caught"] = json!(detected);
            row["command"] = json!(args);
            c.evidence["results"].as_array_mut().unwrap().push(row);
            c.save()?;
            if !detected {
                missed += 1;
                if preview {
                    preview::explain(&c.output, &case);
                }
            }
            eprintln!(
                "{}: {}",
                case.name,
                if detected { "caught" } else { "NOT CAUGHT" }
            );
        }
        for (name, hash) in c.evidence["copied_source_sha256"]
            .as_object()
            .context("copied source inventory")?
        {
            ensure!(
                sha(&checkout.join(name))? == hash.as_str().context("copied source hash")?,
                "isolated source changed after restoration: {name}"
            );
        }
        if preview {
            eprintln!(
                "Preview caught {}/{total}. Logs in {}",
                total - missed,
                c.output.display()
            );
        }
        ensure!(
            missed == 0,
            "one or more mutants were not detected by a genuine test failure"
        );
        Ok(())
    })();
    if let Some(slot) = cache {
        if c.evidence["commands"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| {
                let report = &row["supervision"];
                report["cleanup_verified"] == true && report["cleanup_failure"].is_null()
            })
        {
            slot.release()?;
        } else {
            eprintln!("Process cleanup unconfirmed. Leaving the preview cache isolated.");
        }
    }
    let output = c.output.clone();
    finish_output(mode, &output, c.finish(result))
}
#[cfg(unix)]
pub(crate) mod receipt;
#[cfg(unix)]
pub(crate) mod windows_receipt;

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn standalone_cleanup_requires_success_and_keeps_receipt_inputs() -> Result<()> {
        let scratch = crate::support::Scratch::new(&std::env::temp_dir(), "mutation-output")?;
        let dir = scratch.path();
        for name in ["build", "source"] {
            fs::create_dir(dir.join(name))?;
            fs::write(dir.join(name).join("copy"), b"scratch")?;
        }
        let logs = [
            "evidence.json",
            "case.process.json",
            "case.stdout.log",
            "case.stderr.log",
            "source.stdout.log",
        ];
        for name in logs {
            fs::write(dir.join(name), name)?;
        }
        assert!(finish_output(Mode::Qualification, dir, Err(anyhow::anyhow!("drift"))).is_err());
        finish_output(Mode::Worker, dir, Ok(()))?;
        for name in ["build", "source"] {
            assert!(dir.join(name).join("copy").is_file());
        }
        finish_output(Mode::Qualification, dir, Ok(()))?;
        for name in ["build", "source"] {
            assert!(!dir.join(name).exists());
        }
        for name in logs {
            assert_eq!(fs::read_to_string(dir.join(name))?, name);
        }
        Ok(())
    }

    #[test]
    #[cfg(unix)]
    fn shards_cover_the_selection_once_without_reordering_or_case_changes() {
        let cases = inventory().unwrap().cases;
        let matching = cases
            .into_iter()
            .filter(|case| case.name.starts_with("r1-"))
            .collect::<Vec<_>>();
        assert_eq!(
            serde_json::to_value(shard(&matching, 0, 1).unwrap()).unwrap(),
            serde_json::to_value(&matching).unwrap()
        );
        for count in [2, 3, 7] {
            let mut seen = BTreeSet::new();
            let mut lengths = Vec::new();
            for index in 0..count {
                let selected = shard(&matching, index, count).unwrap();
                assert!(!selected.is_empty());
                lengths.push(selected.len());
                assert_eq!(
                    serde_json::to_value(&selected).unwrap(),
                    serde_json::to_value(shard(&matching, index, count).unwrap()).unwrap()
                );
                let mut previous = None;
                for case in selected {
                    let position = matching.iter().position(|c| c.name == case.name).unwrap();
                    assert!(previous.is_none_or(|p| p < position));
                    assert!(seen.insert(case.name.clone()));
                    assert_eq!(
                        serde_json::to_value(case).unwrap(),
                        serde_json::to_value(&matching[position]).unwrap()
                    );
                    previous = Some(position);
                }
            }
            assert_eq!(seen, matching.iter().map(|c| c.name.clone()).collect());
            assert!(lengths.iter().max().unwrap() - lengths.iter().min().unwrap() <= 1);
        }
    }
    #[test]
    #[cfg(unix)]
    fn invalid_and_empty_shards_reject_before_iteration() {
        let cases = inventory().unwrap().cases;
        for (index, count) in [
            (0, 0),
            (1, 1),
            (3, 3),
            (usize::MAX, 3),
            (0, cases.len() + 1),
        ] {
            assert!(shard(&cases, index, count).is_err());
        }
        assert!(shard(&[], 0, 1).is_err());
    }
    #[test]
    fn source_copy_skips_its_own_output_and_rejects_symlink_escape() {
        let root = crate::support::Scratch::new(&std::env::temp_dir(), "mutation-copy").unwrap();
        let outside =
            crate::support::Scratch::new(&std::env::temp_dir(), "mutation-outside").unwrap();
        fs::create_dir(root.path().join("src")).unwrap();
        fs::write(root.path().join("src/input.rs"), "original").unwrap();
        let output = root.path().join("owned");
        fs::create_dir(&output).unwrap();
        fs::write(output.join("keep.log"), "evidence").unwrap();
        let copied = copy_source(root.path(), &output, "src/input.rs\0owned/keep.log\0").unwrap();
        assert_eq!(copied.as_object().unwrap().len(), 1);
        assert_eq!(
            fs::read_to_string(output.join("source/src/input.rs")).unwrap(),
            "original"
        );
        assert!(!output.join("source/owned").exists());
        assert_eq!(
            fs::read_to_string(root.path().join("src/input.rs")).unwrap(),
            "original"
        );
        #[cfg(unix)]
        {
            fs::write(outside.path().join("secret.rs"), "unchanged").unwrap();
            std::os::unix::fs::symlink(
                outside.path().join("secret.rs"),
                root.path().join("escape.rs"),
            )
            .unwrap();
            let rejected = root.path().join("rejected");
            fs::create_dir(&rejected).unwrap();
            assert!(copy_source(root.path(), &rejected, "escape.rs\0").is_err());
            assert_eq!(
                fs::read_to_string(outside.path().join("secret.rs")).unwrap(),
                "unchanged"
            );
        }
        #[cfg(windows)]
        let _ = outside;
    }
    #[cfg(unix)]
    #[test]
    fn os_filter_precedes_prefix_sharding() {
        let inventory = inventory().unwrap();
        let mut cases = inventory.cases;
        let mut linux_only = cases[0].clone();
        linux_only.name = "r1-linux-fixture".to_owned();
        linux_only.os = Some(CaseOs::Linux);
        cases.push(linux_only);
        let r1 = vec!["r1-".to_owned()];
        let mac = select_cases(&cases, &r1, "macos");
        let linux = select_cases(&cases, &r1, "linux");
        let opt_in = vec!["r1-macos-primitive-".to_owned()];
        let mac_only = select_cases(&cases, &opt_in, "macos");
        assert_eq!(mac_only.len(), 12);
        assert!(mac_only.iter().all(|c| c.os == Some(CaseOs::Macos)));
        assert!(select_cases(&cases, &opt_in, "linux").is_empty());
        assert!(select_cases(&cases, &opt_in, "freebsd").is_empty());
        assert!(
            mac_only
                .iter()
                .all(|c| mac.iter().any(|m| m.name == c.name))
        );
        assert!(!mac.iter().any(|c| c.name == "r1-linux-fixture"));
        assert!(linux.iter().any(|c| c.name == "r1-linux-fixture"));
        assert_eq!(
            mac.iter()
                .filter(|c| c.os.is_none())
                .map(|c| &c.name)
                .collect::<Vec<_>>(),
            linux
                .iter()
                .filter(|c| c.os.is_none())
                .map(|c| &c.name)
                .collect::<Vec<_>>()
        );
        for (host, selected) in [("macos", mac), ("linux", linux)] {
            assert!(select_cases(&cases, &[], host).len() > selected.len());
            let names: BTreeSet<_> = selected.iter().map(|c| c.name.clone()).collect();
            let mut union = BTreeSet::new();
            for index in 0..9 {
                for c in shard(&selected, index, 9).unwrap() {
                    assert!(union.insert(c.name));
                }
            }
            assert_eq!(union, names);
        }
    }

    #[cfg(unix)]
    #[test]
    fn fixture_preserves_test_commands_and_selects_release_explicitly() {
        let data = inventory().unwrap();
        let c = data
            .cases
            .iter()
            .find(|case| case.name == "memory-depth-zero")
            .unwrap();
        let base = [
            "cargo",
            "test",
            "--offline",
            "--locked",
            "-p",
            "weekend-db",
            "--all-features",
            "--test",
            "allocation",
        ];
        let exact = [
            "allocation_limits_reject_each_independent_invalid_configuration",
            "--",
            "--exact",
        ];
        let mut whole_suite = c.clone();
        whole_suite.exact_test = None;
        assert_eq!(command(&whole_suite, None, false), base);
        assert_eq!(command(c, Some("1.99.1"), false)[1], "+1.99.1");
        assert_eq!(command(c, None, false), [base.as_slice(), &exact].concat());
        assert_eq!(
            command(c, None, true),
            [base.as_slice(), &["--release"], &exact].concat()
        );
    }

    #[cfg(unix)]
    #[test]
    fn macro_mutations_run_the_named_expansion_test_in_the_workspace() {
        let fixture = inventory().unwrap();
        let case = fixture
            .cases
            .iter()
            .find(|c| c.name == "r1-derive-model-parameters")
            .unwrap();
        assert_eq!(
            command(case, Some("1.100.0"), true),
            [
                "cargo",
                "+1.100.0",
                "test",
                "--offline",
                "--locked",
                "-p",
                "weekend-db-macros",
                "--all-features",
                "--test",
                "expansion_guards",
                "--release",
                "model_parameters_and_where_clause_reject_independently",
                "--",
                "--exact",
            ]
        );
    }
    #[cfg(unix)]
    #[test]
    fn standalone_mutations_select_the_pinned_manifest_in_both_profiles() {
        let fixture = inventory().unwrap();
        let case = fixture
            .cases
            .iter()
            .find(|c| c.name == "r1-inventory-example-kind")
            .unwrap();
        for release in [false, true] {
            let args = command(case, Some("1.99.1"), release);
            assert_eq!(
                &args[args.len() - 2..],
                ["--manifest-path", "tools/decision-inventory/Cargo.toml"]
            );
            assert!(args.windows(2).any(|a| a == ["--test", "catalog"]));
            assert_eq!(
                args.iter().filter(|a| *a == "--release").count(),
                usize::from(release)
            );
        }
        let mut data: Value = serde_json::from_str(FIXTURE).unwrap();
        let standalone = data["cases"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c["name"] == "r1-inventory-example-kind")
            .unwrap();
        for manifest in [Value::Null, json!("../Cargo.toml"), json!("Cargo.toml")] {
            data["cases"][standalone]["manifest"] = manifest;
            assert!(parse_inventory(&data.to_string()).is_err());
        }
    }
    #[cfg(unix)]
    #[test]
    fn exact_target_selection_requires_the_named_test_outcome() {
        let inventory = inventory().unwrap();
        let mut case = inventory.cases[0].clone();
        case.exact_test = Some("module::expected".into());
        let args = command(&case, Some("1.99.1"), true);
        assert_eq!(
            &args[args.len() - 4..],
            ["--release", "module::expected", "--", "--exact"]
        );
        let pass = "running 1 test\r\ntest module::expected ... ok\r\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.01s\r\n";
        let fail = pass
            .replace("ok", "FAILED")
            .replace("1 passed; 0 failed", "0 passed; 1 failed");
        assert!(expected_test_outcome(&case, pass.as_bytes(), "ok"));
        assert!(expected_test_outcome(&case, fail.as_bytes(), "FAILED"));
        for log in [
            fail.replace("module::expected", "module::expected_suffix"),
            fail.replace("test module", "panic: test module"),
            fail.replace("0 passed; 1 failed", "0 passed; 2 failed"),
            fail.replace("0 ignored", "1 ignored"),
            fail.replace("running 1 test", "running 2 tests"),
            fail.replace(
                "test result:",
                "test module::other ... FAILED\ntest result:",
            ),
            format!("{fail}{pass}"),
            format!(
                "{}running 1 test",
                fail.trim_start_matches("running 1 test\r\n")
            ),
            "test module::expected ... FAILED\n".into(),
        ] {
            assert!(!expected_test_outcome(&case, log.as_bytes(), "FAILED"));
        }

        let mut data: Value = serde_json::from_str(FIXTURE).unwrap();
        for name in ["", "--exact", "a:b", "a::", "a\nb"] {
            data["cases"][0]["exact_test"] = json!(name);
            assert!(parse_inventory(&data.to_string()).is_err(), "{name:?}");
        }
        data["cases"][0]["exact_test"] = json!("module::expected");
        assert!(parse_inventory(&data.to_string()).is_ok());
        data["cases"][0]["package"] = json!("write-coordinator");
        data["cases"][0]["target"] = json!("--bin");
        data["cases"][0]["test"] = json!("write-coordinator");
        let inventory = parse_inventory(&data.to_string()).unwrap();
        let args = command(&inventory.cases[0], Some("1.100.0"), false);
        assert_eq!(
            &args[6..],
            [
                "write-coordinator",
                "--all-features",
                "--bin",
                "write-coordinator",
                "module::expected",
                "--",
                "--exact",
            ]
        );
        for target in ["--lib", "--bins"] {
            data["cases"][0]["target"] = json!(target);
            assert!(parse_inventory(&data.to_string()).is_err());
        }
        data["cases"][0]["target"] = json!("--lib");
        data["cases"][0]["test"] = json!("module::expected");
        data["cases"][0]["package"] = json!("weekend-db-fuzz");
        for manifest in [
            Value::Null,
            json!("../fuzz/Cargo.toml"),
            json!("Cargo.toml"),
        ] {
            data["cases"][0]["manifest"] = manifest;
            assert!(parse_inventory(&data.to_string()).is_err());
        }
        data["cases"][0]["manifest"] = json!("fuzz/Cargo.toml");
        let inventory = parse_inventory(&data.to_string()).unwrap();
        let args = command(&inventory.cases[0], Some("1.100.0"), true);
        assert_eq!(
            &args[6..],
            [
                "weekend-db-fuzz",
                "--all-features",
                "--lib",
                "module::expected",
                "--release",
                "--manifest-path",
                "fuzz/Cargo.toml",
                "--",
                "--exact",
            ]
        );
    }
    #[test]
    fn only_requested_production_occurrence_changes_and_source_drift_rejects() {
        let mut c = inventory().unwrap().cases[0].clone();
        c.old = "guard".into();
        c.new = "false".into();
        c.matches = Some(2);
        c.occurrence = 2;
        let source = "guard first guard last\n#[cfg(test)]\nmod tests { guard }";
        assert_eq!(
            apply(&c, source).unwrap(),
            "guard first false last\n#[cfg(test)]\nmod tests { guard }"
        );
        assert!(apply(&c, "guard").is_err());
        c.occurrence = 3;
        assert!(apply(&c, source).is_err());
    }
    #[test]
    fn external_test_module_does_not_hide_later_production_guards() {
        let mut c = inventory().unwrap().cases[0].clone();
        c.old = "guard".into();
        c.new = "false".into();
        c.matches = Some(1);
        c.occurrence = 1;
        let source = "#[cfg(test)]\nmod tests;\nfn production() { guard }\n#[cfg(test)]\nmod local { guard }";
        assert_eq!(
            apply(&c, source).unwrap(),
            "#[cfg(test)]\nmod tests;\nfn production() { false }\n#[cfg(test)]\nmod local { guard }"
        );
    }
    #[test]
    fn planned_names_are_exact_and_stale_or_duplicate_names_reject() {
        let scratch = crate::support::Scratch::new(&std::env::temp_dir(), "exact-names").unwrap();
        let list = scratch.path().join("cases");
        let mut a = inventory().unwrap().cases.remove(0);
        a.name = "r1-a".into();
        let mut ab = a.clone();
        ab.name = "r1-ab".into();
        let run = |contents| {
            fs::write(&list, contents).unwrap();
            exact_cases(vec![a.clone(), ab.clone()], Some(&list))
        };
        assert_eq!(run("r1-a\n").unwrap().len(), 1);
        assert!(run("r1-a\nr1-a\n").is_err());
        assert!(run("absent\n").is_err());
        assert!(run("").is_err());
    }
    #[test]
    fn every_frozen_expression_still_matches_current_production_source() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for c in inventory().unwrap().cases {
            #[cfg(unix)]
            apply(&c, &fs::read_to_string(root.join(&c.file)).unwrap()).unwrap();
            #[cfg(windows)]
            windows::apply_native(&c, &fs::read_to_string(root.join(&c.file)).unwrap()).unwrap();
        }
    }
    #[cfg(unix)]
    #[test]
    fn suite_verdict_requires_libtest_output_on_stdout() {
        let dir = crate::support::Scratch::new(&std::env::temp_dir(), "mutation-streams").unwrap();
        let mut suite = inventory()
            .unwrap()
            .cases
            .into_iter()
            .find(|c| c.name == "simulator-mask-boundary")
            .unwrap();
        assert!(suite.exact_test.is_none());
        for (mutant, exit, outcome, counts) in [
            (false, 0, "ok", "1 passed; 0 failed"),
            (true, 101, "FAILED", "0 passed; 1 failed"),
        ] {
            let report = crate::supervise::Report {
                returncode: Some(exit),
                cleanup_verified: true,
                ..Default::default()
            };
            let summary = format!(
                "running 1 test\ntest mask ... {outcome}\ntest result: {outcome}. {counts}; 0 ignored; 0 measured; 4 filtered out; finished in 0.01s\n"
            );
            let stdout = dir.path().join("run.stdout.log");
            let stderr = dir.path().join("run.stderr.log");
            for exact in [None, Some("mask".to_owned())] {
                suite.exact_test = exact;
                let verdict = |report| test_verdict(&suite, report, dir.path(), "run", mutant);
                for (out, err, accepted) in [
                    (summary.as_str(), "", true),
                    ("", summary.as_str(), false),
                    ("", "", false),
                    (summary.as_str(), "running 0 tests", false),
                ] {
                    fs::write(&stdout, out).unwrap();
                    fs::write(&stderr, err).unwrap();
                    assert_eq!(verdict(&report).unwrap(), accepted);
                }
                fs::write(&stdout, summary.replace("test mask", "test other")).unwrap();
                fs::write(&stderr, "").unwrap();
                assert_eq!(verdict(&report).unwrap(), suite.exact_test.is_none());
                fs::write(&stdout, &summary).unwrap();
                let incomplete = crate::supervise::Report {
                    returncode: Some(exit),
                    ..Default::default()
                };
                assert!(!verdict(&incomplete).unwrap());
                fs::remove_file(&stderr).unwrap();
                assert!(verdict(&report).is_err());
                fs::write(&stderr, &summary).unwrap();
                fs::remove_file(&stdout).unwrap();
                assert!(verdict(&report).is_err());
            }
        }
    }
    #[cfg(unix)]
    #[test]
    fn suite_verdict_requires_consistent_completion_and_nonempty_selection() {
        use crate::supervise::Report;
        const OK: &str = "test result: ok. 1 passed; 0 failed;";
        const FAILED: &str = "test result: FAILED. 0 passed; 1 failed;";
        let clean = |code| Report {
            returncode: Some(code),
            cleanup_verified: true,
            ..Default::default()
        };
        assert!(baseline(&clean(0), OK));
        assert!(!baseline(&clean(1), OK));
        assert!(!baseline(&clean(0), "test result: ok. 0 passed; 0 failed;"));
        // Keep the synthetic empty-selection marker out of assertion text.
        // The outer runner must reject any log that actually contains it.
        let with_empty = |summary: &str| format!("running 0 tests\n{summary}");
        assert!(!baseline(&clean(0), &with_empty(OK)));
        assert!(caught(&clean(101), FAILED));
        assert!(!caught(&clean(1), FAILED));
        assert!(!caught(
            &clean(101),
            "test result: FAILED. 0 passed; 0 failed;"
        ));
        assert!(!caught(&clean(101), &with_empty(FAILED)));
        // The supervisor normally sets a failure string too. Each flag must
        // independently veto an otherwise plausible report.
        for (timed_out, cancelled) in [(true, false), (false, true)] {
            assert!(!baseline(
                &Report {
                    timed_out,
                    cancelled,
                    ..clean(0)
                },
                OK
            ));
            assert!(!caught(
                &Report {
                    timed_out,
                    cancelled,
                    ..clean(101)
                },
                FAILED
            ));
        }
    }

    #[cfg(unix)]
    #[test]
    fn compiler_failure_empty_selection_timeout_and_cleanup_failure_are_not_detection() {
        const FAILED: &str = "test result: FAILED. 0 passed; 1 failed;";
        let mut r = crate::supervise::Report {
            returncode: Some(101),
            cleanup_verified: true,
            failure: Some("child exit Some(101)".into()),
            ..Default::default()
        };
        assert!(caught(&r, FAILED));
        assert!(!caught(&r, "error: failed to compile"));
        assert!(!caught(
            &r,
            "compiler help: test result: FAILED. 0 passed; 1 failed;"
        ));
        assert!(!caught(&r, "running 0 tests\ntest result: FAILED"));
        r.timed_out = true;
        assert!(!caught(&r, FAILED));
        r.timed_out = false;
        r.cleanup_verified = false;
        assert!(!caught(&r, FAILED));
        r = crate::supervise::Report {
            returncode: Some(0),
            cleanup_verified: true,
            ..Default::default()
        };
        assert!(baseline(&r, "test result: ok. 1 passed; 0 failed;"));
        assert!(!baseline(&r, "running 0 tests\ntest result: ok"));
        assert!(!caught(&r, FAILED));
    }

    #[cfg(unix)]
    #[test]
    fn exact_lists_preserve_registry_order_and_never_fall_back_on_read_error() {
        let scratch = crate::support::Scratch::new(&std::env::temp_dir(), "worker-plan").unwrap();
        let list = scratch.path().join("cases");
        let mut cases = inventory().unwrap().cases;
        cases.truncate(3);
        let names = |file: Option<&Path>| {
            exact_cases(cases.clone(), file)
                .map(|items| items.into_iter().map(|c| c.name).collect::<Vec<_>>())
        };
        assert_eq!(names(None).unwrap().len(), 3);
        let error = names(Some(&list)).unwrap_err();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::NotFound
        );
        fs::write(&list, "").unwrap();
        assert!(names(Some(&list)).is_err());
        fs::write(&list, format!("{}\r\n{}", cases[2].name, cases[0].name)).unwrap();
        assert_eq!(
            names(Some(&list)).unwrap(),
            [cases[0].name.clone(), cases[2].name.clone()]
        );
    }

    #[cfg(unix)]
    #[test]
    fn malformed_empty_and_invalid_late_cases_reject_the_inventory() {
        assert!(parse_inventory("{").is_err());
        let mut data: Value = serde_json::from_str(FIXTURE).unwrap();
        data["cases"].as_array_mut().unwrap().truncate(2);
        assert_eq!(parse_inventory(&data.to_string()).unwrap().cases.len(), 2);
        data["cases"][1]["occurrence"] = json!(0);
        assert!(parse_inventory(&data.to_string()).is_err());
        data["cases"] = json!([]);
        assert!(parse_inventory(&data.to_string()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn default_match_count_and_inline_test_boundary_are_independent() {
        let mut case = inventory().unwrap().cases.remove(0);
        case.old = "guard".into();
        case.new = "false".into();
        case.occurrence = 1;
        case.matches = None;
        for (file, source, expected) in [
            ("src/storage/mod.rs", "guard guard", "false guard"),
            ("src/other.rs", "guard", "false"),
        ] {
            case.file = file.into();
            assert_eq!(apply(&case, source).unwrap(), expected);
            let tests = "\n#[cfg(test)]\nmod tests { guard }";
            assert_eq!(
                apply(&case, &format!("{source}{tests}")).unwrap(),
                format!("{expected}{tests}")
            );
        }
    }

    #[test]
    fn exact_verdict_allows_one_matching_progress_notice_before_the_result() {
        let test = "resource_campaign::tests::restored_resource_evidence_requires_separate_controller_pin_and_worker_identity";
        let notice = format!("test {test} has been running for over 60 seconds");
        let pass = format!(
            "\nrunning 1 test\n{notice}\ntest {test} ... ok\n\n\
             test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 366 filtered out; finished in 62.99s\n\n"
        );
        assert!(exact_test_result(&pass, test, "ok"));
        let fail = pass
            .replace("ok", "FAILED")
            .replace("1 passed; 0 failed", "0 passed; 1 failed")
            .replace('\n', "\r\n");
        assert!(exact_test_result(&fail, test, "FAILED"));
        assert!(!exact_test_result(&fail, test, "ok"));
        for invalid in [
            pass.replace(&notice, &format!("{notice}\n{notice}")),
            pass.replace(&notice, "test other has been running for over 60 seconds"),
            pass.replace("60 seconds", "60 seconds extra"),
            pass.replace(&format!("test {test} ... ok"), ""),
            pass.replace(&format!("{notice}\n"), "")
                .replace("... ok", &format!("... ok\n{notice}")),
            pass.replace("running 1 test", &format!("{notice}\nrunning 1 test")),
            pass.replace("0 failed", "1 failed"),
        ] {
            assert!(!exact_test_result(&invalid, test, "ok"));
        }
    }

    #[cfg(unix)]
    #[test]
    fn named_verdict_requires_a_single_complete_matching_summary() {
        let pass = "diagnostic\nrunning 1 test\ntest a ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0s\n";
        let fail = pass
            .replace("ok", "FAILED")
            .replace("1 passed; 0 failed", "0 passed; 1 failed");
        assert!(exact_test_result(pass, "a", "ok"));
        assert!(exact_test_result(&fail, "a", "FAILED"));
        assert!(!exact_test_result(
            &pass.replace("a ... ok", "a ... ignored"),
            "a",
            "ignored"
        ));
        for (index, invalid) in [
            pass.replace("running 1 test", "running 2 tests"),
            pass.replace("test a", "test b"),
            pass.split_once("test result").unwrap().0.to_owned(),
            pass.replace("0 ignored", "1 ignored"),
            format!("{pass}running 0 tests\n"),
        ]
        .into_iter()
        .enumerate()
        {
            // Raw fixture text can itself contain libtest verdicts or an empty-run marker.
            assert!(
                !exact_test_result(&invalid, "a", "ok"),
                "invalid transcript {index}"
            );
        }
    }
}

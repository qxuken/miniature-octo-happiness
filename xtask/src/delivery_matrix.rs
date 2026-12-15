//! Verify the retained minimum-Rust delivery reports without running delivered binaries.
use crate::{
    benchmark,
    delivery::read_json_hashed,
    fuzz,
    msrv::{EVIDENCE_EXCLUSIONS, ISOLATED_PACKAGES, check_isolated_manifest, minimum},
    source_archive,
    support::{Platform, Run, Scratch, qualification_inventory, sha, text},
    trace_model::{EXPECTED_SHA256, TRACE_SHA256},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub struct Options {
    /// Full Git source identity used by every lane.
    #[arg(long)]
    source: String,
    /// Directory containing the four extracted minimum-Rust evidence trees.
    #[arg(long)]
    matrix: PathBuf,
    /// Optional retained benchmark evidence directory from the same clean commit.
    #[arg(long)]
    benchmark: Option<PathBuf>,
    /// Optional retained complete ASan fuzz campaign from the same clean commit.
    #[arg(long)]
    fuzz: Option<PathBuf>,
    /// Require the three isolated packages in every lane.
    #[arg(long)]
    require_isolated: bool,
}

#[derive(clap::Args)]
pub struct LaneOptions {
    /// Full Git commit used to build this lane.
    #[arg(long)]
    source: String,
    /// One of macos-arm64, linux-arm64, linux-x64 or windows-x64.
    #[arg(long)]
    lane: String,
    /// Extracted root containing evidence.json and the four packages.
    #[arg(long)]
    input: PathBuf,
    /// Independently saved SHA-256 of the controller evidence.json.
    #[arg(long)]
    evidence_sha256: String,
}

#[derive(Clone, Copy)]

struct Lane {
    name: &'static str,
    host: &'static str,
    platform: Platform,
}

const LANES: [Lane; 4] = [
    Lane {
        name: "macos-arm64",
        host: "aarch64-apple-darwin",
        platform: Platform::Mac,
    },
    Lane {
        name: "linux-arm64",
        host: "aarch64-unknown-linux-gnu",
        platform: Platform::Linux,
    },
    Lane {
        name: "linux-x64",
        host: "x86_64-unknown-linux-gnu",
        platform: Platform::Linux,
    },
    Lane {
        name: "windows-x64",
        host: "x86_64-pc-windows-msvc",
        platform: Platform::Windows,
    },
];

type Hashes = BTreeMap<String, String>;
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const WINDOWS_CASES: [&str; 10] = [
    "full-v2",
    "legacy-v1",
    "legacy-begin",
    "whole-conflict",
    "whole-success",
    "invalid-mode",
    "unknown-version",
    "wrong-hash",
    "wrong-path",
    "wrong-source",
];

pub(crate) fn compare_inventory(
    files: &Hashes,
    prefix: &str,
    manifest: &str,
    recorded: &Value,
    windows_paths: bool,
) -> Result<()> {
    let recorded = recorded.as_object().context("missing recorded inventory")?;
    let mut expected = BTreeMap::new();
    for (name, digest) in recorded {
        let name = if windows_paths {
            name.replace('\\', "/")
        } else {
            name.clone()
        };
        ensure!(
            expected.insert(name, text(digest)?).is_none(),
            "duplicate recorded path"
        );
    }
    let actual: BTreeMap<_, _> = files
        .range(prefix.to_owned()..)
        .take_while(|(path, _)| path.starts_with(prefix))
        .filter_map(|(path, digest)| {
            let name = &path[prefix.len()..];
            (name != manifest).then_some((name.to_owned(), digest.as_str()))
        })
        .collect();
    ensure!(
        !expected.is_empty() && actual == expected,
        "payload inventory mismatch ({prefix})"
    );
    Ok(())
}

fn verify_command(
    root: &Path,
    files: &Hashes,
    label: &str,
    row: &Value,
    windows: bool,
) -> Result<()> {
    let report = &row[if windows { "report" } else { "supervision" }];
    ensure!(
        row["passed"] == true
            && row["exit_code"] == 0
            && report["cleanup_verified"] == true
            && report["timed_out"] == false
            && report["stopped"] == false
            && report["failure"].is_null(),
        "{label} failed or cleanup missing"
    );
    let recorded = |name: &str| files.get(name).with_context(|| format!("missing {name}"));
    if windows {
        ensure!(
            row["cleanup_verified"] == true
                && row["expected_exit_code"] == 0
                && report["exit"] == 0
                && report["output_exceeded"] == false
                && report["pid"].as_u64().is_some()
                && row["pid"] == report["pid"],
            "{label} Windows process mismatch"
        );
        for stream in ["stdout", "stderr"] {
            let name = format!("{label}.{stream}");
            ensure!(
                row[format!("{stream}_sha256")] == *recorded(&name)?,
                "{name} digest mismatch"
            );
        }
    } else {
        ensure!(
            row["invocation_error"].is_null()
                && report["returncode"] == 0
                && report["cancelled"] == false
                && report["cleanup_failure"].is_null(),
            "{label} Unix process mismatch"
        );
        let process = format!("{label}.process.json");
        let pin = recorded(&process)?;
        let (actual, hash) = read_json_hashed(&root.join(&process))?;
        ensure!(
            &hash == pin && &actual == report,
            "{label} process receipt mismatch"
        );
        for stream in ["stdout", "stderr"] {
            let name = format!("{label}.{stream}.log");
            recorded(&name)?;
            ensure!(
                row[stream] == name
                    && report[format!("{stream}_bytes")] == root.join(&name).metadata()?.len(),
                "{name} transcript mismatch"
            );
        }
    }
    Ok(())
}

fn verify_workspace(root: &Path, controller: &Value, files: &Hashes, windows: bool) -> Result<()> {
    let commands = controller["commands"]
        .as_array()
        .context("missing workspace commands")?;
    let key = if windows { "label" } else { "name" };
    let mut labels = BTreeMap::new();
    for command in commands {
        let label = text(&command[key])?;
        ensure!(
            labels.insert(label, &command["argv"]).is_none(),
            "duplicate command {label}"
        );
        verify_command(root, files, label, command, windows)?;
    }
    for (label, release) in [("debug-1", false), ("release-1", true)] {
        let mut argv = vec![
            "cargo",
            "test",
            "--locked",
            "--offline",
            "--workspace",
            "--all-features",
        ];
        if release {
            argv.push("--release");
        }
        ensure!(
            labels.get(label).copied() == Some(&json!(argv)),
            "missing {label} workspace test run"
        );
        let suffix = if windows { "" } else { ".log" };
        let read = |stream| workspace_log(root, files, &format!("{label}.{stream}{suffix}"));
        workspace_results(&read("stdout")?, &read("stderr")?, release)
            .with_context(|| format!("{label} workspace transcript"))?;
    }
    Ok(())
}

fn workspace_log(root: &Path, files: &Hashes, name: &str) -> Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    const LIMIT: u64 = 64 * 1024 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(root.join(name))?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= LIMIT,
        "{name} exceeds workspace output limit"
    );
    ensure!(
        files.get(name) == Some(&format!("{:x}", Sha256::digest(&bytes))),
        "{name} changed during verification"
    );
    Ok(String::from_utf8(bytes)?)
}

fn workspace_results(stdout: &str, stderr: &str, release: bool) -> Result<()> {
    let profile = if release { "release" } else { "test" };
    let finished = format!("Finished `{profile}` profile ");
    let cargo = || stderr.lines().map(str::trim_start);
    ensure!(
        cargo().any(|line| line.starts_with(&finished)),
        "wrong Cargo test profile"
    );
    let runs = cargo().filter(|line| line.starts_with("Running ")).count();
    let docs = cargo()
        .filter(|line| line.starts_with("Doc-tests "))
        .count();
    ensure!(runs > 0, "no Cargo test binaries");
    let summary = regex::Regex::new(
        r"^test result: ok\. ([0-9]+) passed; 0 failed; ([0-9]+) ignored; 0 measured; 0 filtered out; finished in [0-9]+(?:\.[0-9]+)?s$",
    )?;
    let mut expected = None;
    let mut names = std::collections::BTreeSet::new();
    let mut passed = 0usize;
    let mut total = 0usize;
    let mut suites = 0;
    for line in stdout.lines() {
        if let Some(header) = line.strip_prefix("running ") {
            // The interrupted import child prints its own heading inside the parent suite.
            if expected.is_some() && header == "1 test" {
                continue;
            }
            let (count, unit) = header.split_once(' ').context("invalid libtest heading")?;
            let n = count.parse::<usize>()?;
            ensure!(
                expected.is_none() && unit == if n == 1 { "test" } else { "tests" },
                "invalid suite boundary"
            );
            expected = Some(n);
        } else if line.starts_with("test result:") {
            let verdict = summary
                .captures(line)
                .context("invalid workspace verdict")?;
            ensure!(
                expected.take() == Some(names.len())
                    && verdict[1].parse::<usize>()? == passed
                    && verdict[2].parse::<usize>()? == names.len() - passed,
                "workspace test counts differ"
            );
            total += passed;
            suites += 1;
            names.clear();
            passed = 0;
        } else if let Some(row) = line.strip_prefix("test ") {
            ensure!(expected.is_some(), "workspace test outside suite");
            if row.ends_with(" has been running for over 60 seconds") {
                continue;
            }
            let (name, status) = row
                .split_once(" ... ")
                .context("invalid workspace test row")?;
            ensure!(
                !name.is_empty() && names.insert(name),
                "duplicate or empty workspace test"
            );
            match status {
                "ok" => passed += 1,
                "ignored" => (),
                reason if reason.starts_with("ignored, ") => (),
                _ => anyhow::bail!("unsuccessful workspace test {name}"),
            }
        }
    }
    // Rustdoc can split one package into normal and compile-fail suites.
    ensure!(
        expected.is_none() && total > 0 && (runs + docs..=runs + 2 * docs).contains(&suites),
        "incomplete workspace results"
    );
    Ok(())
}

fn verify_unix_trace(
    trace: &Value,
    files: &Hashes,
    manifest: &str,
    library: &str,
    odin: &Value,
) -> Result<()> {
    let native = &trace["native"];
    let commands = trace["commands"]
        .as_array()
        .context("missing Unix trace commands")?;
    let odin_path = commands
        .iter()
        .find(|row| row["name"] == "odin-version")
        .and_then(|row| row["argv"][0].as_str())
        .context("missing Odin compiler command")?;
    ensure!(
        trace["passed"] == true
            && trace["package_manifest_sha256"] == manifest
            && trace["source_manifest_sha256"] == manifest
            && native["library_sha256"] == library
            && native["languages"] == json!(["rust", "c", "odin"])
            && native["tool_binary_sha256"][odin_path] == *odin
            && commands.iter().all(|row| {
                row["supervision"]["cleanup_verified"] == true
                    && row["supervision"]["returncode"] == 0
            })
            && files.get("trace/trace.bin").map(String::as_str) == Some(TRACE_SHA256)
            && files.get("trace/expected.txt").map(String::as_str) == Some(EXPECTED_SHA256),
        "Unix package, compiler or oracle binding mismatch"
    );
    for language in ["rust", "c", "odin"] {
        let output = format!("trace/run-consumer-{language}.stdout.log");
        ensure!(
            native["transcript_sha256"][language] == EXPECTED_SHA256
                && files.get(&output).map(String::as_str) == Some(EXPECTED_SHA256),
            "{language} transcript differs from the common oracle"
        );
    }
    Ok(())
}

fn verify_windows_trace(
    trace: &Value,
    files: &Hashes,
    manifest: &str,
    library: &str,
    odin: &Value,
) -> Result<()> {
    ensure!(
        trace["native_windows_verified"] == true
            && trace["manifest_sha256"] == manifest
            && trace["features"] == 3
            && trace["odin"]["compiler_sha256"] == *odin
            && trace["commands"]
                .as_array()
                .is_some_and(|rows| !rows.is_empty()
                    && rows
                        .iter()
                        .all(|row| row["report"]["cleanup_verified"] == true)),
        "Windows package or compiler binding mismatch"
    );
    let outcomes = trace["outcomes"]
        .as_array()
        .context("missing Windows trace outcomes")?;
    ensure!(outcomes.len() == 30, "expected 30 Windows trace outcomes");
    for language in ["c", "cpp", "odin"] {
        ensure!(
            trace[language]["dll_sha256"] == library,
            "{language} DLL binding mismatch"
        );
        for (index, case) in WINDOWS_CASES.iter().enumerate() {
            let mut rows = outcomes
                .iter()
                .filter(|row| row["language"] == language && row["case"] == *case);
            let row = rows
                .next()
                .with_context(|| format!("missing {language} {case}"))?;
            let base = format!("trace/{language}/{case}");
            let output = files.get(&format!("{base}/run.stdout")).map(String::as_str);
            ensure!(
                rows.next().is_none()
                    && row["verified"] == true
                    && output == Some(text(&row["stdout_sha256"])?),
                "unverified or duplicate {language} {case} outcome"
            );
            if index < 5 {
                ensure!(
                    row["exit"] == 0
                        && output
                            == files
                                .get(&format!("{base}/expected.txt"))
                                .map(String::as_str),
                    "{language} {case} transcript mismatch"
                );
            } else {
                ensure!(
                    row["exit"]
                        .as_u64()
                        .is_some_and(|exit| u32::try_from(exit).is_ok() && exit != 0)
                        && output == Some(EMPTY_SHA256)
                        && !files.contains_key(&format!("{base}/database.wdb"))
                        && !files.contains_key(&format!("{base}/after.json"))
                        && files.contains_key(&format!("{base}/before.json"))
                            == matches!(*case, "invalid-mode" | "unknown-version"),
                    "{language} {case} rejection mismatch"
                );
            }
        }
        let full = format!("trace/{language}/full-v2");
        ensure!(
            files.get(&format!("{full}/trace.bin")).map(String::as_str) == Some(TRACE_SHA256)
                && files.get(&format!("{full}/run.stdout")).map(String::as_str)
                    == Some(EXPECTED_SHA256),
            "{language} full trace differs from the common oracle"
        );
    }
    Ok(())
}

fn verify_isolated(
    root: &Path,
    controller: &Value,
    combined: &Value,
    files: &Hashes,
    lane: Lane,
    required: bool,
) -> Result<Option<Value>> {
    let recorded = &controller["isolated"];
    let package_names = files
        .keys()
        .filter_map(|key| key.strip_prefix("isolated/"))
        .map(|key| key.split('/').next().unwrap_or_default());
    if recorded.is_null() {
        ensure!(!required, "isolated feature package evidence required");
        ensure!(
            package_names.count() == 0,
            "unrecorded isolated feature package"
        );
        return Ok(None);
    }
    ensure!(
        recorded
            .as_object()
            .is_some_and(|rows| rows.len() == ISOLATED_PACKAGES.len())
            && package_names
                .clone()
                .all(|name| ISOLATED_PACKAGES.iter().any(|(known, _)| *known == name)),
        "unexpected isolated feature package"
    );

    let windows = lane.platform == Platform::Windows;
    let command_key = if windows { "label" } else { "name" };
    let commands = controller["commands"]
        .as_array()
        .context("missing commands")?;
    let mut summaries = BTreeMap::new();
    for (name, mask) in ISOLATED_PACKAGES {
        let prefix = format!("isolated/{name}/");
        let manifest_path = format!("{prefix}manifest.json");
        let library_path = format!("{prefix}{}", lane.platform.library());
        let (manifest, pin) = read_json_hashed(&root.join(&manifest_path))?;
        check_isolated_manifest(&manifest, combined, name, mask, true)?;
        compare_inventory(
            files,
            &prefix,
            "manifest.json",
            &manifest["sha256"],
            windows,
        )?;
        let library = files
            .get(&library_path)
            .context("missing isolated shared library")?;
        let summary = json!({"feature_mask":mask,"manifest_sha256":pin,"library_sha256":library});
        let label = format!("package-{name}");
        ensure!(
            files.get(&manifest_path) == Some(&pin)
                && recorded[name] == summary
                && commands
                    .iter()
                    .filter(|row| row[command_key] == label)
                    .count()
                    == 1,
            "isolated {name} package binding mismatch"
        );
        summaries.insert(name, summary);
    }
    Ok(Some(json!(summaries)))
}

fn verify_lane(
    root: &Path,
    source: &str,
    version: &str,
    lane: Lane,
    require_isolated: bool,
    expected_pin: Option<&str>,
) -> Result<(Value, Value, Value)> {
    let controller_path = root.join("evidence.json");
    let (controller, controller_pin) = read_json_hashed(&controller_path)?;
    if let Some(pin) = expected_pin {
        ensure!(controller_pin == pin, "controller evidence pin mismatch");
    }
    ensure!(
        controller["source"] == source
            && controller["dirty"] == false
            && controller["passed"] == true,
        "controller source or pass status mismatch"
    );
    let files = qualification_inventory(root, EVIDENCE_EXCLUSIONS)?;
    compare_inventory(
        &files,
        "",
        "evidence.json",
        &controller["artifact_sha256"],
        false,
    )?;
    let (manifest, manifest_pin) = read_json_hashed(&root.join("package/manifest.json"))?;
    let (trace, trace_report_pin) = read_json_hashed(&root.join("trace/evidence.json"))?;
    let windows = lane.platform == Platform::Windows;
    compare_inventory(
        &files,
        "package/",
        "manifest.json",
        &manifest["sha256"],
        windows,
    )?;
    compare_inventory(
        &files,
        "trace/",
        "evidence.json",
        &trace["artifact_sha256"],
        false,
    )?;

    let rustc = text(&controller["rustc"])?;
    let volume = &controller["volume"];
    let volume_matches = match lane.platform {
        Platform::Mac => volume["filesystem"] == "apfs",
        Platform::Linux => volume["fstype"] == "ext4",
        Platform::Windows => {
            volume["filesystem"] == "NTFS"
                && volume["drive_type"] == 3
                && volume["native_machine"] == 0x8664
                && volume["process_machine"] == 0
        }
        Platform::Other => false,
    };
    ensure!(
        volume_matches
            && controller["minimum_version"] == version
            && rustc
                .lines()
                .any(|line| line == format!("host: {}", lane.host))
            && rustc
                .lines()
                .any(|line| line == format!("release: {version}"))
            && text(&controller["cargo"])?.split_ascii_whitespace().nth(1) == Some(version)
            && manifest["toolchain"] == rustc,
        "native host, filesystem or minimum compiler mismatch"
    );
    verify_workspace(root, &controller, &files, windows)?;
    let locks = &controller["lockfiles_sha256"];
    let sources = &manifest["source_files_sha256"];
    ensure!(
        locks.as_object().is_some_and(|entries| entries
            .iter()
            .all(|(name, digest)| sources[name] == *digest)),
        "locked inputs differ from the recorded source"
    );
    let lock = text(&locks["Cargo.lock"])?;
    let packaged_sources = manifest["rust_source"]["source_files_sha256"]
        .as_object()
        .context("missing packaged Rust source inventory")?;
    ensure!(
        !packaged_sources.is_empty()
            && packaged_sources.iter().all(|(name, digest)| {
                sources[name] == *digest
                    && files
                        .get(&format!("package/rust-source/{name}"))
                        .map(String::as_str)
                        == digest.as_str()
            }),
        "packaged Rust source differs from the recorded source"
    );
    ensure!(
        files
            .get("package/rust-source/Cargo.lock")
            .map(String::as_str)
            == Some(lock)
            && manifest["lockfile_sha256"] == lock
            && manifest["source"] == source
            && manifest["source_id"] == source
            && manifest["dirty_status"] == ""
            && [
                "verified",
                "candidate_eligible",
                "relocation_verified",
                "attribution_inputs_complete"
            ]
            .iter()
            .all(|flag| manifest[flag] == true)
            && manifest["panic_strategy"] == "unwind"
            && manifest["cargo_feature_mask"] == 3
            && manifest["runtime_feature_mask"] == 3
            && manifest["odin"]["verified"] == true
            && manifest["rust_source"]["native_compile_verified"] == true,
        "package source, lock, features or delivery flags mismatch"
    );
    let get = |name: &str| {
        files
            .get(name)
            .map(String::as_str)
            .with_context(|| format!("missing {name}"))
    };
    let pin = get("package/manifest.json")?;
    let trace_pin = get("trace/evidence.json")?;
    ensure!(
        pin == manifest_pin && trace_pin == trace_report_pin,
        "report digest differs from audited inventory"
    );
    let name = lane.platform.library();
    let library = get(&format!("package/{name}"))?;
    let delivery = &controller["delivery"];
    let library_key = if windows {
        "dll_sha256"
    } else {
        "library_sha256"
    };
    ensure!(
        delivery["package_manifest_sha256"] == pin
            && delivery["trace_evidence_sha256"] == trace_pin
            && delivery[library_key] == library
            && delivery["odin_verified"] == true
            && delivery["rust_source_verified"] == true
            && delivery["trace_cells"] == 134
            && trace["verified"] == true
            && trace["engine_source_id"] == source
            && trace["trace_cells"] == 134
            && trace["trace_sha256"] == TRACE_SHA256
            && trace["expected_sha256"] == EXPECTED_SHA256,
        "controller, package and trace identities disagree"
    );
    for copy in if windows {
        &["relocated-package"][..]
    } else {
        &["relocated-package", "relocated-source"][..]
    } {
        ensure!(
            get(&format!("trace/{copy}/manifest.json"))? == pin
                && get(&format!("trace/{copy}/{name}"))? == library,
            "relocated artifact mismatch"
        );
    }
    let odin = &manifest["odin"]["compiler_sha256"];
    let odin_hash = text(odin)?;
    ensure!(
        odin_hash.len() == 64
            && odin_hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "missing or malformed packaged Odin compiler hash"
    );
    if windows {
        verify_windows_trace(&trace, &files, pin, library, odin)?;
    } else {
        verify_unix_trace(&trace, &files, pin, library, odin)?;
    }
    let mut report = json!({
        "host": lane.host, "minimum_rust": version, "volume": volume,
        "controller_sha256": controller_pin, "manifest_sha256": pin,
        "trace_sha256": trace_pin, "library_sha256": library, "payloads": files.len()
    });
    if let Some(isolated) =
        verify_isolated(root, &controller, &manifest, &files, lane, require_isolated)?
    {
        report["isolated"] = isolated;
    }
    Ok((report, sources.clone(), locks.clone()))
}

pub(crate) struct Candidate {
    source: String,
    version: String,
    pub(crate) files: Value,
    locks: Value,
}

impl Candidate {
    pub(crate) fn from_tree(source: String, tree: &Path) -> Result<Self> {
        let files = qualification_inventory(tree, &[])?;
        let locks: BTreeMap<_, _> = files
            .iter()
            .filter(|(name, _)| name.as_str() == "Cargo.lock" || name.ends_with("/Cargo.lock"))
            .collect();
        Ok(Self {
            source,
            version: minimum(tree)?,
            files: json!(files),
            locks: json!(locks),
        })
    }

    #[cfg(unix)]
    pub(crate) fn lanes() -> impl Iterator<Item = &'static str> {
        LANES.into_iter().map(|lane| lane.name)
    }

    pub(crate) fn pinned_lane(&self, root: &Path, name: &str, pin: &str) -> Result<Value> {
        let lane = LANES
            .into_iter()
            .find(|lane| lane.name == name)
            .context("unknown delivery lane")?;
        self.lane(root, lane, true, Some(pin))
    }

    fn lane(
        &self,
        root: &Path,
        lane: Lane,
        require_isolated: bool,
        expected_pin: Option<&str>,
    ) -> Result<Value> {
        let (report, sources, locks) = verify_lane(
            root,
            &self.source,
            &self.version,
            lane,
            require_isolated,
            expected_pin,
        )
        .with_context(|| format!("{} delivery", lane.name))?;
        ensure!(
            sources == self.files && locks == self.locks,
            "{} recorded source or locks differ from the Git archive",
            lane.name
        );
        Ok(report)
    }
}

fn verify(matrix: &Path, candidate: &Candidate, require_isolated: bool) -> Result<Value> {
    let mut profiles = BTreeMap::new();
    for lane in LANES {
        let report = candidate.lane(&matrix.join(lane.name), lane, require_isolated, None)?;
        profiles.insert(lane.name, report);
    }
    let source = &candidate.source;
    let scope = if profiles
        .values()
        .all(|report| report["isolated"].is_object())
    {
        "minimum-Rust combined and isolated private delivery"
    } else {
        "minimum-Rust combined private delivery"
    };
    Ok(json!({"source":source,"verified":true,"scope":scope,"profiles":profiles}))
}

fn with_candidate(
    run: &mut Run,
    revision: &str,
    check: impl FnOnce(&Candidate, &Path) -> Result<Value>,
) -> Result<()> {
    ensure!(
        revision.len() == 40
            && revision
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "expected a full lowercase Git commit ID"
    );
    let mut scratch = Scratch::new(&std::env::temp_dir(), "delivery-source")?;
    let (source, tree, archive) =
        source_archive::revision(scratch.path(), revision, None, |command, _, _| {
            run.capture(&command)
        })?;
    ensure!(source == revision, "Git archive source mismatch");
    let candidate = Candidate::from_tree(source, &tree)?;
    let mut report = check(&candidate, &tree)?;
    report["source_archive_sha256"] = json!(archive);
    report["verifier_sha256"] = json!(sha(&std::env::current_exe()?)?);
    scratch.close()?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

pub fn run_lane(run: &mut Run, options: LaneOptions) -> Result<()> {
    with_candidate(run, &options.source, |candidate, _| {
        let report =
            candidate.pinned_lane(&options.input, &options.lane, &options.evidence_sha256)?;
        Ok(json!({
            "scope":"single minimum-Rust combined and isolated private delivery",
            "source":candidate.source, "lane":options.lane, "lane_verified":true,
            "profile":report
        }))
    })
}

pub fn run(run: &mut Run, options: Options) -> Result<()> {
    with_candidate(run, &options.source, |candidate, tree| {
        let benchmark = options
            .benchmark
            .as_deref()
            .map(|root| benchmark::verify(root, &candidate.source, tree))
            .transpose()?;
        let fuzz = options
            .fuzz
            .as_deref()
            .map(|root| fuzz::verify(root, &candidate.source, tree))
            .transpose()?;
        let mut report = verify(&options.matrix, candidate, options.require_isolated)?;
        if let Some(benchmark) = benchmark {
            report["benchmark"] = benchmark;
        }
        if let Some(fuzz) = fuzz {
            report["fuzz"] = fuzz;
        }
        Ok(report)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_lane_binds_the_controller_bytes_before_using_its_inventory() {
        let dir = Scratch::new(&std::env::temp_dir(), "delivery-pin").unwrap();
        let file = dir.path().join("evidence.json");
        std::fs::write(&file, b"{}").unwrap();
        let pin = sha(&file).unwrap();
        let check = |expected| {
            verify_lane(dir.path(), "revision", "version", LANES[3], true, expected)
                .unwrap_err()
                .to_string()
        };
        let source_error = "controller source or pass status mismatch";
        assert_eq!(check(Some(&pin)), source_error);
        std::fs::write(&file, b"{}\n").unwrap();
        assert_eq!(check(Some(&pin)), "controller evidence pin mismatch");
        assert_eq!(check(None), source_error);
    }

    #[test]
    fn delivery_distinguishes_historical_and_required_isolated_profiles() {
        let lane = LANES[0];
        let root = Path::new("unused");
        let controller = json!({});
        let combined = json!({});
        let mut files = Hashes::new();
        assert!(
            verify_isolated(root, &controller, &combined, &files, lane, false)
                .unwrap()
                .is_none()
        );
        assert!(verify_isolated(root, &controller, &combined, &files, lane, true).is_err());
        files.insert("isolated/base/manifest.json".into(), "unrecorded".into());
        assert!(verify_isolated(root, &controller, &combined, &files, lane, false).is_err());
    }

    #[test]
    fn delivery_isolated_profiles_require_exact_masks_and_compiler() {
        let combined = json!({
            "source":"git","source_id":"git","toolchain":"rustc","cargo":"cargo",
            "lockfile_sha256":"lock","source_files_sha256":{"Cargo.lock":"lock"},
            "odin":{"compiler_sha256":"compiler"}
        });
        for (name, mask) in ISOLATED_PACKAGES {
            let mut manifest = combined.clone();
            let fields = manifest.as_object_mut().unwrap();
            fields.extend(
                json!({
                    "dirty_status":"","verified":true,"candidate_eligible":true,
                    "relocation_verified":true,"attribution_inputs_complete":true,
                    "panic_strategy":"unwind","features":if mask == 0 { "" } else { name },
                    "cargo_feature_mask":mask,"runtime_feature_mask":mask,
                    "requested_profiles":{"odin":true},
                    "odin":{"verified":true,"compiler_sha256":"compiler"}
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            check_isolated_manifest(&manifest, &combined, name, mask, true).unwrap();
            for (key, value) in [
                ("runtime_feature_mask", json!(3)),
                ("cargo_feature_mask", json!(3)),
                ("source_id", json!("other")),
                (
                    "odin",
                    json!({"verified":true,"compiler_sha256":"substituted"}),
                ),
            ] {
                let mut invalid = manifest.clone();
                invalid[key] = value;
                assert!(check_isolated_manifest(&invalid, &combined, name, mask, true).is_err());
            }
        }
    }

    #[test]
    fn delivery_inventories_match_bytes_and_normalize_only_windows_manifests() {
        let mut files = Hashes::from([
            ("package/source/input".into(), "digest".into()),
            ("package/manifest.json".into(), "manifest".into()),
            ("trace/unrelated".into(), "other".into()),
        ]);
        let records = json!({"source\\input":"digest"});
        let verify = |files: &Hashes, record: &Value, windows| {
            compare_inventory(files, "package/", "manifest.json", record, windows)
        };
        verify(&files, &records, true).unwrap();
        assert!(verify(&files, &records, false).is_err());
        assert!(
            verify(
                &files,
                &json!({"source\\input":"digest","source/input":"digest"}),
                true
            )
            .is_err()
        );
        files.insert("package/extra".into(), "digest".into());
        assert!(verify(&files, &records, true).is_err());
        files.remove("package/extra");
        *files.get_mut("package/source/input").unwrap() = "corrupted".into();
        assert!(verify(&files, &records, true).is_err());
    }

    #[test]
    fn workspace_transcript_requires_each_verdict_and_matching_test_counts() {
        let cargo =
            "    Finished `test` profile [unoptimized]\r\n     Running unittests src/lib.rs\r\n";
        let verify = |log: &str| workspace_results(log, cargo, false);
        verify(PASS).unwrap();
        assert!(workspace_results(PASS, cargo, true).is_err());
        assert!(workspace_results(PASS, "Finished `test` profile [test]", false).is_err());
        let release = cargo.replace("`test`", "`release`");
        workspace_results(PASS, &release, true).unwrap();
        let both = format!("{PASS}\n{PASS}");
        let docs = format!("{cargo} Doc-tests lib\n");
        workspace_results(&both, &docs, false).unwrap();
        workspace_results(&format!("{both}\n{PASS}"), &docs, false).unwrap();
        assert!(workspace_results(PASS, &docs, false).is_err());
        assert!(workspace_results(&format!("{both}\n{both}"), &docs, false).is_err());
        assert!(verify(&both).is_err());
        let mixed = PASS
            .replace(
                "1 test\n",
                concat!(
                    "3 tests\nrunning 1 test\n",
                    "test a has been running for over 60 seconds\n",
                    "test b ... ignored\ntest c ... ignored, slow\n",
                ),
            )
            .replace("0 ignored", "2 ignored");

        verify(&mixed.replace('\n', "\r\n")).unwrap();
        assert!(verify(&mixed.replace("running 1 test", "running 2 tests")).is_err());
        for (old, new) in [
            ("1 test\n", "2 tests\n"),
            ("1 test\n", "bad tests\n"),
            ("1 test\n", "1 tests\n"),
            ("1 test\n", "1\n"),
            ("running 1 test\n", ""),
            ("test a ... ok", "test a ... FAILED"),
            ("test a ... ok", "test a ... ok\ntest a ... ok"),
            ("test a ... ok", "test a"),
            ("test a ... ok", ""),
            ("test result: ok", "test result: FAILED"),
            ("1 passed", "2 passed"),
            ("0 failed", "1 failed"),
            ("0 ignored", "1 ignored"),
            ("0 filtered", "1 filtered"),
        ] {
            assert!(
                verify(&PASS.replace(old, new)).is_err(),
                "accepted substitution {old:?} -> {new:?}"
            );
        }
        assert!(verify("").is_err());
        assert!(verify("running 1 test\ntest a ... ok").is_err());
        let empty = PASS
            .replace("1 test\ntest a ... ok", "0 tests")
            .replace("1 passed", "0 passed");
        assert!(verify(&empty).is_err());
    }

    #[test]
    fn workspace_log_reads_the_inventoried_bytes_only() {
        let dir = Scratch::new(&std::env::temp_dir(), "workspace-log").unwrap();
        let name = "debug-1.stdout";
        let file = dir.path().join(name);
        std::fs::write(&file, PASS).unwrap();
        let mut files = Hashes::from([(name.to_owned(), sha(&file).unwrap())]);
        let read = |files: &Hashes| workspace_log(dir.path(), files, name);
        assert_eq!(read(&files).unwrap(), PASS);
        std::fs::write(&file, [0xff]).unwrap();
        assert!(
            read(&files)
                .unwrap_err()
                .to_string()
                .contains("changed during verification")
        );
        files.insert(name.to_owned(), sha(&file).unwrap());
        assert!(read(&files).unwrap_err().is::<std::string::FromUtf8Error>());
        std::fs::remove_file(&file).unwrap();
        assert!(read(&files).unwrap_err().is::<std::io::Error>());
        #[cfg(unix)]
        {
            std::fs::create_dir(file).unwrap();
            assert!(read(&files).unwrap_err().is::<std::io::Error>());
        }
    }

    const PASS: &str = "running 1 test\ntest a ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s";
    #[test]
    fn delivery_requires_both_clean_workspace_executions() {
        for windows in [false, true] {
            let scratch = Scratch::new(&std::env::temp_dir(), "delivery-workspace").unwrap();
            let root = scratch.path();
            let mut files = Hashes::new();
            let mut rows = Vec::new();
            let key = if windows { "report" } else { "supervision" };
            for label in ["debug-1", "release-1"] {
                let mut argv = vec![
                    "cargo",
                    "test",
                    "--locked",
                    "--offline",
                    "--workspace",
                    "--all-features",
                ];
                if label == "release-1" {
                    argv.push("--release");
                }
                let mut row = json!({"argv":argv,"passed":true,"exit_code":0});
                let mut report = json!({"pid":1,"cleanup_verified":true,"timed_out":false,"stopped":false,"failure":null});
                for stream in ["stdout", "stderr"] {
                    let name = format!("{label}.{stream}{}", if windows { "" } else { ".log" });
                    let file = root.join(&name);
                    let contents = if stream == "stdout" {
                        PASS.to_owned()
                    } else {
                        let profile = if label == "release-1" {
                            "release"
                        } else {
                            "test"
                        };
                        format!(
                            "Finished `{profile}` profile [fixture]\nRunning unittests src/lib.rs"
                        )
                    };
                    std::fs::write(&file, &contents).unwrap();

                    let hash = sha(&file).unwrap();
                    files.insert(name.clone(), hash.clone());
                    if windows {
                        row[format!("{stream}_sha256")] = json!(hash);
                    } else {
                        row[stream] = json!(name);
                        report[format!("{stream}_bytes")] = json!(contents.len());
                    }
                }
                if windows {
                    row["label"] = json!(label);
                    row["pid"] = json!(1);
                    row["expected_exit_code"] = json!(0);
                    row["cleanup_verified"] = json!(true);
                    report["exit"] = json!(0);
                    report["output_exceeded"] = json!(false);
                } else {
                    row["name"] = json!(label);
                    report["returncode"] = json!(0);
                    report["cancelled"] = json!(false);
                    let name = format!("{label}.process.json");
                    let file = root.join(&name);
                    std::fs::write(&file, serde_json::to_vec(&report).unwrap()).unwrap();
                    files.insert(name, sha(&file).unwrap());
                }
                row[key] = report;
                rows.push(row);
            }
            let controller = json!({"commands":rows});
            let verify = |c: &Value| verify_workspace(root, c, &files, windows);
            verify(&controller).unwrap();
            if windows {
                for stream in ["stdout", "stderr"] {
                    let name = format!("debug-1.{stream}");
                    let path = root.join(&name);
                    let saved = std::fs::read(&path).unwrap();
                    std::fs::remove_file(&path).unwrap();
                    assert!(verify(&controller).unwrap_err().is::<std::io::Error>());
                    std::fs::write(&path, &saved).unwrap();
                }
                let file = root.join("debug-1.stdout");
                let mut changed = controller.clone();
                let mut hashes = files.clone();
                std::fs::write(&file, []).unwrap();
                let empty = sha(&file).unwrap();
                hashes.insert("debug-1.stdout".into(), empty.clone());
                changed["commands"][0]["stdout_sha256"] = json!(empty);
                assert!(
                    verify_workspace(root, &changed, &hashes, true)
                        .unwrap_err()
                        .to_string()
                        .contains("workspace transcript")
                );
                std::fs::write(file, PASS).unwrap();
            }
            assert_eq!(
                verify(&json!({})).unwrap_err().to_string(),
                "missing workspace commands"
            );
            let mut unnamed = controller.clone();
            unnamed["commands"][0][if windows { "label" } else { "name" }] = Value::Null;
            assert_eq!(
                verify(&unnamed).unwrap_err().to_string(),
                "expected JSON string"
            );
            let mut missing = controller.clone();
            missing["commands"].as_array_mut().unwrap().pop();
            assert!(verify(&missing).is_err());
            let mut compile = controller.clone();
            compile["commands"][1]["argv"]
                .as_array_mut()
                .unwrap()
                .push(json!("--no-run"));
            assert!(verify(&compile).is_err());
            let mut duplicate = controller.clone();
            duplicate["commands"]
                .as_array_mut()
                .unwrap()
                .push(compile["commands"][1].clone());
            assert!(
                verify(&duplicate)
                    .unwrap_err()
                    .to_string()
                    .contains("duplicate command")
            );
            let reject = |path: &str, value: Value| {
                let mut bad = controller.clone();
                *bad["commands"][0].pointer_mut(path).unwrap() = value;
                assert!(verify(&bad).is_err(), "{path}");
            };
            reject("/passed", json!(false));
            reject("/exit_code", json!(1));
            for (field, value) in [
                ("stopped", json!(true)),
                ("timed_out", json!(true)),
                ("cleanup_verified", json!(false)),
                ("failure", json!("read")),
            ] {
                reject(&format!("/{key}/{field}"), value);
            }
            if windows {
                reject("/pid", json!(2));
                reject("/cleanup_verified", json!(false));
                reject("/expected_exit_code", json!(1));
                reject("/report/exit", json!(5));
                reject("/report/output_exceeded", json!(true));
                reject("/stderr_sha256", json!("wrong"));
                reject("/stdout_sha256", json!("wrong"));
            } else {
                reject("/supervision/returncode", json!(1));
                reject("/supervision/cancelled", json!(true));
                reject("/supervision/pid", json!(2));
                reject("/stdout", json!("other.stdout.log"));
                for name in ["debug-1.process.json", "debug-1.stderr.log"] {
                    let mut incomplete = files.clone();
                    incomplete.remove(name);
                    assert_eq!(
                        verify_workspace(root, &controller, &incomplete, windows)
                            .unwrap_err()
                            .to_string(),
                        format!("missing {name}")
                    );
                }
                let process = root.join("debug-1.process.json");
                let original = std::fs::read(&process).unwrap();
                std::fs::remove_file(&process).unwrap();
                assert_eq!(
                    verify(&controller)
                        .unwrap_err()
                        .downcast_ref::<std::io::Error>()
                        .unwrap()
                        .kind(),
                    std::io::ErrorKind::NotFound
                );
                std::fs::write(&process, original).unwrap();
                std::fs::write(root.join("debug-1.stderr.log"), b"short").unwrap();
                assert!(
                    verify(&controller)
                        .unwrap_err()
                        .to_string()
                        .contains("transcript mismatch")
                );
                std::fs::write(root.join("debug-1.process.json"), b"{}").unwrap();
                assert!(
                    verify(&controller)
                        .unwrap_err()
                        .to_string()
                        .contains("process receipt mismatch")
                );
            }
        }
    }

    #[test]
    fn delivery_windows_trace_requires_each_outcome_and_the_delivered_dll() {
        let mut files = Hashes::new();
        let mut outcomes = Vec::new();
        for language in ["c", "cpp", "odin"] {
            for (index, case) in WINDOWS_CASES.iter().enumerate() {
                let base = format!("trace/{language}/{case}");
                let digest = match index {
                    0 => EXPECTED_SHA256,
                    1..5 => "sample",
                    _ => EMPTY_SHA256,
                };
                files.insert(format!("{base}/run.stdout"), digest.into());
                if index < 5 {
                    files.insert(format!("{base}/expected.txt"), digest.into());
                }
                if matches!(*case, "invalid-mode" | "unknown-version") {
                    files.insert(format!("{base}/before.json"), "attestation".into());
                }
                let exit = match (index < 5, language) {
                    (true, _) => 0_u32,
                    // Odin assertions on this Windows runtime return an NTSTATUS.
                    (false, "odin") => 0xc000_001d,
                    (false, _) => 3,
                };
                outcomes.push(json!({
                    "case":case,"language":language,"stdout_sha256":digest,
                    "verified":true,"exit":exit
                }));
            }
            files.insert(
                format!("trace/{language}/full-v2/trace.bin"),
                TRACE_SHA256.into(),
            );
        }
        let odin = json!("odin");
        let trace = json!({
            "native_windows_verified":true,"manifest_sha256":"manifest","features":3,
            "c":{"dll_sha256":"dll"},"cpp":{"dll_sha256":"dll"},
            "odin":{"dll_sha256":"dll","compiler_sha256":odin},
            "commands":[{"report":{"cleanup_verified":true}}],"outcomes":outcomes
        });
        let verify = |trace: &Value, files: &Hashes| {
            verify_windows_trace(trace, files, "manifest", "dll", &odin)
        };
        verify(&trace, &files).unwrap();
        let mut substitution = trace.clone();
        substitution["cpp"]["dll_sha256"] = json!("other");
        assert!(verify(&substitution, &files).is_err());
        let mut duplicate = trace.clone();
        duplicate["outcomes"][29] = duplicate["outcomes"][0].clone();
        assert!(verify(&duplicate, &files).is_err());
        let mut accepted = trace.clone();
        accepted["outcomes"][29]["exit"] = json!(0);
        assert!(verify(&accepted, &files).is_err());
        files.insert(
            "trace/odin/wrong-source/before.json".into(),
            "unexpected".into(),
        );
        assert!(verify(&trace, &files).is_err());
        files.remove("trace/odin/wrong-source/before.json");
        files.insert(
            "trace/odin/wrong-source/database.wdb".into(),
            "unexpected".into(),
        );
        assert!(verify(&trace, &files).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn delivery_inventory_rejects_backslash_aliases_on_unix() {
        let mut scratch = Scratch::new(&std::env::temp_dir(), "delivery-alias").unwrap();
        std::fs::write(scratch.path().join("package\\manifest.json"), b"alias").unwrap();
        assert!(qualification_inventory(scratch.path(), &[]).is_err());
        scratch.close().unwrap();
    }
}

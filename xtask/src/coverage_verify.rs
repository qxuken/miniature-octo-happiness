//! Replay parent and optional direct child coverage from a pinned campaign. Only local toolchain
//! programs run. Saved commands and test executables are data.
pub(crate) mod children;
pub(crate) mod macros;
mod tooling;
use crate::{
    assurance::{self, Campaign},
    coverage::{self, Mode},
    source_archive,
    support::{Run, cmd, path, sha, text},
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Args)]
pub struct Options {
    /// Full Git commit to extract from the local repository.
    #[arg(long)]
    revision: String,
    /// Original isolated checkout HEAD when it differed from the revision.
    #[arg(long)]
    fixture_commit: Option<String>,
    /// Directory containing evidence.json, Cargo logs, objects and profiles.
    #[arg(long)]
    input: PathBuf,
    /// Independently recorded SHA-256 of the original evidence.json.
    #[arg(long)]
    evidence_sha256: String,
    #[arg(long)]
    output: PathBuf,
    #[arg(long, default_value = "nightly-2026-10-09")]
    toolchain: String,
    /// Expected package::target labels. Omit to require every eligible object.
    #[arg(long)]
    select: Vec<String>,
    /// Additionally require direct CLI child reports for all selected supported harnesses.
    #[arg(long)]
    require_children: bool,
    /// Require separate tooling summaries for all three xtask parent harnesses.
    #[arg(long)]
    xtask_report: bool,
}

fn array(v: &Value) -> Result<&[Value]> {
    v.as_array().map(Vec::as_slice).context("expected array")
}
fn read(p: &Path) -> Result<Value> {
    regular(p)?;
    serde_json::from_slice(&fs::read(p)?).with_context(|| format!("read {}", p.display()))
}

fn stages(rows: &[Value]) -> Result<BTreeSet<String>> {
    let mut set: BTreeSet<_> = [
        "source",
        "dirty",
        "rustc-version",
        "sysroot",
        "llvm-version",
        "calibration-build",
        "metadata",
        "build",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for case in ["partial", "branch-complete", "complete"] {
        for suffix in ["", "-merge", "-export"] {
            set.insert(format!("calibration-{case}{suffix}"));
        }
    }
    for (i, row) in rows.iter().enumerate() {
        let suffixes: &[_] = match text(&row["status"])? {
            "unqualified-empty-tests" => &["tests"],
            "unqualified-empty-production-scope" => &["tests", "merge", "report", "export"],
            "measured-parent-object" => &["tests", "merge", "report", "export", "html"],
            status => anyhow::bail!("cannot qualify {status}"),
        };
        for suffix in suffixes {
            set.insert(format!("object-{i:03}-{suffix}"));
        }
    }
    Ok(set)
}
fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn regular(p: &Path) -> Result<()> {
    ensure!(
        fs::symlink_metadata(p)?.is_file(),
        "expected regular file {}",
        p.display()
    );
    Ok(())
}
fn check_dir(p: &Path) -> Result<()> {
    ensure!(
        fs::symlink_metadata(p)?.is_dir(),
        "expected directory {}",
        p.display()
    );
    Ok(())
}
fn log(dir: &Path, name: &str) -> Result<String> {
    let file = dir.join(format!("{name}.stdout.log"));
    regular(&file)?;
    Ok(fs::read_to_string(file)?
        .trim_end_matches(['\r', '\n'])
        .to_owned())
}

fn commands<'a>(dir: &Path, e: &'a Value) -> Result<BTreeMap<&'a str, &'a Value>> {
    commands_with_exit(dir, e, |_| 0)
}
fn commands_with_exit<'a>(
    dir: &Path,
    e: &'a Value,
    exit: impl Fn(&str) -> i32,
) -> Result<BTreeMap<&'a str, &'a Value>> {
    let mut commands = BTreeMap::new();
    for c in array(&e["commands"])? {
        let name = text(&c["name"])?;
        ensure!(
            !name.is_empty()
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && commands.insert(name, c).is_none(),
            "invalid or repeated stage {name}"
        );
        let file = dir.join(format!("{name}.process.json"));
        regular(&file)?;
        let v = read(&file)?;
        let code = exit(name);
        let failure = (code != 0).then(|| format!("child exit Some({code})"));
        ensure!(
            v == c["supervision"]
                && c["passed"] == true
                && c["exit_code"] == code
                && c.get("invocation_error") == Some(&Value::Null)
                && v["returncode"] == code
                && v["cleanup_verified"] == true
                && v.get("cleanup_failure") == Some(&Value::Null)
                && v.get("failure") == Some(&json!(failure))
                && v["cancelled"] == false
                && v["timed_out"] == false
                && v["stopped"] == false,
            "unsuccessful or inconsistent process {name}"
        );
        for stream in ["stdout", "stderr"] {
            let filename = format!("{name}.{stream}.log");
            let p = dir.join(&filename);
            regular(&p)?;
            ensure!(
                c[stream] == filename && v[format!("{stream}_bytes")] == fs::metadata(p)?.len(),
                "invalid {stream} receipt for {name}"
            );
        }
    }
    let mut recorded = BTreeSet::new();
    for diagnostic in array(&e["llvm_diagnostics"])? {
        let name = text(&diagnostic["stage"])?;
        let c = commands.get(name).context("missing LLVM command")?;
        ensure!(
            recorded.insert(name)
                && diagnostic["command"] == c["argv"]
                && diagnostic["returncode"] == 0
                && diagnostic["stderr"] == ""
                && c["supervision"]["stderr_bytes"] == 0,
            "LLVM diagnostic at {name}"
        );
    }
    for (name, c) in &commands {
        if matches!(
            Path::new(text(&c["argv"][0])?)
                .file_name()
                .and_then(|s| s.to_str()),
            Some("llvm-cov" | "llvm-profdata")
        ) && *name != "llvm-version"
        {
            ensure!(
                recorded.contains(name),
                "missing LLVM diagnostics for {name}"
            );
        }
    }
    Ok(commands)
}

// Reconstruct target eligibility using Cargo's test flag and the pinned
// manifest, independently of the collector's target classifier.
fn harness(manifest: &toml::Table, t: &Value) -> Result<bool> {
    let name = text(&t["name"])?;
    let kinds = array(&t["kind"])?;
    ensure!(!kinds.is_empty(), "missing target kinds");
    let section = match kinds {
        [k] if k == "bin" || k == "test" => text(k)?,
        ks if ks.iter().all(|k| {
            matches!(
                k.as_str(),
                Some("lib" | "proc-macro" | "staticlib" | "rlib" | "cdylib" | "dylib")
            )
        }) =>
        {
            "lib"
        }
        _ => return Ok(false),
    };
    let entry = match manifest.get(section) {
        None => None,
        Some(lib) if section == "lib" => Some(lib),
        Some(list) => list
            .as_array()
            .context("invalid target list")?
            .iter()
            .find(|r| r.get("name").and_then(|n| n.as_str()) == Some(name)),
    };
    Ok(t["test"] == true
        && entry
            .and_then(|v| v.get("harness"))
            .and_then(|v| v.as_bool())
            != Some(false))
}

fn inventory(dir: &Path, source: &Path, e: &Value, select: &[String]) -> Result<Vec<PathBuf>> {
    let metadata: Value = serde_json::from_str(&log(dir, "metadata")?)?;
    let root = Path::new(text(&metadata["workspace_root"])?);
    let mut targets = BTreeMap::new();
    let mut required = BTreeSet::new();
    for pkg in array(&metadata["packages"])? {
        let manifest = Path::new(text(&pkg["manifest_path"])?);
        let rel = manifest.strip_prefix(root)?;
        ensure!(
            rel.components()
                .all(|p| matches!(p, std::path::Component::Normal(_))),
            "invalid package path"
        );
        let table: toml::Table = toml::from_str(&fs::read_to_string(source.join(rel))?)?;
        ensure!(
            table
                .get("package")
                .and_then(|v| v.get("name"))
                .and_then(|v| v.as_str())
                == Some(text(&pkg["name"])?),
            "package identity mismatch"
        );
        for t in array(&pkg["targets"])? {
            let key = (
                text(&pkg["id"])?.to_owned(),
                text(&t["name"])?.to_owned(),
                t["kind"].to_string(),
            );
            if harness(&table, t)? {
                required.insert(key.clone());
            }
            ensure!(
                targets.insert(key, (pkg, t)).is_none(),
                "duplicate Cargo target"
            );
        }
    }
    let mut emitted = BTreeMap::new();
    let mut complete = false;
    for line in log(dir, "build")?.lines() {
        ensure!(!complete, "messages after build completion");
        let item: Value = serde_json::from_str(line)?;
        complete = item["reason"] == "build-finished" && item["success"] == true;
        if item["reason"] != "compiler-artifact" || item["executable"].is_null() {
            continue;
        }
        let object = text(&item["executable"])?.to_owned();
        let identity = json!([item["package_id"], item["target"], item["profile"]["test"]]);
        ensure!(
            emitted
                .insert(object, identity.clone())
                .is_none_or(|old| old == identity),
            "conflicting Cargo artifacts"
        );
    }
    ensure!(complete, "incomplete build");
    let mut found = BTreeSet::new();
    let mut selected = Vec::new();
    let mut labels = BTreeSet::new();
    let by_hash = dir.join("by-hash");
    let saved = by_hash.try_exists()?;
    if saved {
        check_dir(&by_hash)?;
    }
    for r in array(&e["artifacts"])? {
        let object = text(&r["object"])?;
        let row = emitted
            .remove(object)
            .context("unknown or repeated object")?;
        let key = (
            text(&row[0])?.to_owned(),
            text(&row[1]["name"])?.to_owned(),
            row[1]["kind"].to_string(),
        );
        let (id, &(pkg, t)) = targets
            .get_key_value(&key)
            .context("unknown Cargo target")?;
        let label = format!("{}::{}", text(&pkg["name"])?, key.1);
        let eligible = row[2].as_bool().context("test flag")? && required.contains(id);
        let chosen = eligible && (select.is_empty() || select.contains(&label));
        ensure!(
            row[1] == *t
                && r["profile_test"] == row[2]
                && r["package_id"] == row[0]
                && r["label"] == label
                && r["kind"] == t["kind"]
                && r["eligible"] == eligible
                && r["selected"] == chosen
                && Path::new(text(&pkg["manifest_path"])?).parent()
                    == Some(Path::new(text(&r["cwd"])?)),
            "artifact mismatch {label}"
        );
        let hash = text(&r["object_sha256"])?;
        ensure!(hex(hash, 64), "invalid object hash");
        let file = if saved {
            by_hash.join(hash)
        } else {
            let p = PathBuf::from(object);
            ensure!(
                dunce::canonicalize(&p)?.starts_with(dir.join("build")),
                "object outside build"
            );
            p
        };
        regular(&file)?;
        ensure!(sha(&file)? == hash, "object hash mismatch {label}");
        if eligible {
            found.insert(id.clone());
        }
        if chosen {
            let result = array(&e["results"])?
                .get(selected.len())
                .context("missing selected object")?;
            ensure!(
                r.as_object()
                    .context("artifact row")?
                    .iter()
                    .all(|(k, v)| result.get(k) == Some(v)),
                "selected object mismatch"
            );
            labels.insert(label);
            selected.push(file);
        }
    }
    ensure!(
        found == required
            && emitted.is_empty()
            && !selected.is_empty()
            && selected.len() == array(&e["results"])?.len()
            && select.iter().all(|s| labels.contains(s)),
        "selection or Cargo inventory incomplete"
    );
    Ok(selected)
}

fn profiles(dir: &Path, rows: &Value) -> Result<Vec<PathBuf>> {
    check_dir(dir)?;
    let mut disk = BTreeSet::new();
    for entry in fs::read_dir(dir)? {
        let p = entry?.path();
        if p.extension().is_some_and(|s| s == "profraw") {
            disk.insert(p);
        }
    }
    let mut files = Vec::new();
    for q in array(rows)? {
        let name = profile_name(q)?;
        let file = dir.join(name);
        regular(&file)?;
        ensure!(
            disk.remove(&file) && q["sha256"] == sha(&file)?,
            "profile mismatch {name}"
        );
        files.push(file);
    }
    ensure!(disk.is_empty(), "unreported profile");
    Ok(files)
}

fn verdict(stdout: &str) -> Result<(u64, u64)> {
    let re = regex::Regex::new(
        r"^test result: ok\. ([0-9]+) passed; 0 failed; ([0-9]+) ignored; 0 measured; 0 filtered out; finished in [0-9]+(?:\.[0-9]+)?s$",
    )?;
    let mut last = None;
    for line in stdout.lines().filter(|l| !l.is_empty()) {
        last = None;
        if line.starts_with("test result:") {
            let m = re.captures(line).context("invalid libtest verdict")?;
            last = Some((m[1].parse()?, m[2].parse()?));
        }
    }
    last.context("missing final stdout verdict")
}

// LLVM retains paths from #[path] attributes. Resolve them lexically within
// the original checkout, which may no longer exist on the replay host.
fn checkout_key(root: &Path, file: &Path) -> Result<PathBuf> {
    use std::path::Component;
    let mut key = PathBuf::new();
    for component in file.strip_prefix(root)?.components() {
        match component {
            Component::Normal(part) => key.push(part),
            Component::CurDir => (),
            Component::ParentDir if key.pop() => (),
            _ => anyhow::bail!("source outside checkout"),
        }
    }
    Ok(key)
}

fn source_key(root: &Path, file: &Path) -> Result<PathBuf> {
    let key = checkout_key(root, file)?;
    ensure!(
        ["src", "crates", "apps"]
            .iter()
            .any(|prefix| key.starts_with(prefix)),
        "outside production sources"
    );
    Ok(key)
}

fn target_set(metadata: &Value) -> Result<BTreeMap<PathBuf, Value>> {
    let root = text(&metadata["workspace_root"])?;
    let mut packages = BTreeMap::new();
    for package in array(&metadata["packages"])? {
        let manifest = Path::new(text(&package["manifest_path"])?)
            .strip_prefix(root)?
            .to_owned();
        let mut targets = package["targets"].clone();
        for t in targets.as_array_mut().context("package targets")? {
            t["src_path"] = json!(Path::new(text(&t["src_path"])?).strip_prefix(root)?);
        }
        ensure!(
            packages.insert(manifest, targets).is_none(),
            "duplicate manifest"
        );
    }
    Ok(packages)
}

struct Replay<'a> {
    dir: &'a Path,
    llvm: PathBuf,
    commands: BTreeMap<&'a str, &'a Value>,
    exclusions: &'a str,
    original: &'a Path,
    inputs: &'a Value,
}

impl Replay<'_> {
    fn object(&self, c: &mut Campaign<'_>, i: usize, r: &Value, bin: &Path) -> Result<String> {
        let name = format!("object-{i:03}");
        let dir = self.dir.join(&name);
        check_dir(&dir)?;
        ensure!(
            read(&dir.join("evidence.json"))? == *r,
            "object receipt drift"
        );
        let stage = format!("{name}-tests");
        let command = self
            .commands
            .get(stage.as_str())
            .context("missing execution")?;
        ensure!(
            command["argv"] == json!([r["object"]])
                && command["cwd"] == r["cwd"]
                && r["test_exit"] == 0
                && r["child_profiles_qualified"] == false
                && command["supervision"]["pid"] == r["pid"],
            "process attribution mismatch"
        );
        let pid = r["pid"].as_u64().filter(|p| *p > 0).context("parent PID")?;
        let (passed, ignored) = verdict(&log(self.dir, &stage)?)?;
        let raw = profiles(&dir.join("profiles"), &r["all_raw_profiles"])?;
        let all = array(&r["all_raw_profiles"])?;
        let (parent, children): (Vec<_>, Vec<_>) = all.iter().partition(|p| p["pid"] == pid);
        let mut csv = format!(
            "{},{},{passed},{ignored},{},{},",
            text(&r["label"])?,
            text(&r["status"])?,
            parent.len(),
            children.len()
        );
        if passed == 0 {
            ensure!(
                r["status"] == "unqualified-empty-tests"
                    && r["tests_passed"].is_null()
                    && r["profile_sha256"].is_null()
                    && r["totals_for_this_object_only"].is_null(),
                "invalid empty run"
            );
            csv.push(',');
        } else {
            ensure!(
                r["tests_passed"] == passed
                    && !parent.is_empty()
                    && r["parent_profiles"] == json!(parent)
                    && r["child_profiles_unqualified"] == json!(children),
                "parent/child or pass count mismatch"
            );
            let stage = format!("{name}-merge");
            let args = array(&self.commands.get(stage.as_str()).context("missing merge")?["argv"])?;
            ensure!(
                args.len() == parent.len() + 5
                    && args[1] == "merge"
                    && args[2] == "-sparse"
                    && args[3..3 + parent.len()]
                        .iter()
                        .zip(&parent)
                        .all(|(arg, p)| arg == &p["path"])
                    && args[args.len() - 2] == "-o",
                "recorded merge did not use the exact parent set"
            );
            regular(&dir.join("parent.profdata"))?;
            ensure!(
                sha(&dir.join("parent.profdata"))? == r["profile_sha256"],
                "saved profile drift"
            );
            let merged = c.output.join(format!("{name}.profdata"));
            let mut args = vec![
                path(self.llvm.join("llvm-profdata")),
                path("merge"),
                path("-sparse"),
            ];
            for (q, file) in all.iter().zip(raw) {
                if q["pid"] == pid {
                    args.push(path(file));
                }
            }
            args.extend([path("-o"), path(&merged)]);
            coverage::checked_llvm(c, args, &format!("{name}-merge"))?;
            let fresh = coverage::checked_llvm(
                c,
                vec![
                    path(self.llvm.join("llvm-cov")),
                    path("export"),
                    path(bin),
                    path(format!("-instr-profile={}", merged.display())),
                    path(format!("-ignore-filename-regex={}", self.exclusions)),
                ],
                &format!("{name}-export"),
            )?;
            let export: Value = serde_json::from_str(&fresh)?;
            ensure!(
                export == read(&dir.join("export.json"))?
                    && export
                        == serde_json::from_str::<Value>(&log(
                            self.dir,
                            &format!("{name}-export")
                        )?)?,
                "LLVM export drift"
            );
            let data = coverage::export_data(&export)?;
            // serde_json's decimal parser can round derived percentages on a second serialization.
            let totals = &data["totals"];
            for (metric, values) in totals.as_object().context("totals")? {
                let saved = &r["totals_for_this_object_only"][metric];
                for (key, value) in values.as_object().context("metric")? {
                    if key == "percent" {
                        let n = value.as_f64().context("percent")?;
                        ensure!(
                            (n - saved[key].as_f64().context("saved percent")?).abs()
                                <= 2. * f64::EPSILON * n.max(1.),
                            "percentage drift"
                        );
                    } else {
                        ensure!(saved[key] == *value, "{metric} count drift");
                    }
                }
            }
            let branches = &totals["branches"];
            let count = branches["count"].as_u64().context("branches")?;
            let covered = branches["covered"].as_u64().context("covered")?;
            ensure!(covered <= count, "impossible branch count");
            if count == 0 {
                ensure!(
                    r["status"] == "unqualified-empty-production-scope",
                    "empty scope qualified"
                );
            } else {
                let mut files = Vec::new();
                let mut keys = BTreeSet::new();
                for f in array(&data["files"])? {
                    let file = text(&f["filename"])?;
                    let rel = source_key(self.original, Path::new(file))?;
                    ensure!(
                        self.inputs
                            .get(rel.to_str().context("source path")?)
                            .is_some()
                            && keys.insert(rel),
                        "unbound or repeated source {file}"
                    );
                    files.push(file);
                }
                ensure!(
                    !files.is_empty()
                        && r["measured_files"] == json!(files)
                        && r["status"] == "measured-parent-object",
                    "source scope drift"
                );
            }
            csv.push_str(&format!("{covered},{count}"));
        }
        Ok(format!("{csv},{}\n", text(&r["object_sha256"])?))
    }
}

fn verify(c: &mut Campaign<'_>, opts: Options, dir: &Path) -> Result<()> {
    let pin = dir.join("evidence.json");
    regular(&pin)?;
    ensure!(
        sha(&pin)? == opts.evidence_sha256,
        "campaign digest mismatch"
    );
    let e = read(&pin)?;
    let expected = opts.fixture_commit.as_ref().unwrap_or(&opts.revision);
    ensure!(
        hex(&opts.revision, 40)
            && hex(expected, 40)
            && e["source"] == *expected
            && e["dirty"] == false
            && e["cancelled"] == false
            && log(dir, "source")? == *expected
            && log(dir, "dirty")?.is_empty(),
        "source identity mismatch"
    );
    let commands = commands(dir, &e)?;
    ensure!(
        commands
            .keys()
            .map(|k| k.to_string())
            .collect::<BTreeSet<_>>()
            == stages(array(&e["results"])?)?,
        "incomplete or unexpected stage set"
    );
    let output = c.output.clone();
    let (revision, src, _) =
        source_archive::revision(&output, &opts.revision, None, |args, name, limit| {
            c.command(args, name, None, limit)
        })?;
    let inputs = &e["source_hashes"];
    ensure!(
        revision == opts.revision
            && *inputs == json!(assurance::snapshot(&src)?)
            && inputs["tools/coverage-fixture.rs"] == e["fixture_sha256"],
        "source inventory mismatch"
    );
    let toolchain = format!("+{}", opts.toolchain);
    let compiler = c.command(cmd(["rustc", &toolchain, "-vV"]), "compiler", None, 30.)?;
    let sysroot = c.command(
        cmd(["rustc", &toolchain, "--print", "sysroot"]),
        "sysroot",
        None,
        30.,
    )?;
    let host = compiler
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .context("compiler host")?;
    let llvm = Path::new(&sysroot)
        .join("lib/rustlib")
        .join(host)
        .join("bin");
    let version = c.command(
        vec![path(llvm.join("llvm-cov")), path("--version")],
        "llvm-version",
        None,
        30.,
    )?;
    ensure!(
        e["compiler"] == compiler
            && e["llvm_cov"] == version
            && compiler == log(dir, "rustc-version")?
            && version == log(dir, "llvm-version")?,
        "compiler or LLVM mismatch"
    );
    let mode = if e["flags"] == json!(Mode::Condition.flags()) {
        Mode::Condition
    } else {
        ensure!(
            e["flags"] == json!(Mode::Branch.flags()),
            "unsupported coverage flags"
        );
        Mode::Branch
    };
    ensure!(
        commands.get("build").context("missing build")?["argv"]
            == json!([
                "cargo",
                toolchain,
                "test",
                "--offline",
                "--locked",
                "--workspace",
                "--all-features",
                "--no-run",
                "--message-format=json"
            ]),
        "wrong build profile"
    );
    for case in ["partial", "branch-complete", "complete"] {
        coverage::validate_calibration(&e["calibration"][case], mode, case)?;
    }
    let local = c.command_at(
        cmd([
            "cargo",
            &toolchain,
            "metadata",
            "--offline",
            "--locked",
            "--no-deps",
            "--format-version=1",
        ]),
        "local-metadata",
        None,
        120.,
        &src,
    )?;
    let recorded: Value = serde_json::from_str(&log(dir, "metadata")?)?;
    ensure!(
        target_set(&serde_json::from_str(&local)?)? == target_set(&recorded)?,
        "workspace target set changed"
    );
    let files = inventory(dir, &src, &e, &opts.select)?;
    profiles(
        &dir.join("build-profiles"),
        &e["build_profiles_unqualified"],
    )?;
    let original = Path::new(text(&commands.get("build").context("build")?["cwd"])?);
    let exclusions = text(&e["exclusions"])?;
    ensure!(
        exclusions == coverage::with_sysroot(c.run, Path::new(&sysroot))?,
        "different source exclusion policy"
    );
    let replay = Replay {
        dir,
        llvm,
        commands,
        exclusions,
        original,
        inputs,
    };
    let rows = array(&e["results"])?;
    let mut csv = String::from(
        "label,status,passed,ignored,parent_profiles,child_profiles,covered_branches,branches,object_sha256\n",
    );
    let mut measured = 0;
    let mut direct = Vec::new();
    let mut tools = BTreeMap::new();
    for (i, (row, bin)) in rows.iter().zip(&files).enumerate() {
        csv.push_str(
            &replay
                .object(c, i, row, bin)
                .with_context(|| format!("object {i}: {}", row["label"]))?,
        );
        if opts.require_children && children::policy(text(&row["label"])?).is_some() {
            direct.push(replay.children(c, i, row, array(&e["artifacts"])?)?);
        }
        if opts.xtask_report && tooling::TARGETS.contains(&text(&row["label"])?) {
            let result = replay.tooling(c, i, row, bin)?;
            ensure!(
                tools.insert(text(&row["label"])?, result).is_none(),
                "duplicate tooling harness"
            );
        }
        measured += usize::from(row["status"] == "measured-parent-object");
    }
    let qualified = measured == rows.len();
    let status = if qualified {
        "completed-separated-reports"
    } else {
        "degraded-separated-reports"
    };
    ensure!(
        e["passed"] == qualified && e["status"] == status && sha(&pin)? == opts.evidence_sha256,
        "campaign verdict drift"
    );
    let summary = json!({"revision":revision,"collector_commit":expected,"evidence_sha256":opts.evidence_sha256,
        "selection":opts.select,"toolchain":opts.toolchain,"llvm_cov_sha256":sha(&replay.llvm.join("llvm-cov"))?,
        "llvm_profdata_sha256":sha(&replay.llvm.join("llvm-profdata"))?,"status":status,"measured":measured,
        "attempted":rows.len(),"unqualified":rows.len()-measured,"all_selected_qualified":qualified});
    fs::write(output.join("reports.csv"), csv)?;
    fs::write(
        output.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    if opts.require_children {
        ensure!(!direct.is_empty(), "no supported CLI child selections");
        let report = json!({"revision":revision,"evidence_sha256":opts.evidence_sha256,"direct_children":direct});
        fs::write(
            output.join("children.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        c.evidence["child_replay"] = report;
    }
    if opts.xtask_report {
        ensure!(
            tools.len() == tooling::TARGETS.len(),
            "expected all xtask harnesses"
        );
        let report = json!({"revision":revision,"evidence_sha256":opts.evidence_sha256,
            "scope":tooling::SCOPE,"targets":tools});
        fs::write(
            output.join("xtask.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        c.evidence["tooling_replay"] = report;
    }
    c.evidence["replay"] = summary;
    c.evidence["verified"] = json!(true);
    Ok(())
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let input = dunce::canonicalize(assurance::absolute(&run.root, &opts.input))?;
    let out = assurance::fresh_output(&run.root, &opts.output)?;
    ensure!(!out.starts_with(&input), "output inside input");
    let mut c = Campaign::new_private(
        run,
        &out,
        "Replay integrity of selected parent coverage objects. Qualification recorded separately.",
    )?;
    c.evidence["verified"] = json!(false);
    let result = verify(&mut c, opts, &input);
    c.finish(result)?;
    eprintln!("{}", fs::read_to_string(out.join("summary.json"))?);
    Ok(())
}

pub(crate) use tooling::receipt as tooling_receipt;

pub(crate) fn profile_name(raw: &Value) -> Result<&str> {
    let name = Path::new(text(&raw["path"])?)
        .file_name()
        .and_then(|s| s.to_str())
        .context("profile name")?;
    let (pid, suffix) = name.split_once('-').context("profile PID")?;
    let pid = pid.parse::<u32>()?;
    ensure!(
        pid > 0
            && raw["pid"] == pid
            && raw["name_valid"] == true
            && suffix.len() > 8
            && suffix.ends_with(".profraw"),
        "profile mismatch {name}"
    );
    Ok(name)
}

pub(crate) fn receipt_hash(value: &Value) -> Result<&str> {
    let hash = text(value)?;
    ensure!(
        hex(hash, 64) && hash.bytes().all(|b| !b.is_ascii_uppercase()),
        "invalid coverage digest"
    );
    Ok(hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;
    fn temp() -> Scratch {
        Scratch::new(&std::env::temp_dir(), "coverage-replay").unwrap()
    }

    #[test]
    fn digest_checks_length_and_alphabet_independently() {
        assert!(hex("019aFE", 6));
        assert!(!hex("019aF", 6));
        assert!(!hex("019aF0e", 6));
        assert!(!hex("019aFg", 6));
    }

    #[test]
    fn shared_sources_resolve_only_inside_the_production_tree() {
        let root = Path::new("/old");
        assert_eq!(
            source_key(root, Path::new("/old/apps/client/src/../../support/a.rs")).unwrap(),
            Path::new("apps/support/a.rs")
        );
        for p in [
            "/old/src/../../old/src/a.rs",
            "/old/src/../tests/a.rs",
            "/other/apps/a.rs",
            "/old/src2/a.rs",
        ] {
            assert!(source_key(root, Path::new(p)).is_err(), "{p}");
        }
        assert!(
            source_key(root, Path::new("/other/apps/a.rs"))
                .unwrap_err()
                .is::<std::path::StripPrefixError>()
        );
    }

    #[test]
    fn only_a_final_complete_stdout_summary_is_a_verdict() {
        let valid = "test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.50s";
        assert_eq!(verdict(&format!("{valid}\r\n\r\n")).unwrap(), (3, 1));
        assert_eq!(
            verdict(&format!(
                "{valid}\n{}",
                valid.replace("3 passed", "0 passed")
            ))
            .unwrap(),
            (0, 1)
        );
        for log in [
            "".into(),
            format!("diagnostic {valid}"),
            format!("{valid}\npartial"),
            format!("test result: FAILED\n{valid}"),
            valid.replace("0 failed", "1 failed"),
            valid.replace("3 passed", "18446744073709551616 passed"),
            valid.replace("1 ignored", "18446744073709551616 ignored"),
        ] {
            assert!(verdict(&log).is_err(), "{log:?}");
        }
    }

    #[test]
    fn harness_reconstruction_respects_matching_manifest_sections() {
        let table: toml::Table =
            toml::from_str("[lib]\nharness=false\n[[test]]\nname='custom'\nharness=false").unwrap();
        for (kind, name, test, expected) in [
            (json!(["lib", "cdylib"]), "p", true, false),
            (json!(["lib"]), "p", true, false),
            (json!(["lib", "test"]), "p", true, false),
            (json!(["test"]), "custom", true, false),
            (json!(["test"]), "ordinary", true, true),
            (json!(["bin"]), "custom", true, true),
            (json!(["test"]), "ordinary", false, false),
            (json!(["bench"]), "ordinary", true, false),
        ] {
            assert_eq!(
                harness(&table, &json!({"kind":kind,"name":name,"test":test})).unwrap(),
                expected
            );
        }
        assert!(harness(&table, &json!({"kind":[],"name":"x"})).is_err());
        assert!(harness(&table, &json!({"kind":["test"],"test":true})).is_err());
        assert!(harness(&table, &json!({"kind":"test","name":"custom"})).is_err());
        let invalid = toml::from_str("test = 1").unwrap();
        assert!(
            harness(
                &invalid,
                &json!({"kind":["test"],"name":"custom","test":true})
            )
            .is_err()
        );
        let bin = toml::from_str("[[bin]]\nname='custom'\nharness=false").unwrap();
        assert!(!harness(&bin, &json!({"kind":["bin"],"name":"custom","test":true})).unwrap());
        assert!(
            !harness(
                &bin,
                &json!({"kind":["lib", "test"],"name":"custom","test":true})
            )
            .unwrap()
        );
        assert!(
            harness(
                &bin,
                &json!({"kind":["proc-macro"],"name":"custom","test":true})
            )
            .unwrap()
        );
    }

    #[test]
    fn profiles_require_an_exact_set_of_regular_files_and_matching_pids() {
        let temp = temp();
        let dir = temp.path();
        let p = dir.join("12-x.profraw");
        fs::write(&p, b"raw").unwrap();
        let q = json!({"path":"/previous/12-x.profraw","pid":12,"sha256":sha(&p).unwrap(),"name_valid":true});
        fs::write(dir.join("readme.txt"), "info").unwrap();
        let rows = json!([q]);
        assert_eq!(profiles(dir, &rows).unwrap(), std::slice::from_ref(&p));
        assert!(profiles(dir, &json!([])).is_err());
        assert!(profiles(dir, &json!([q, q])).is_err());
        let mut wrong = rows.clone();
        wrong[0]["pid"] = json!(123);
        assert!(profiles(dir, &wrong).is_err());
        fs::write(&p, b"other").unwrap();
        assert!(profiles(dir, &rows).is_err());
        fs::remove_file(&p).unwrap();
        assert!(profiles(dir, &rows).is_err());
        fs::write(dir.join("source"), b"raw").unwrap();
        std::os::unix::fs::symlink("source", &p).unwrap();
        assert!(profiles(dir, &rows).is_err());
    }

    #[test]
    fn process_receipt_preserves_exact_elapsed_time_before_and_after_reload() {
        let temp = temp();
        let dir = temp.path();
        // A macOS coverage-macros build produced this exact duration.
        let elapsed = std::time::Duration::new(2, 567_910_959).as_secs_f64();
        let supervision = json!({"elapsed_seconds":elapsed,"cleanup_verified":true,"cleanup_failure":null,"failure":null,
            "cancelled":false,"stopped":false,"timed_out":false,"returncode":0,
            "stdout_bytes":0,"stderr_bytes":0});
        let mut evidence = json!({"commands":[{"name":"build","argv":["cargo","build"],"passed":true,
            "exit_code":0,"invocation_error":null,"supervision":supervision,"stdout":"build.stdout.log",
            "stderr":"build.stderr.log"}],"llvm_diagnostics":[]});
        fs::write(dir.join("build.stdout.log"), "").unwrap();
        fs::write(dir.join("build.stderr.log"), "").unwrap();
        let file = dir.join("build.process.json");
        fs::write(&file, serde_json::to_vec_pretty(&supervision).unwrap()).unwrap();
        let saved = read(&file).unwrap();
        assert_eq!(
            saved["elapsed_seconds"].as_f64().unwrap().to_bits(),
            elapsed.to_bits()
        );
        commands(dir, &evidence).unwrap();
        let bytes = serde_json::to_vec_pretty(&evidence).unwrap();
        commands(dir, &serde_json::from_slice(&bytes).unwrap()).unwrap();
        evidence["commands"][0]["supervision"]["elapsed_seconds"] = json!(elapsed.next_up());
        assert!(commands(dir, &evidence).is_err());
    }

    #[test]
    fn process_receipts_require_complete_logs_cleanup_and_unique_stages() {
        let temp = temp();
        let dir = temp.path();
        let v = json!({"cleanup_verified":true,"cleanup_failure":null,"failure":null,"cancelled":false,"stopped":false,"timed_out":false,"returncode":0,"stdout_bytes":2,"stderr_bytes":0});
        let c = json!({"name":"run","argv":["test"],"stdout":"run.stdout.log","stderr":"run.stderr.log","passed":true,"invocation_error":null,"exit_code":0,"supervision":v});
        let mut e = json!({"commands":[c],"llvm_diagnostics":[]});
        let report = dir.join("run.process.json");
        fs::write(&report, v.to_string()).unwrap();
        fs::write(dir.join("run.stdout.log"), "ok").unwrap();
        fs::write(dir.join("run.stderr.log"), "").unwrap();
        assert!(commands(dir, &e).is_ok());
        // An explicit null is a recorded absence. Keep the sidecar in sync
        // so each rejection tests the field itself, not a digest mismatch.
        for (parent, fields) in [
            (
                false,
                &[
                    "invocation_error",
                    "passed",
                    "exit_code",
                    "stdout",
                    "stderr",
                ][..],
            ),
            (
                true,
                &[
                    "cleanup_failure",
                    "failure",
                    "cleanup_verified",
                    "timed_out",
                    "cancelled",
                    "stopped",
                    "returncode",
                    "stdout_bytes",
                    "stderr_bytes",
                ][..],
            ),
        ] {
            for &field in fields {
                let mut bad = e.clone();
                let row = &mut bad["commands"][0];
                let obj = if parent {
                    &mut row["supervision"]
                } else {
                    &mut *row
                };
                obj.as_object_mut().unwrap().remove(field).unwrap();
                fs::write(&report, row["supervision"].to_string()).unwrap();
                assert!(commands(dir, &bad).is_err(), "missing {field}");
            }
        }
        fs::write(&report, v.to_string()).unwrap();
        let mut rejected = e.clone();
        let row = &mut rejected["commands"][0];
        row["exit_code"] = json!(1);
        row["supervision"]["returncode"] = json!(1);
        row["supervision"]["failure"] = json!("child exit Some(1)");
        fs::write(&report, row["supervision"].to_string()).unwrap();
        assert!(commands_with_exit(dir, &rejected, |_| 1).is_ok());
        assert!(commands(dir, &rejected).is_err());
        rejected["commands"][0]["supervision"]["failure"] = json!("other failure");
        fs::write(&report, rejected["commands"][0]["supervision"].to_string()).unwrap();
        assert!(commands_with_exit(dir, &rejected, |_| 1).is_err());
        fs::write(&report, v.to_string()).unwrap();
        assert!(commands(dir, &json!({"commands":[c,c],"llvm_diagnostics":[]})).is_err());
        for (field, bad) in [
            ("cleanup_verified", json!(false)),
            ("timed_out", json!(true)),
            ("stdout_bytes", json!(3)),
            ("returncode", json!(1)),
        ] {
            let mut changed = v.clone();
            changed[field] = bad;
            fs::write(&report, changed.to_string()).unwrap();
            assert!(commands(dir, &e).is_err());
            e["commands"][0]["supervision"] = changed;
            assert!(commands(dir, &e).is_err());
            e["commands"][0]["supervision"] = v.clone();
        }
    }

    #[test]
    fn llvm_execution_requires_a_matching_diagnostic_except_for_version() {
        let scratch = temp();
        let dir = scratch.path();
        let v = json!({"cleanup_verified":true,"cleanup_failure":null,"failure":null,"cancelled":false,"stopped":false,"timed_out":false,"returncode":0,"stdout_bytes":0,"stderr_bytes":0});
        for (stage, tool, required) in [
            ("export", "/bin/llvm-cov", true),
            ("merge", "/bin/llvm-profdata", true),
            ("llvm-version", "/bin/llvm-cov", false),
            ("build", "cargo", false),
        ] {
            let stdout = format!("{stage}.stdout.log");
            let stderr = format!("{stage}.stderr.log");
            fs::write(dir.join(&stdout), "").unwrap();
            fs::write(dir.join(&stderr), "").unwrap();
            fs::write(dir.join(format!("{stage}.process.json")), v.to_string()).unwrap();
            let row = json!({"name":stage,"argv":[tool],"stdout":stdout,"stderr":stderr,"passed":true,"invocation_error":null,"exit_code":0,"supervision":v});
            let mut e = json!({"commands":[row],"llvm_diagnostics":[]});
            assert_eq!(commands(dir, &e).is_err(), required, "{stage}");
            if required {
                let diagnostic = json!({"stage":stage,"command":[tool],"returncode":0,"stderr":""});
                e["llvm_diagnostics"] = json!([diagnostic]);
                assert!(commands(dir, &e).is_ok());
                e["llvm_diagnostics"] = json!([diagnostic, diagnostic]);
                assert!(commands(dir, &e).is_err());
                e["llvm_diagnostics"] = json!([diagnostic]);
                e["llvm_diagnostics"][0]["stage"] = json!("unknown");
                assert_eq!(
                    commands(dir, &e).unwrap_err().to_string(),
                    "missing LLVM command"
                );
                e["llvm_diagnostics"][0]["stage"] = Value::Null;
                assert_eq!(
                    commands(dir, &e).unwrap_err().to_string(),
                    text(&Value::Null).unwrap_err().to_string()
                );
            }
            e["llvm_diagnostics"] = Value::Null;
            assert!(commands(dir, &e).is_err());
            e["llvm_diagnostics"] = json!([]);
            e["commands"][0]["name"] = Value::Null;
            assert_eq!(
                commands(dir, &e).unwrap_err().to_string(),
                text(&Value::Null).unwrap_err().to_string()
            );
            e["commands"] = Value::Null;
            assert!(commands(dir, &e).is_err());
        }
    }
    #[test]
    fn replay_requires_exact_objects_and_explicit_selection() {
        let tmp = temp();
        let dir = tmp.path();
        let saved = dir.join("by-hash");
        fs::create_dir(&saved).unwrap();
        fs::write(dir.join("Cargo.toml"), "[package]\nname='pkg'").unwrap();
        let hash = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(b"test"));
        let target = json!({"name":"unit","kind":["test"],"test":true});
        let pkg = json!({"manifest_path":"/checkout/Cargo.toml","name":"pkg","id":"id","targets":[target]});
        let metadata = json!({"workspace_root":"/checkout","packages":[pkg]});
        fs::write(dir.join("metadata.stdout.log"), metadata.to_string()).unwrap();
        let item = json!({"reason":"compiler-artifact","target":target,"package_id":"id","profile":{"test":true},"executable":"/old/bin"});
        let complete = json!({"reason":"build-finished","success":true});
        let build = dir.join("build.stdout.log");
        fs::write(&build, format!("{item}\n{complete}")).unwrap();
        let r = json!({"object":"/old/bin","label":"pkg::unit","package_id":"id","profile_test":true,"kind":["test"],"cwd":"/checkout","object_sha256":hash,"eligible":true,"selected":true});
        let e = json!({"artifacts":[r],"results":[r]});
        assert!(inventory(dir, dir, &e, &[]).is_err());
        fs::write(saved.join(&hash), b"test").unwrap();
        assert_eq!(inventory(dir, dir, &e, &[]).unwrap().len(), 1);
        assert!(inventory(dir, dir, &e, &["missing".into()]).is_err());
        for rows in [json!([]), json!([r, r])] {
            let mut changed = e.clone();
            changed["results"] = rows;
            assert!(inventory(dir, dir, &changed, &[]).is_err());
        }
        let mut conflict = item.clone();
        conflict["profile"]["test"] = json!(false);
        fs::write(&build, format!("{item}\n{conflict}\n{complete}")).unwrap();
        assert!(inventory(dir, dir, &e, &[]).is_err());
        fs::write(&build, item.to_string()).unwrap();
        assert!(inventory(dir, dir, &e, &[]).is_err());
        fs::write(&build, format!("{item}\n{complete}")).unwrap();
        fs::write(saved.join(hash), b"swap").unwrap();
        assert!(inventory(dir, dir, &e, &[]).is_err());
    }
}

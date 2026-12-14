//! Hosted workers omit the local runner and attempt seal. Use the pinned
//! extracted inventory and GitHub job identity instead of fabricating either.
use super::super::{digest, extract, worker::hosts::ReplaySet};
use super::{Dispatch, load};
use crate::{
    assurance::Campaign,
    delivery,
    support::{Run, qualification_inventory},
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Args)]
pub struct Options {
    #[command(flatten)]
    dispatch: super::Options,
    /// Directory containing pins.json and one extracted directory per supplied artifact.
    #[arg(long)]
    input: PathBuf,
    #[arg(long)]
    pins_sha256: String,
    #[arg(long)]
    output: PathBuf,
}

fn inventory(dir: &Path, pin: &str) -> Result<usize> {
    let hashes = qualification_inventory(dir, &[])?;
    let mut lines = String::new();
    for (file, hash) in &hashes {
        ensure!(
            file.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b)),
            "unexpected receipt path"
        );
        lines.push_str(&format!("{hash}  {file}\n"));
    }
    ensure!(
        digest(lines.as_bytes()) == pin,
        "artifact inventory mismatch"
    );
    Ok(hashes.len())
}

fn inputs(dir: &Path, pin: &str) -> Result<BTreeMap<String, String>> {
    ensure!(dir.symlink_metadata()?.is_dir(), "invalid hosted inputs");
    let file = dir.join("pins.json");
    let meta = file.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= 1024 * 1024,
        "invalid pins file"
    );
    let bytes = fs::read(file)?;
    ensure!(digest(&bytes) == pin, "hosted pins mismatch");
    let pins: BTreeMap<String, String> = serde_json::from_value(delivery::json(&bytes)?)?;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("invalid artifact name"))?;
        ensure!(
            name == "pins.json" || (entry.file_type()?.is_dir() && pins.contains_key(&name)),
            "unexpected artifact {name}"
        );
    }
    Ok(pins)
}

pub(super) fn identity<'a>(
    row: &Value,
    dispatch: &'a Dispatch,
) -> Result<(String, u64, &'a Value)> {
    let label = row["os"].as_str().context("host")?;
    let profile = row["profile"].as_str().context("profile")?;
    let shard = &row["shard"];
    let id = dispatch.jobs[&format!("R1 {label} {profile} shard {shard}")];
    let job = super::all_jobs(&dispatch.pages)
        .find(|j| j["id"] == id)
        .context("missing job")?;
    let attempt = job["run_attempt"].as_u64().context("missing attempt")?;
    let name = format!("r1-{label}-{profile}-{shard}-{attempt}");
    Ok((name, id, job))
}

fn replay(c: &mut Campaign<'_>, opts: &Options, dispatch: Dispatch) -> Result<()> {
    let d = &opts.dispatch;
    let mut pins = inputs(&opts.input, &opts.pins_sha256)?;
    let src = extract(c, &d.candidate)?;
    let workers = ReplaySet::new(
        &src,
        &opts.input,
        &d.candidate.revision,
        &d.plan_sha256,
        &dispatch.files,
    )?;
    let mut verified = BTreeMap::new();
    let mut rejected = BTreeMap::new();
    let mut missing = Vec::new();
    let matrix: Value = serde_json::from_slice(&dispatch.files["matrix.json"])?;
    for row in matrix["include"].as_array().context("matrix")? {
        let label = row["os"].as_str().context("host")?;
        let os = match label {
            "ubuntu-latest" => "linux",
            "macos-latest" => "macos",
            "windows-latest" => continue,
            _ => anyhow::bail!("unsupported worker"),
        };
        let profile = row["profile"].as_str().context("profile")?;
        let (name, id, _) = identity(row, &dispatch)?;
        let Some(pin) = pins.remove(&name) else {
            missing.push(name);
            continue;
        };
        let result = (|| -> Result<Value> {
            ensure!(dispatch.passed.contains(&id), "job did not pass");
            let list = std::str::from_utf8(&dispatch.files[row["list"].as_str().context("list")?])?;
            let dir = opts.input.join(&name);
            let count = inventory(&dir, &pin)?;
            ensure!(
                fs::read_to_string(dir.join("selected.txt"))? == list,
                "wrong selected cases"
            );
            let report =
                workers.hosted_worker(&dir.join("mutations"), os, list, profile == "release")?;
            let commands = report["commands"].as_u64().context("commands")?;
            ensure!(count as u64 == 2 + 3 * commands, "unexpected worker files");
            Ok(json!({"job_id":id,"files_sha256":pin,"worker":report}))
        })();
        match result {
            Ok(report) => {
                verified.insert(name, report);
            }
            Err(e) => {
                rejected.insert(name, format!("{e:#}"));
            }
        }
    }
    ensure!(pins.is_empty(), "unscheduled hosted receipts");
    let complete = complete(verified.len(), missing.len(), rejected.len());
    c.evidence["replay"] = json!({"scope":"Hosted Unix R1 jobs only","revision":d.candidate.revision,
        "run_id":d.run_id,"attempt":d.attempt,"jobs_sha256":d.jobs_sha256,"plan_sha256":d.plan_sha256,
        "pins_sha256":opts.pins_sha256,"verified":verified,"missing":missing,"rejected":rejected,"complete":complete});
    d.bind_retries(&mut c.evidence["replay"]);
    ensure!(complete, "incomplete hosted Unix campaign");
    Ok(())
}

fn complete(verified: usize, missing: usize, rejected: usize) -> bool {
    verified > 0 && missing == 0 && rejected == 0
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let dispatch = load(run, &opts.dispatch)?;
    let mut c = Campaign::new_private(run, &opts.output, "Hosted Unix R1 jobs only")?;
    let result = replay(&mut c, &opts, dispatch);
    let report = c.evidence["replay"].clone();
    let finished = c.finish(result);
    if !report.is_null() {
        println!("{}", serde_json::to_string_pretty(&report)?);
    }
    finished
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn completion_requires_a_verified_worker_and_no_missing_or_rejected_jobs() {
        assert!(complete(1, 0, 0));
        assert!(!complete(0, 0, 0));
        assert!(!complete(1, 1, 0));
        assert!(!complete(1, 0, 1));
    }

    #[test]
    fn pin_binds_every_file_name_and_byte_in_sorted_order() {
        let tmp = Scratch::new(&std::env::temp_dir(), "hosted-unix").unwrap();
        let dir = tmp.path();
        let list = dir.join("selected.txt");
        fs::write(&list, b"test\n").unwrap();
        fs::create_dir(dir.join("mutations")).unwrap();
        let log = dir.join("mutations/a.stdout.log");
        fs::write(&log, b"abcd").unwrap();
        let checksum = digest(
            format!(
                "{}  mutations/a.stdout.log\n{}  selected.txt\n",
                digest(b"abcd"),
                digest(b"test\n")
            )
            .as_bytes(),
        );
        assert_eq!(inventory(dir, &checksum).unwrap(), 2);
        fs::write(&log, b"dcba").unwrap();
        assert!(inventory(dir, &checksum).is_err());
        fs::write(&log, b"abcd").unwrap();
        let renamed = dir.join("mutations/b.stdout.log");
        fs::rename(&log, &renamed).unwrap();
        assert!(inventory(dir, &checksum).is_err());
        std::os::unix::fs::symlink(&renamed, &log).unwrap();
        assert!(inventory(dir, &checksum).is_err());
        fs::remove_file(log).unwrap();
        fs::rename(renamed, dir.join("mutations/a.stdout.log")).unwrap();
        fs::write(dir.join("extra"), []).unwrap();
        assert!(inventory(dir, &checksum).is_err());
    }

    #[test]
    fn input_index_rejects_unpinned_directories_duplicate_keys_and_changed_pins() {
        let tmp = Scratch::new(&std::env::temp_dir(), "hosted-index").unwrap();
        let root = tmp.path();
        let path = root.join("pins.json");
        let bytes = br#"{"a":"pin"}"#;
        fs::write(&path, bytes).unwrap();
        fs::create_dir(root.join("a")).unwrap();
        assert_eq!(inputs(root, &digest(bytes)).unwrap()["a"], "pin");
        assert!(inputs(root, &digest(b"")).is_err());
        let extra = root.join("other");
        fs::create_dir(&extra).unwrap();
        assert!(inputs(root, &digest(bytes)).is_err());
        fs::remove_dir(extra).unwrap();
        let bad = br#"{"a":"first","a":"pin"}"#;
        fs::write(&path, bad).unwrap();
        assert!(inputs(root, &digest(bad)).is_err());
    }
}

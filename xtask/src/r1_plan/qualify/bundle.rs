//! Recompute the scheduled work and replay raw mutation receipts. A coverage
//! replay may be internally consistent and still have unqualified objects.
use super::{
    Candidate, Files, MANIFEST, comparison, extract, plan_for, verify, worker::hosts::ReplaySet,
};
use crate::{
    assurance::{self, Campaign},
    delivery,
    mutations::windows_receipt,
    support::Run,
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Debug, Args)]
pub struct Options {
    #[command(flatten)]
    candidate: Candidate,
    #[arg(long)]
    plan: PathBuf,
    #[arg(long)]
    plan_sha256: String,
    /// Receipt root containing pins.json and the scheduled worker bundles.
    #[arg(long)]
    input: PathBuf,
    /// Independent SHA-256 of pins.json.
    #[arg(long)]
    pins_sha256: String,
    #[arg(long)]
    output: PathBuf,
    /// Also require all sixteen private packages, ASan fuzz, benchmark, soak and resource receipts.
    #[arg(long, conflicts_with = "base")]
    candidate_evidence: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pins {
    revision: String,
    plan_sha256: String,
    receipts: BTreeMap<String, String>,
}

#[derive(Default)]
struct Index {
    rows: BTreeMap<&'static str, Value>,
    missing: Vec<&'static str>,
    rejected: BTreeMap<&'static str, String>,
    degraded: Vec<&'static str>,
}

impl Index {
    fn check<const N: usize>(
        &mut self,
        pins: &mut Pins,
        group: &'static str,
        keys: [&'static str; N],
        verify: impl FnOnce([&str; N]) -> Result<Value>,
    ) {
        let mut absent = false;
        let supplied = keys.map(|key| pins.receipts.remove(key));
        for (key, pin) in keys.into_iter().zip(&supplied) {
            if pin.is_none() {
                self.missing.push(key);
                absent = true;
            }
        }
        if absent {
            return;
        }
        match verify(supplied.each_ref().map(|s| s.as_deref().unwrap())) {
            Ok(report) => {
                if report["complete"] == false {
                    self.degraded.push(group);
                }
                self.rows.insert(group, report);
            }
            Err(e) => {
                self.rejected.insert(group, format!("{e:#}"));
            }
        }
    }
    fn complete(&self) -> bool {
        !self.rows.is_empty()
            && self.missing.is_empty()
            && self.rejected.is_empty()
            && self.degraded.is_empty()
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod candidate;

fn replay(c: &mut Campaign<'_>, opts: &Options, files: &Files) -> Result<()> {
    let rev = &opts.candidate.revision;
    let root = &opts.input;
    ensure!(root.symlink_metadata()?.is_dir(), "invalid receipt root");
    let (value, pin) = delivery::read_json_hashed(&root.join("pins.json"))?;
    ensure!(pin == opts.pins_sha256, "bundle digest mismatch");
    let mut pins: Pins = serde_json::from_value(value)?;
    ensure!(
        pins.revision == *rev && pins.plan_sha256 == opts.plan_sha256,
        "bundle identity mismatch"
    );
    let manifest: Value = serde_json::from_slice(&files[MANIFEST])?;
    let matrix: Value = serde_json::from_slice(&files["matrix.json"])?;
    let jobs = matrix["include"].as_array().context("matrix")?;
    ensure!(
        !jobs.is_empty() || manifest["r1"]["windows_publication"]["required"] == true,
        "empty qualification schedule"
    );
    let src = extract(c, &opts.candidate)?;
    let unix = root.join("unix");
    let set = ReplaySet::new(&src, &unix, rev, &opts.plan_sha256, files)?;
    let mut index = Index::default();
    for (name, os, label, hosted) in [
        ("mac", "macos", "macos-latest", "hosted_mac"),
        ("linux", "linux", "ubuntu-latest", "hosted_linux"),
    ] {
        if jobs.iter().any(|job| job["os"] == label) {
            let key = if pins.receipts.contains_key(hosted) {
                hosted
            } else {
                name
            };
            index.check(&mut pins, name, [key], |[pin]| {
                ensure!(unix.symlink_metadata()?.is_dir(), "invalid Unix inputs");
                if key == hosted {
                    return super::dispatch::unix::bundle(
                        c.run,
                        &src,
                        rev,
                        files,
                        label,
                        &unix.join(name),
                        pin,
                    );
                }
                set.host(name, os, label, pin)
            });
        }
    }
    if let Some(list) = files.get("windows-latest-0.txt") {
        ensure!(
            !files.contains_key("windows-latest-1.txt"),
            "unsupported Windows shard count"
        );
        index.check(
            &mut pins,
            "coordinator",
            ["windows_debug", "windows_release"],
            |pins| {
                let dir = root.join("coordinator");
                ensure!(
                    dir.symlink_metadata()?.is_dir(),
                    "invalid coordinator inputs"
                );
                windows_receipt::verify(&src, &manifest, list, &dir, pins)
            },
        );
    }
    if manifest["r1"]["windows_publication"]["required"] == true {
        index.check(&mut pins, "publication", ["publication"], |[pin]| {
            windows_receipt::publication(&src, &manifest, &root.join("publication"), pin)
        });
    }
    if manifest["coverage"]["required"] == true {
        index.check(
            &mut pins,
            "coverage",
            ["coverage_mac", "coverage_linux"],
            |[mac, linux]| {
                let dir = root.join("coverage");
                ensure!(dir.symlink_metadata()?.is_dir(), "invalid coverage inputs");
                comparison::pair(
                    &dir,
                    rev,
                    mac,
                    linux,
                    Some(&json!(assurance::snapshot(&src)?)),
                )
            },
        );
    }
    if opts.candidate_evidence {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        candidate::check(&mut index, &mut pins, root, &src, &manifest)?;
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        anyhow::bail!("candidate replay requires Linux or macOS");
    }
    ensure!(
        pins.receipts.is_empty(),
        "unscheduled receipt pins: {:?}",
        pins.receipts.keys()
    );
    let complete = index.complete();
    c.evidence["replay"] = json!({
        "scope":if opts.candidate_evidence {
            "full R1 schedule, parent coverage, private delivery, bounded fuzz, benchmark, soak and resource envelope"
        } else { "scheduled R1 mutations and parent coverage only" },
        "revision":rev,"tree":manifest["tree"],"base":manifest["base"],"plan_sha256":opts.plan_sha256,
        "pins_sha256":pin,"mutation_jobs":jobs.len(),"complete":complete,
        "publication_required":manifest["r1"]["windows_publication"]["required"],
        "coverage_required":manifest["coverage"]["required"],
        "missing":index.missing,"rejected":index.rejected,"degraded":index.degraded,"receipts":index.rows
    });
    if opts.candidate_evidence {
        c.evidence["replay"]["candidate_evidence"] = json!(true);
    }
    ensure!(complete, "incomplete scheduled evidence");
    Ok(())
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let files = plan_for(&run.root, &opts.candidate, true)?;
    verify(&opts.plan, &files, &opts.plan_sha256)?;
    let mut c = Campaign::new_private(
        run,
        &opts.output,
        "Scheduled mutation and parent coverage index",
    )?;
    let result = replay(&mut c, &opts, &files);
    let report = c.evidence["replay"].clone();
    let finished = c.finish(result);
    if finished.is_ok() || report["complete"] == false {
        println!("{}", serde_json::to_string_pretty(&report)?);
    }
    finished
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pins(keys: &[&str]) -> Pins {
        Pins {
            revision: String::new(),
            plan_sha256: String::new(),
            receipts: keys
                .iter()
                .map(|&k| (k.to_owned(), format!("pin-{k}")))
                .collect(),
        }
    }

    #[test]
    fn missing_half_never_runs_or_completes_a_pair() {
        for keys in [&["mac"][..], &["linux"][..], &[][..]] {
            let mut index = Index::default();
            let mut input = pins(keys);
            index.check(&mut input, "coverage", ["mac", "linux"], |_| {
                panic!("partial pair")
            });
            assert_eq!(index.missing.len(), 2 - keys.len());
            assert!(input.receipts.is_empty());
            assert!(!index.complete());
        }
        let mut index = Index::default();
        let mut input = pins(&["linux", "mac", "unplanned"]);
        index.check(&mut input, "coverage", ["mac", "linux"], |pair| {
            assert_eq!(pair, ["pin-mac", "pin-linux"]);
            Ok(json!({"complete":true}))
        });
        assert_eq!(input.receipts.keys().collect::<Vec<_>>(), ["unplanned"]);
    }

    #[test]
    fn missing_rejected_or_degraded_evidence_independently_prevents_completion() {
        assert!(!Index::default().complete());
        for outcome in ["verified", "missing", "rejected", "degraded"] {
            let mut input = pins(&["mac", "linux", "coverage"]);
            let mut index = Index::default();
            if outcome == "missing" {
                input.receipts.remove("mac");
            }
            index.check(&mut input, "mac", ["mac"], |_| Ok(json!({"verified":{}})));
            index.check(&mut input, "linux", ["linux"], |_| {
                ensure!(outcome != "rejected", "wrong revision");
                Ok(json!({"verified":{}}))
            });
            index.check(&mut input, "coverage", ["coverage"], |_| {
                Ok(json!({"complete":outcome!="degraded"}))
            });
            assert!(index.rows.contains_key("coverage"));
            assert_eq!(index.complete(), outcome == "verified");
            assert_eq!(index.missing.contains(&"mac"), outcome == "missing");
            assert_eq!(index.rejected.contains_key("linux"), outcome == "rejected");
            assert_eq!(index.degraded.contains(&"coverage"), outcome == "degraded");
        }
    }
}

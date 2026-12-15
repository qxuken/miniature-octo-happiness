//! Deterministic, source-bound plans. Planning never runs candidate code.
use super::{Files, LEDGER, Ledger, REGISTRY, Registry, git, indexed, render, selection};
use crate::support::Run;
use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

mod bundle;
mod comparison;
mod dispatch;
mod windows;
mod worker;

const MANIFEST: &str = "plan.json";
const LOGICAL: &str = "xtask/tests/mutations-windows-logical.json";

#[derive(Debug, Args)]
pub struct Candidate {
    /// Full lower-case commit SHA. The working tree is never a plan input.
    #[arg(long)]
    revision: String,
    /// Compare against this commit's merge base. Omit for full qualification.
    #[arg(long)]
    base: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Execute one or all scheduled local Unix R1 jobs.
    Run(worker::Execute),
    /// Recheck saved local Unix R1 receipts without launching tests.
    Audit(worker::Options),
    /// Replay archived Linux and macOS R1 receipts against the candidate tree.
    VerifyHosts(worker::hosts::Options),
    /// Recheck every scheduled R1 and parent coverage receipt against one pinned plan.
    VerifyBundle(bundle::Options),
    /// Replay Windows coordinator or logical publication profiles against a pinned plan.
    VerifyWindows(windows::Options),
    /// Compare two pinned full native coverage replays. Incomplete pairs exit nonzero.
    CompareCoverage(comparison::Options),
    /// Write a fresh plan and print its SHA-256.
    Plan {
        #[command(flatten)]
        candidate: Candidate,
        #[arg(long)]
        output: PathBuf,
    },
    /// Compare the hosted R1 plan and dispatched GitHub jobs against a frozen plan.
    VerifyDispatch(dispatch::Options),
    /// List downloadable Unix worker ZIPs and unfinished jobs for a pinned attempt.
    PlanHostedUnix(dispatch::capture::Options),
    /// List all scheduled worker ZIPs, including Windows and logical publication.
    PlanHosted(dispatch::capture::Options),
    /// Record the sorted inventories of all extracted downloads and print the pins.json digest.
    PinHosted {
        #[arg(long)]
        downloads: PathBuf,
        #[arg(long)]
        downloads_sha256: String,
        #[arg(long)]
        input: PathBuf,
    },
    /// Replay all scheduled Unix, Windows coordinator and publication receipts.
    VerifyHosted(dispatch::unix::Options),
    /// Replay hosted macOS and Linux workers. Missing shards keep the result incomplete.
    VerifyHostedUnix(dispatch::unix::Options),
    /// Partition pinned GitHub downloads into a fresh verify-bundle input directory.
    StageHosted {
        #[command(flatten)]
        options: dispatch::unix::Options,
        /// Require each supplied worker platform to match the full candidate schedule.
        #[arg(long)]
        full: bool,
    },
    /// Recompute the expected schedule and compare every file and the saved pin.
    VerifyPlan {
        #[command(flatten)]
        candidate: Candidate,
        #[arg(long)]
        plan: PathBuf,
        #[arg(long)]
        plan_sha256: String,
    },
}

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn commit(root: &Path, id: &str) -> Result<()> {
    ensure!(
        id.len() == 40
            && id
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "expected a full lowercase commit ID"
    );
    ensure!(
        git(root, &["cat-file", "-t", id])?.trim() == "commit",
        "not a commit"
    );
    Ok(())
}

fn validate(registry: &Registry, ledger: &Ledger) -> Result<()> {
    let cases = indexed(&registry.cases)?;
    ensure!(
        !cases.is_empty() && cases.len() == registry.cases.len(),
        "empty or duplicate case registry"
    );
    for name in cases.keys() {
        ensure!(
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
            "invalid case name"
        );
    }
    let controls = indexed(&ledger.controls)?;
    ensure!(
        controls.len() == ledger.controls.len(),
        "duplicate ledger control"
    );
    for c in controls.values() {
        let names = c["mutations"].as_array().context("missing mutations")?;
        ensure!(
            !names.is_empty()
                && names
                    .iter()
                    .all(|v| v.as_str().is_some_and(|n| cases.contains_key(n))),
            "unknown or missing case binding"
        );
    }
    Ok(())
}

fn schedule(root: &Path, candidate: &Candidate) -> Result<Files> {
    plan_for(root, candidate, false)
}

fn plan_for(root: &Path, candidate: &Candidate, archived: bool) -> Result<Files> {
    let rev = &candidate.revision;
    commit(root, rev)?;
    let base = candidate.base.as_deref();
    if let Some(base) = base {
        commit(root, base)?;
    }
    let blob = |path: &str| git(root, &["cat-file", "blob", &format!("{rev}:{path}")]);
    let registry_text = blob(REGISTRY)?;
    let ledger_text = blob(LEDGER)?;
    let registry: Registry = serde_json::from_str(&registry_text)?;
    let ledger: Ledger = serde_json::from_str(&ledger_text)?;
    validate(&registry, &ledger)?;
    let (sel, ancestor) = selection(root, rev, base, &registry, &ledger)?;
    let mut files = render(&registry, &ledger, &sel)?;
    let tree = git(root, &["rev-parse", &format!("{rev}^{{tree}}")])?;
    let paths = git(root, &["ls-tree", "-r", "-z", "--name-only", rev])?;
    let mut locks = BTreeMap::new();
    for path in paths
        .split_terminator('\0')
        .filter(|p| Path::new(p).ends_with("Cargo.lock"))
    {
        locks.insert(path, digest(blob(path)?.as_bytes()));
    }
    ensure!(locks.contains_key("Cargo.lock"), "missing workspace lock");
    // Native logical publication is a separate job in r1.yml. Its trigger
    // depends on the diff even when a shared tool forces full R1 selection.
    let publication = match ancestor.as_deref() {
        None => true,
        Some(old) => !git(
            root,
            &[
                "diff",
                "--name-only",
                "-z",
                old,
                rev,
                "--",
                "src/storage/logical/",
                "src/storage/windows*.rs",
                "xtask/src/mutations.rs",
                "xtask/src/mutations_windows.rs",
                LOGICAL,
                ".github/workflows/r1.yml",
                "Cargo.lock",
                "Cargo.toml",
            ],
        )?
        .is_empty(),
    };
    let logical: Registry = serde_json::from_str(&blob(LOGICAL)?)?;
    let logical_names = indexed(&logical.cases)?;
    ensure!(
        !logical_names.is_empty()
            && logical_names.len() == logical.cases.len()
            && logical_names
                .keys()
                .all(|n| n.starts_with("windows-logical-")),
        "invalid Windows publication cases"
    );
    let policies: BTreeMap<_, _> = files.iter().map(|(k, v)| (k, digest(v))).collect();
    let policy = |name: &str, local: &[u8]| -> Result<String> {
        Ok(if archived {
            digest(blob(name)?.as_bytes())
        } else {
            digest(local)
        })
    };
    let manifest = json!({
        "schema":1, "revision":rev, "tree":tree.trim(), "base":base, "merge_base":ancestor,
        "planner_sha256":policy("xtask/src/r1_plan/qualify.rs",include_bytes!("qualify.rs"))?,
        "selection_sha256":policy("xtask/src/r1_plan.rs",include_bytes!("../r1_plan.rs"))?,
        "lockfiles":locks, "r1":{
            "full":sel.full, "registry_sha256":digest(registry_text.as_bytes()),
            "ledger_sha256":digest(ledger_text.as_bytes()), "files":policies,
            "toolchain":"1.100.0",
            "windows_publication":{"required":publication,"cases":logical_names.keys().collect::<Vec<_>>(),"profiles":["debug","release"]}
        },
        "coverage":{"required":base.is_none(),"toolchain":"nightly-2026-10-09","mode":"condition","selection":[],"hosts":["aarch64-apple-darwin","aarch64-unknown-linux-gnu"]}
    });
    files.insert(MANIFEST.into(), serde_json::to_vec_pretty(&manifest)?);
    Ok(files)
}

fn save(output: &Path, files: &Files) -> Result<()> {
    fs::create_dir(output)?;
    // The manifest is the completion marker. Never overwrite an old plan.
    for (name, bytes) in files {
        if name != MANIFEST {
            fs::write(output.join(name), bytes)?;
        }
    }
    fs::write(output.join(MANIFEST), &files[MANIFEST])?;
    Ok(())
}

fn verify(dir: &Path, files: &Files, pin: &str) -> Result<()> {
    ensure!(digest(&files[MANIFEST]) == pin, "plan pin mismatch");
    verify_files(dir, files)
}

fn verify_files(dir: &Path, files: &Files) -> Result<()> {
    ensure!(
        fs::symlink_metadata(dir)?.is_dir(),
        "plan must be a directory"
    );
    let mut remaining = files.len();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().context("invalid filename")?;
        let expected = files.get(name).context("unexpected plan entry")?;
        ensure!(
            entry.file_type()?.is_file() && fs::read(entry.path())? == *expected,
            "invalid plan file {name}"
        );
        remaining -= 1;
    }
    ensure!(remaining == 0, "incomplete plan");
    Ok(())
}

fn extract(c: &mut crate::assurance::Campaign<'_>, candidate: &Candidate) -> Result<PathBuf> {
    let output = c.output.clone();
    let (revision, src, _) = crate::source_archive::revision(
        &output,
        &candidate.revision,
        None,
        |mut args, name, limit| {
            if args[0] == "git" {
                args.insert(1, "--no-replace-objects".into());
            }
            c.command(args, name, None, limit)
        },
    )?;
    ensure!(revision == candidate.revision, "source revision mismatch");
    Ok(src)
}

impl Command {
    pub fn run(self, run: &Run) -> Result<()> {
        match self {
            Self::VerifyDispatch(options) => dispatch::run(run, options),
            Self::PlanHostedUnix(options) => dispatch::capture::run(run, options, false),
            Self::PlanHosted(options) => dispatch::capture::run(run, options, true),
            Self::PinHosted {
                downloads,
                downloads_sha256,
                input,
            } => {
                let pin = dispatch::unix::pin_downloads(
                    &input,
                    &std::fs::read(downloads)?,
                    &downloads_sha256,
                )?;
                println!("{pin}");
                Ok(())
            }
            Self::VerifyHostedUnix(options) => dispatch::unix::run(run, options, false),
            Self::StageHosted { options, full } => dispatch::unix::stage(run, options, full),
            Self::VerifyHosted(options) => dispatch::unix::run(run, options, true),
            Self::VerifyWindows(options) => windows::run(run, options),
            Self::VerifyBundle(options) => bundle::run(run, options),
            Self::VerifyHosts(options) => worker::hosts::verify_hosts(run, options),
            Self::CompareCoverage(options) => comparison::run(run, options),
            Self::Run(options) => worker::execute(run, options),
            Self::Audit(options) => worker::audit(run, options),
            Self::Plan { candidate, output } => {
                let files = schedule(&run.root, &candidate)?;
                save(&output, &files)?;
                println!("{}", digest(&files[MANIFEST]));
                Ok(())
            }
            Self::VerifyPlan {
                candidate,
                plan,
                plan_sha256,
            } => verify(&plan, &schedule(&run.root, &candidate)?, &plan_sha256),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;
    use serde_json::Value;

    fn snapshot(root: &Path) -> String {
        git(root, &["add", "-f", "."]).unwrap();
        git(
            root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@localhost",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "fixture",
            ],
        )
        .unwrap();
        git(root, &["rev-parse", "HEAD"]).unwrap().trim().to_owned()
    }

    fn repo() -> (Scratch, String) {
        let dir = Scratch::new(&std::env::temp_dir(), "frozen-plan").unwrap();
        let root = dir.path();
        git(root, &["init", "-q"]).unwrap();
        for (path, value) in [
            (
                REGISTRY,
                json!({"cases":[{"name":"r1-one","file":"one.rs"},{"name":"r1-two","file":"two.rs"}]}),
            ),
            (
                LEDGER,
                json!({"controls":[{"name":"one","tests":[{"file":"test.rs"}],"mutations":["r1-one"]}],"reference_files":{}}),
            ),
            (LOGICAL, json!({"cases":[{"name":"windows-logical-a"}]})),
        ] {
            fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            fs::write(root.join(path), value.to_string()).unwrap();
        }
        fs::write(root.join("Cargo.lock"), "root").unwrap();
        fs::write(root.join("xtask/Cargo.lock"), "nested").unwrap();
        let revision = snapshot(root);
        (dir, revision)
    }

    fn manifest(files: &Files) -> Value {
        serde_json::from_slice(&files[MANIFEST]).unwrap()
    }

    #[test]
    fn committed_inputs_ignore_worktree_and_later_head() {
        let (dir, revision) = repo();
        let root = dir.path();
        let candidate = Candidate {
            revision,
            base: None,
        };
        let plan = schedule(root, &candidate).unwrap();
        let doc = manifest(&plan);
        assert_eq!(doc["lockfiles"]["xtask/Cargo.lock"], digest(b"nested"));
        assert_eq!(doc["r1"]["windows_publication"]["required"], true);
        assert_eq!(doc["coverage"]["required"], true);
        assert_eq!(plan["macos-latest-0.txt"], b"r1-one\nr1-two\n");
        fs::write(root.join(REGISTRY), "invalid").unwrap();
        fs::write(root.join("Cargo.lock"), "dirty").unwrap();
        assert_eq!(schedule(root, &candidate).unwrap(), plan);
        let later = snapshot(root);
        assert_eq!(schedule(root, &candidate).unwrap(), plan);
        for revision in [
            later,
            "HEAD".into(),
            doc["tree"].as_str().unwrap().into(),
            "0".repeat(40),
        ] {
            assert!(
                schedule(
                    root,
                    &Candidate {
                        revision,
                        base: None
                    }
                )
                .is_err()
            );
        }
    }

    #[test]
    fn base_selects_at_the_candidate_and_keeps_supplemental_jobs_separate() {
        let (dir, base) = repo();
        let root = dir.path();
        let compare = |revision| {
            schedule(
                root,
                &Candidate {
                    revision,
                    base: Some(base.clone()),
                },
            )
            .unwrap()
        };
        let empty = compare(base.clone());
        assert_eq!(empty["matrix.json"], br#"{"include":[]}"#);
        assert_eq!(manifest(&empty)["coverage"]["required"], false);
        fs::write(root.join("test.rs"), "test").unwrap();
        let change = snapshot(root);
        fs::write(root.join("Cargo.lock"), "shared").unwrap();
        let shared = snapshot(root);
        let affected = compare(change);
        assert_eq!(affected["ubuntu-latest-0.txt"], b"r1-one\n");
        assert_eq!(affected.len(), 3);
        assert_eq!(manifest(&affected)["merge_base"], base);
        assert_eq!(
            manifest(&affected)["r1"]["windows_publication"]["required"],
            false
        );
        let full = manifest(&compare(shared));
        assert_eq!(full["r1"]["full"], true);
        assert_eq!(full["coverage"]["required"], false);
        assert_eq!(full["r1"]["windows_publication"]["required"], true);
    }

    #[test]
    fn verification_requires_exact_contents_inventory_and_pin() {
        let (dir, revision) = repo();
        let root = dir.path();
        let plan = schedule(
            root,
            &Candidate {
                revision,
                base: None,
            },
        )
        .unwrap();
        let out = root.join("output");
        save(&out, &plan).unwrap();
        assert!(save(&out, &plan).is_err());
        let pin = digest(&plan[MANIFEST]);
        verify(&out, &plan, &pin).unwrap();
        assert!(verify(&out, &plan, &"0".repeat(64)).is_err());
        fs::write(out.join("extra"), "").unwrap();
        assert!(verify(&out, &plan, &pin).is_err());
        fs::remove_file(out.join("extra")).unwrap();
        let path = out.join("ubuntu-latest-0.txt");
        fs::remove_file(&path).unwrap();
        assert!(verify(&out, &plan, &pin).is_err());
        std::os::unix::fs::symlink(out.join("macos-latest-0.txt"), &path).unwrap();
        assert!(verify(&out, &plan, &pin).is_err());
        fs::remove_file(&path).unwrap();
        fs::write(&path, "r1-two\nr1-one\n").unwrap();
        assert!(verify(&out, &plan, &pin).is_err());
        let mut forged = manifest(&plan);
        forged["r1"]["files"]["ubuntu-latest-0.txt"] = json!(digest(&fs::read(&path).unwrap()));
        let bytes = serde_json::to_vec_pretty(&forged).unwrap();
        fs::write(out.join(MANIFEST), &bytes).unwrap();
        assert!(verify(&out, &plan, &digest(&bytes)).is_err());
    }

    #[test]
    fn incomplete_and_ambiguous_bindings_fail_before_selection() {
        let (dir, revision) = repo();
        let root = dir.path();
        let candidate = Candidate {
            revision,
            base: None,
        };
        for names in [
            vec![],
            vec!["r1-two"],
            vec!["r1-one", "r1-one"],
            vec!["r1-one", "r1-two\nx"],
        ] {
            let cases = names
                .iter()
                .map(|n| json!({"name":n,"file":"one.rs"}))
                .collect::<Vec<_>>();
            fs::write(root.join(REGISTRY), json!({"cases":cases}).to_string()).unwrap();
            assert!(
                schedule(
                    root,
                    &Candidate {
                        revision: snapshot(root),
                        base: None
                    }
                )
                .is_err()
            );
        }
        assert!(
            schedule(
                root,
                &Candidate {
                    base: Some("HEAD".into()),
                    ..candidate
                }
            )
            .is_err()
        );
    }
}

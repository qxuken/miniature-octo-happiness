//! Offline replay of the two hosted Windows coordinator jobs.
use super::{Candidate, MANIFEST, extract, plan_for, verify};
use crate::{assurance::Campaign, mutations::windows_receipt, support::Run};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct Options {
    #[command(flatten)]
    candidate: Candidate,
    #[arg(long)]
    plan: PathBuf,
    #[arg(long)]
    plan_sha256: String,
    /// Use the current planner for revisions predating frozen qualification plans.
    #[arg(long)]
    reconstructed_plan: bool,
    /// Extracted artifacts in debug/ and release/, each with selected.txt and mutations/.
    #[arg(long)]
    input: PathBuf,
    /// Independently saved SHA-256 of debug/mutations/evidence.json.
    #[arg(long)]
    debug_sha256: String,
    /// Independently saved SHA-256 of release/mutations/evidence.json.
    #[arg(long)]
    release_sha256: String,
    #[arg(long)]
    output: PathBuf,
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let files = plan_for(&run.root, &opts.candidate, !opts.reconstructed_plan)?;
    verify(&opts.plan, &files, &opts.plan_sha256)?;
    let list = files
        .get("windows-latest-0.txt")
        .context("no Windows coordinator jobs")?;
    ensure!(
        !files.contains_key("windows-latest-1.txt"),
        "multiple Windows shards require separate inputs"
    );
    let manifest: Value = serde_json::from_slice(&files[MANIFEST])?;
    let mut c = Campaign::new_private(
        run,
        &opts.output,
        "Windows coordinator mutation receipts only",
    )?;
    let result = (|| -> Result<()> {
        let src = extract(&mut c, &opts.candidate)?;
        let replay = windows_receipt::verify(
            &src,
            &manifest,
            list,
            &opts.input,
            [&opts.debug_sha256, &opts.release_sha256],
        )?;
        c.evidence["replay"] = json!({
            "revision":opts.candidate.revision,"plan_sha256":opts.plan_sha256,
            "reconstructed_plan":opts.reconstructed_plan,"windows_coordinator":replay,
            "outside_scope":["Unix workers","Windows logical publication","coverage"]
        });
        Ok(())
    })();
    let report = c.evidence["replay"].clone();
    c.finish(result)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

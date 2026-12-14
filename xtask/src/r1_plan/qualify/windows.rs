//! Offline replay of hosted Windows coordinator and publication jobs.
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
    /// Extracted coordinator artifacts in debug/ and release/, or publication artifact root.
    #[arg(long)]
    input: PathBuf,
    /// Independently saved SHA-256 of debug/mutations/evidence.json.
    #[arg(
        long,
        requires = "release_sha256",
        required_unless_present = "publication_sha256"
    )]
    debug_sha256: Option<String>,
    /// Independently saved SHA-256 of release/mutations/evidence.json.
    #[arg(long, requires = "debug_sha256")]
    release_sha256: Option<String>,
    /// Independent SHA-256 of the combined logical publication evidence.json.
    #[arg(long,conflicts_with_all=["debug_sha256","release_sha256"])]
    publication_sha256: Option<String>,
    #[arg(long)]
    output: PathBuf,
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let files = plan_for(&run.root, &opts.candidate, !opts.reconstructed_plan)?;
    verify(&opts.plan, &files, &opts.plan_sha256)?;
    let manifest: Value = serde_json::from_slice(&files[MANIFEST])?;
    let mut c =
        Campaign::new_private(run, &opts.output, "Selected Windows mutation receipts only")?;
    let result = (|| -> Result<()> {
        let src = extract(&mut c, &opts.candidate)?;
        let (key, excluded, replay) = if let Some(pin) = &opts.publication_sha256 {
            (
                "windows_publication",
                "Windows coordinator",
                windows_receipt::publication(&src, &manifest, &opts.input, pin)?,
            )
        } else {
            let list = files
                .get("windows-latest-0.txt")
                .context("no Windows coordinator jobs")?;
            ensure!(
                !files.contains_key("windows-latest-1.txt"),
                "multiple Windows shards require separate inputs"
            );
            let pins = [
                opts.debug_sha256.as_deref().context("missing debug pin")?,
                opts.release_sha256
                    .as_deref()
                    .context("missing release pin")?,
            ];
            (
                "windows_coordinator",
                "Windows logical publication",
                windows_receipt::verify(&src, &manifest, list, &opts.input, pins)?,
            )
        };
        c.evidence["replay"] = json!({
            "revision":opts.candidate.revision,"plan_sha256":opts.plan_sha256,
            "reconstructed_plan":opts.reconstructed_plan,(key):replay,
            "outside_scope":["Unix workers",excluded,"coverage"]
        });
        Ok(())
    })();
    let report = c.evidence["replay"].clone();
    c.finish(result)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, Parser};

    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        opts: Options,
    }

    #[test]
    fn require_one_publication_pin_or_both_coordinator_pins() {
        Cli::command().debug_assert();
        let parse = |pins: &[&str]| {
            Cli::try_parse_from(
                [
                    "test",
                    "--revision",
                    "rev",
                    "--plan",
                    "plan",
                    "--plan-sha256",
                    "p",
                    "--input",
                    "in",
                    "--output",
                    "out",
                ]
                .into_iter()
                .chain(pins.iter().copied()),
            )
        };
        parse(&["--publication-sha256", "p"]).unwrap();
        parse(&["--debug-sha256", "d", "--release-sha256", "r"]).unwrap();
        assert!(parse(&[]).is_err());
        assert!(parse(&["--debug-sha256", "d"]).is_err());
        assert!(parse(&["--release-sha256", "r"]).is_err());
        assert!(
            parse(&[
                "--publication-sha256",
                "p",
                "--debug-sha256",
                "d",
                "--release-sha256",
                "r"
            ])
            .is_err()
        );
    }
}

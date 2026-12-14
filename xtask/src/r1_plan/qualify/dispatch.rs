//! Compare a complete GitHub jobs response and extracted R1 plan against Git.
//! A dispatched job can still be queued, cancelled or failed.
use super::{Candidate, Files, MANIFEST, digest, plan_for, verify, verify_files};
use crate::support::Run;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

pub mod capture;
mod retry;
pub mod unix;

const PUBLICATION: &str = "Windows logical publication controls";

#[derive(Debug, Args)]
#[group(id = "hosted-dispatch", multiple = true)]
pub struct Options {
    #[command(flatten)]
    candidate: Candidate,
    #[arg(long)]
    plan: PathBuf,
    #[arg(long)]
    plan_sha256: String,
    /// Extracted r1-plan-<attempt> artifact, checked against GitHub's ZIP digest.
    #[arg(long)]
    hosted_plan: PathBuf,
    /// All pages from the jobs endpoint for one attempt, in a JSON array.
    #[arg(long)]
    jobs: PathBuf,
    #[arg(long)]
    jobs_sha256: String,
    #[arg(long)]
    run_id: u64,
    #[arg(long)]
    attempt: u64,
    /// JSON array of subsequent partial attempts, each containing all jobs pages.
    #[arg(long, requires = "retries_sha256")]
    retries: Option<PathBuf>,
    #[arg(long, requires = "retries")]
    retries_sha256: Option<String>,
}

struct Dispatch {
    pages: Vec<Value>,
    files: Files,
    passed: BTreeSet<u64>,
    jobs: BTreeMap<String, u64>,
}

impl Dispatch {
    fn artifact(&self, id: u64, stem: &str) -> Result<(String, u64, &Value)> {
        let job = all_jobs(&self.pages)
            .find(|j| j["id"] == id)
            .context("missing job")?;
        let attempt = job["run_attempt"].as_u64().context("missing attempt")?;
        Ok((format!("{stem}-{attempt}"), id, job))
    }

    fn worker(&self, row: &Value) -> Result<(String, u64, &Value)> {
        let label = row["os"].as_str().context("host")?;
        let profile = row["profile"].as_str().context("profile")?;
        let shard = &row["shard"];
        let id = self
            .jobs
            .get(&format!("R1 {label} {profile} shard {shard}"))
            .context("missing dispatch")?;
        self.artifact(*id, &format!("r1-{label}-{profile}-{shard}"))
    }
}

fn load(run: &Run, opts: &Options) -> Result<Dispatch> {
    let mut files = plan_for(&run.root, &opts.candidate, true)?;
    verify(&opts.plan, &files, &opts.plan_sha256)?;
    let bytes = fs::read(&opts.jobs)?;
    ensure!(digest(&bytes) == opts.jobs_sha256, "jobs pin mismatch");
    let saved = files.remove(MANIFEST).context("missing plan manifest")?;
    let manifest: Value = serde_json::from_slice(&saved)?;
    verify_files(&opts.hosted_plan, &files)?;
    files.insert(MANIFEST.into(), saved);
    let mut pages: Vec<Value> = serde_json::from_value(crate::delivery::json(&bytes)?)?;
    let mut jobs = check(&files, &manifest, &pages, opts.run_id, opts.attempt)?;
    if let Some(path) = &opts.retries {
        let bytes = fs::read(path)?;
        ensure!(
            Some(digest(&bytes)) == opts.retries_sha256,
            "retries pin mismatch"
        );
        let retries = serde_json::from_value(crate::delivery::json(&bytes)?)?;
        retry::apply(&mut pages, &mut jobs, opts.attempt, retries)?;
    }
    let passed = successful_jobs(&pages);
    Ok(Dispatch {
        pages,
        files,
        passed,
        jobs,
    })
}

fn all_jobs(pages: &[Value]) -> impl Iterator<Item = &Value> {
    pages
        .iter()
        .flat_map(|page| page["jobs"].as_array().into_iter().flatten())
}

fn successful_jobs(pages: &[Value]) -> BTreeSet<u64> {
    all_jobs(pages)
        .filter(|job| job["status"] == "completed" && job["conclusion"] == "success")
        .filter_map(|job| job["id"].as_u64())
        .collect()
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let jobs = load(run, &opts)?.jobs;
    let mut report = json!({
        "scope":"GitHub R1 dispatch only. Execution and receipt verification remain separate.",
        "revision":opts.candidate.revision,"run_id":opts.run_id,"attempt":opts.attempt,
        "plan_sha256":opts.plan_sha256,"jobs_sha256":opts.jobs_sha256,"jobs":jobs
    });
    opts.bind_retries(&mut report);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

impl Options {
    fn bind_retries(&self, report: &mut Value) {
        if let Some(pin) = &self.retries_sha256 {
            report["retries_sha256"] = json!(pin);
        }
    }
}

fn check(
    files: &Files,
    manifest: &Value,
    pages: &[Value],
    run: u64,
    attempt: u64,
) -> Result<BTreeMap<String, u64>> {
    ensure!(run > 0 && attempt > 0, "invalid run or attempt");
    let matrix: Value = serde_json::from_slice(&files["matrix.json"])?;
    let mut required = BTreeMap::new();
    let planner = "Reconcile and select R1 cases";
    let publication = PUBLICATION;
    let placeholder = "R1 ${{ matrix.os }} ${{ matrix.profile }} shard ${{ matrix.shard }}";
    required.insert(planner.to_owned(), "ubuntu-latest");
    let rows = matrix["include"].as_array().context("invalid matrix")?;
    for job in rows {
        let os = job["os"].as_str().context("missing host")?;
        let profile = job["profile"].as_str().context("missing profile")?;
        let name = format!("R1 {os} {profile} shard {}", job["shard"]);
        ensure!(required.insert(name, os).is_none(), "duplicate planned job");
    }
    if manifest["r1"]["windows_publication"]["required"] == true {
        required.insert(publication.to_owned(), "windows-latest");
    }
    let url =
        format!("https://api.github.com/repos/qxuken/miniature-octo-happiness/actions/runs/{run}");
    let total = pages
        .first()
        .and_then(|p| p["total_count"].as_u64())
        .context("missing total")?;
    let workflow = pages[0]["jobs"][0]["workflow_name"]
        .as_str()
        .context("missing workflow")?;
    let prefix = match workflow {
        "Engine checks" => "decision-inventory / ",
        "R1 qualification" => "",
        _ => anyhow::bail!("unexpected workflow"),
    };
    let mut ids = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut found = BTreeMap::new();
    for page in pages {
        ensure!(page["total_count"] == total, "inconsistent page count");
        for job in page["jobs"].as_array().context("missing jobs")? {
            let id = job["id"].as_u64().context("missing job ID")?;
            ensure!(id > 0 && ids.insert(id), "invalid or duplicate job ID");
            ensure!(
                job["run_url"] == url
                    && job["run_id"] == run
                    && job["run_attempt"] == attempt
                    && job["head_sha"] == manifest["revision"],
                "job {id} belongs to another run, attempt or source"
            );
            ensure!(job["workflow_name"] == workflow, "mixed workflows");
            let name = job["name"].as_str().context("missing job name")?;
            let Some(name) = name.strip_prefix(prefix) else {
                continue;
            };
            ensure!(seen.insert(name), "duplicate dispatch {name}");
            if job["conclusion"] == "skipped"
                && (name == publication || (rows.is_empty() && name == placeholder))
            {
                ensure!(!required.contains_key(name), "required job skipped");
                continue;
            }
            let os = required
                .remove(name)
                .with_context(|| format!("unexpected dispatch {name}"))?;
            ensure!(
                job["labels"] == json!([os]) && job["conclusion"] != "skipped",
                "wrong host or skipped job {name}"
            );
            if name == planner {
                ensure!(
                    job["status"] == "completed" && job["conclusion"] == "success",
                    "planner did not succeed"
                );
            }
            found.insert(name.into(), id);
        }
    }
    ensure!(
        total == ids.len() as u64 && required.is_empty(),
        "incomplete GitHub job list, outstanding {required:?}"
    );
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn fixture() -> (Files, Value, Vec<Value>) {
        let matrix = json!({"include":[{"os":"ubuntu-latest","profile":"debug","shard":0}]});
        let manifest = json!({"revision":"head","r1":{"windows_publication":{"required":true}}});
        let job = |id: u64, name: &str, host: &str| {
            json!({
            "run_url":"https://api.github.com/repos/qxuken/miniature-octo-happiness/actions/runs/9",
            "run_id":9,"run_attempt":1,"head_sha":"head","id":id,
            "workflow_name":"Engine checks","name":format!("decision-inventory / {name}"),
            "labels":[host],"status":"completed","conclusion":"success"
            })
        };
        let plan = job(1, "Reconcile and select R1 cases", "ubuntu-latest");
        let mut worker = job(2, "R1 ubuntu-latest debug shard 0", "ubuntu-latest");
        worker["status"] = json!("queued");
        worker["conclusion"] = Value::Null;
        let publication = job(3, "Windows logical publication controls", "windows-latest");
        (
            Files::from([("matrix.json".into(), matrix.to_string().into_bytes())]),
            manifest,
            vec![
                json!({"total_count":3,"jobs":[plan,worker]}),
                json!({"total_count":3,"jobs":[publication]}),
            ],
        )
    }

    #[test]
    fn skipped_entries_require_optional_publication_or_an_empty_matrix_placeholder() {
        let (mut files, mut manifest, mut pages) = fixture();
        let placeholder = "R1 ${{ matrix.os }} ${{ matrix.profile }} shard ${{ matrix.shard }}";
        let publication = "Windows logical publication controls";
        let probe =
            |files: &Files, manifest: &Value, pages: &mut [Value], name: &str, conclusion: &str| {
                let job = &mut pages[1]["jobs"][0];
                job["name"] = json!(format!("decision-inventory / {name}"));
                job["conclusion"] = json!(conclusion);
                check(files, manifest, pages, 9, 1).is_ok()
            };
        assert!(!probe(
            &files,
            &manifest,
            &mut pages,
            publication,
            "skipped"
        ));
        manifest["r1"]["windows_publication"]["required"] = json!(false);
        assert!(probe(&files, &manifest, &mut pages, publication, "skipped"));
        assert!(!probe(
            &files,
            &manifest,
            &mut pages,
            publication,
            "success"
        ));
        assert!(!probe(&files, &manifest, &mut pages, "other", "skipped"));
        assert!(!probe(
            &files,
            &manifest,
            &mut pages,
            placeholder,
            "skipped"
        ));
        files.insert("matrix.json".into(), br#"{"include":[]}"#.to_vec());
        pages[0]["jobs"].as_array_mut().unwrap().pop();
        for page in &mut pages {
            page["total_count"] = json!(2);
        }
        assert!(probe(&files, &manifest, &mut pages, placeholder, "skipped"));
        assert!(!probe(&files, &manifest, &mut pages, "other", "skipped"));
        assert!(!probe(
            &files,
            &manifest,
            &mut pages,
            placeholder,
            "success"
        ));
    }

    #[test]
    fn dispatch_checks_every_page_and_identity() {
        let (files, manifest, pages) = fixture();
        let replay = |p: &[Value]| check(&files, &manifest, p, 9, 1);
        assert_eq!(replay(&pages).unwrap().len(), 3);
        assert!(replay(&pages[..1]).is_err());
        let mut altered = pages.clone();
        altered[1]["total_count"] = json!(2);
        assert!(replay(&altered).is_err());
        for (key, bad) in [
            ("head_sha", json!("other")),
            ("run_attempt", json!(2)),
            ("run_id", json!(10)),
            ("id", json!(1)),
            ("id", json!(0)),
            ("run_url", json!("other")),
            ("labels", json!(["macos-latest"])),
            ("conclusion", json!("skipped")),
            (
                "name",
                json!("decision-inventory / R1 ubuntu-latest release shard 0"),
            ),
            (
                "name",
                json!("decision-inventory / R1 ubuntu-latest debug shard 1"),
            ),
            ("workflow_name", json!("unknown")),
        ] {
            let mut altered = pages.clone();
            altered[0]["jobs"][1][key] = bad;
            assert!(replay(&altered).is_err(), "{key}");
        }
        let mut mixed = pages.clone();
        mixed[1]["jobs"][0]["workflow_name"] = json!("R1 qualification");
        mixed[1]["jobs"][0]["name"] = json!("Windows logical publication controls");
        assert!(replay(&mixed).is_err());
        let mut failed = pages.clone();
        failed[0]["jobs"][0]["conclusion"] = json!("failure");
        assert!(replay(&failed).is_err());
    }
    #[test]
    fn publication_selection_and_job_outcomes_remain_separate() {
        let (files, mut manifest, mut pages) = fixture();
        assert_eq!(successful_jobs(&pages), BTreeSet::from([1, 3]));
        pages[1]["jobs"][0]["conclusion"] = json!("failure");
        pages[0]["jobs"][1]["conclusion"] = json!("success");
        assert_eq!(successful_jobs(&pages), BTreeSet::from([1]));
        assert!(check(&files, &manifest, &pages, 9, 1).is_ok());
        manifest["r1"]["windows_publication"]["required"] = json!(false);
        assert!(check(&files, &manifest, &pages, 9, 1).is_err());
        pages[1]["jobs"][0]["conclusion"] = json!("skipped");
        assert_eq!(check(&files, &manifest, &pages, 9, 1).unwrap().len(), 2);
    }

    #[test]
    fn standalone_jobs_require_exactly_one_dispatch_per_planned_name() {
        let (files, manifest, mut pages) = fixture();
        for page in &mut pages {
            for job in page["jobs"].as_array_mut().unwrap() {
                job["workflow_name"] = json!("R1 qualification");
                job["name"] = json!(job["name"].as_str().unwrap().split_once(" / ").unwrap().1);
            }
        }
        let replay = |input: &[Value]| check(&files, &manifest, input, 9, 1);
        assert_eq!(replay(&pages).unwrap().len(), 3);
        let mut duplicate = pages[0]["jobs"][1].clone();
        duplicate["id"] = json!(4);
        for page in &mut pages {
            page["total_count"] = json!(4);
        }
        pages[1]["jobs"].as_array_mut().unwrap().push(duplicate);
        assert!(replay(&pages).is_err());
        pages[1]["jobs"][1]["name"] = json!("R1 ubuntu-latest release shard 1");
        assert!(replay(&pages).is_err());
    }
}

//! Offline capture plan. A matching ZIP still needs digest verification and worker replay.
use super::{Dispatch, all_jobs, digest, load, unix};
use crate::support::Run;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::PathBuf};

#[derive(Debug, Args)]
pub struct Options {
    #[command(flatten)]
    dispatch: super::Options,
    /// JSON array of artifact records from the run, across all pages.
    #[arg(long)]
    artifacts: PathBuf,
    #[arg(long)]
    artifacts_sha256: String,
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let d = &opts.dispatch;
    let dispatch = load(run, d)?;
    let bytes = fs::read(opts.artifacts)?;
    ensure!(
        digest(&bytes) == opts.artifacts_sha256,
        "artifacts pin mismatch"
    );
    let artifacts = crate::delivery::json(&bytes)?;
    let jobs = plan(
        &dispatch,
        artifacts.as_array().context("expected artifact array")?,
        &d.candidate.revision,
        d.run_id,
        d.attempt,
    )?;
    let report = json!({"scope":"Hosted Unix artifact collection only","revision":d.candidate.revision,
        "run_id":d.run_id,"attempt":d.attempt,"jobs_sha256":d.jobs_sha256,
        "plan_sha256":d.plan_sha256,"artifacts_sha256":opts.artifacts_sha256,"jobs":jobs});
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn plan(
    dispatch: &Dispatch,
    artifacts: &[Value],
    revision: &str,
    run: u64,
    attempt: u64,
) -> Result<Value> {
    let matrix: Value = serde_json::from_slice(&dispatch.files["matrix.json"])?;
    let mut jobs = json!({});
    let mut ids = BTreeSet::new();
    for row in matrix["include"].as_array().context("matrix")? {
        match row["os"].as_str() {
            Some("windows-latest") => continue,
            Some("ubuntu-latest" | "macos-latest") => (),
            _ => anyhow::bail!("unsupported worker"),
        }
        let (name, id) = unix::identity(row, dispatch, attempt)?;
        let job = all_jobs(&dispatch.pages)
            .find(|j| j["id"] == id)
            .context("missing job")?;
        let entry = &mut jobs[&name];
        *entry = json!({"job_id":id,"status":job["status"],"conclusion":job["conclusion"]});
        if !dispatch.passed.contains(&id) {
            entry["state"] = if job["status"] == "completed" {
                json!("unsuccessful")
            } else {
                json!("pending")
            };
            continue;
        }
        let mut matches = artifacts.iter().filter(|a| a["name"] == name);
        let Some(a) = matches.next() else {
            entry["state"] = json!("missing");
            continue;
        };
        ensure!(matches.next().is_none(), "duplicate artifact {name}");
        let artifact = a["id"].as_u64().context("artifact ID")?;
        ensure!(
            artifact > 0 && ids.insert(artifact),
            "invalid or reused artifact ID"
        );
        ensure!(
            a["workflow_run"]["id"] == run && a["workflow_run"]["head_sha"] == revision,
            "wrong run or source for {name}"
        );
        if a["expired"].as_bool().context("expiration status")? {
            entry["state"] = json!("expired");
            continue;
        }
        let hash = a["digest"]
            .as_str()
            .and_then(|s| s.strip_prefix("sha256:"))
            .context("artifact digest")?;
        ensure!(
            hash.len() == 64
                && hash
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "invalid digest for {name}"
        );
        let size = a["size_in_bytes"].as_u64().context("artifact size")?;
        ensure!(size > 0, "empty artifact {name}");
        entry["state"] = json!("download");
        entry["zip"] = json!({"id":artifact,"sha256":hash,"bytes":size});
    }
    Ok(jobs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::r1_plan::qualify::Files;

    const NAME: &str = "r1-macos-latest-release-3-2";

    fn fixture() -> (Dispatch, Value) {
        let matrix = json!({"include":[
            {"os":"macos-latest","profile":"release","shard":3},
            {"os":"windows-latest","profile":"debug","shard":0}
        ]});
        let pages = vec![json!({"jobs":[{"id":5,"status":"completed","conclusion":"success"}]})];
        let dispatch = Dispatch {
            files: Files::from([("matrix.json".into(), matrix.to_string().into_bytes())]),
            jobs: [("R1 macos-latest release shard 3".into(), 5)].into(),
            passed: super::super::successful_jobs(&pages),
            pages,
        };
        (
            dispatch,
            json!({"name":NAME,"workflow_run":{"id":8,"head_sha":"head"},
            "id":20,"expired":false,"digest":format!("sha256:{}", "a".repeat(64)),"size_in_bytes":10}),
        )
    }

    #[test]
    fn only_successful_jobs_offer_the_exact_attempt_for_download() {
        let (mut dispatch, mut a) = fixture();
        let get = |d: &Dispatch, a: &Value| {
            let result = plan(d, std::slice::from_ref(a), "head", 8, 2).unwrap();
            assert_eq!(result.as_object().unwrap().len(), 1);
            result[NAME].clone()
        };
        let row = get(&dispatch, &a);
        assert_eq!(row["job_id"], 5);
        assert_eq!(row["state"], "download");
        assert_eq!(
            row["zip"],
            json!({"id":20,"bytes":10,"sha256":"a".repeat(64)})
        );
        a["name"] = json!("r1-macos-latest-release-3-1");
        assert_eq!(get(&dispatch, &a)["state"], "missing");
        a["name"] = json!(NAME);
        a["expired"] = json!(true);
        assert_eq!(get(&dispatch, &a)["state"], "expired");
        a["expired"] = json!(false);
        for (status, conclusion, state) in [
            ("completed", json!("cancelled"), "unsuccessful"),
            ("completed", json!("failure"), "unsuccessful"),
            ("queued", Value::Null, "pending"),
            ("in_progress", json!("success"), "pending"),
        ] {
            dispatch.pages[0]["jobs"][0]["status"] = json!(status);
            dispatch.pages[0]["jobs"][0]["conclusion"] = conclusion;
            dispatch.passed = super::super::successful_jobs(&dispatch.pages);
            let row = get(&dispatch, &a);
            assert_eq!(row["state"], state);
            assert!(row.get("zip").is_none());
        }
    }

    #[test]
    fn ambiguous_or_mismatched_artifacts_abort_collection() {
        let (dispatch, a) = fixture();
        let check = |items: &[Value]| plan(&dispatch, items, "head", 8, 2);
        assert!(check(&[a.clone(), a.clone()]).is_err());
        for (path, bad) in [
            ("/workflow_run/id", json!(9)),
            ("/workflow_run/head_sha", json!("other")),
            ("/id", json!(0)),
            ("/expired", Value::Null),
            ("/size_in_bytes", json!(0)),
            ("/digest", json!("sha256:abc")),
            ("/digest", json!(format!("sha256:{}", "A".repeat(64)))),
            ("/digest", json!(format!("sha256:{}", "g".repeat(64)))),
            ("/digest", json!(format!("other:{}", "a".repeat(64)))),
        ] {
            let mut changed = a.clone();
            *changed.pointer_mut(path).unwrap() = bad;
            assert!(check(&[changed]).is_err(), "{path}");
        }
    }
}

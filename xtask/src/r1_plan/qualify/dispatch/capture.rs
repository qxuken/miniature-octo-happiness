//! Offline capture plan. A matching ZIP still needs digest verification and worker replay.
use super::{Dispatch, PUBLICATION, digest, load};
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

pub fn run(run: &Run, opts: Options, include_windows: bool) -> Result<()> {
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
        include_windows,
    )?;
    let scope = if include_windows {
        "Hosted R1 artifact collection only"
    } else {
        "Hosted Unix artifact collection only"
    };
    let mut report = json!({"scope":scope,"revision":d.candidate.revision,
        "run_id":d.run_id,"attempt":d.attempt,"jobs_sha256":d.jobs_sha256,
        "plan_sha256":d.plan_sha256,"artifacts_sha256":opts.artifacts_sha256,"jobs":jobs});
    d.bind_retries(&mut report);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

pub(super) struct Scheduled<'a> {
    pub artifact: (String, u64, &'a Value),
    /// Publication runs both profiles in one job outside the matrix.
    pub row: Option<Value>,
}

pub(super) fn scheduled(dispatch: &Dispatch, include_windows: bool) -> Result<Vec<Scheduled<'_>>> {
    let matrix: Value = serde_json::from_slice(&dispatch.files["matrix.json"])?;
    let mut jobs = Vec::new();
    for row in matrix["include"].as_array().context("matrix")? {
        match row["os"].as_str() {
            Some("windows-latest") if !include_windows => continue,
            Some("ubuntu-latest" | "macos-latest" | "windows-latest") => (),
            _ => anyhow::bail!("unsupported worker"),
        }
        jobs.push(Scheduled {
            artifact: dispatch.worker(row)?,
            row: Some(row.clone()),
        });
    }
    if include_windows && let Some(&id) = dispatch.jobs.get(PUBLICATION) {
        jobs.push(Scheduled {
            artifact: dispatch.artifact(id, "r1-windows-logical-publication")?,
            row: None,
        });
    }
    Ok(jobs)
}

fn plan(
    dispatch: &Dispatch,
    artifacts: &[Value],
    revision: &str,
    run: u64,
    include_windows: bool,
) -> Result<Value> {
    let mut jobs = json!({});
    let mut ids = BTreeSet::new();
    for Scheduled {
        artifact: (name, id, job),
        ..
    } in scheduled(dispatch, include_windows)?
    {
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
        let pages = vec![
            json!({"jobs":[{"id":5,"run_attempt":2,"status":"completed","conclusion":"success"}]}),
        ];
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
            let result = plan(d, std::slice::from_ref(a), "head", 8, false).unwrap();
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
    fn windows_uses_each_jobs_attempt_and_only_scheduled_publication() {
        let (mut d, mac) = fixture();
        let debug = "r1-windows-latest-debug-0-1";
        let release = "r1-windows-latest-release-0-2";
        let publication = "r1-windows-logical-publication-3";
        let mut matrix: Value = serde_json::from_slice(&d.files["matrix.json"]).unwrap();
        matrix["include"]
            .as_array_mut()
            .unwrap()
            .push(json!({"os":"windows-latest","profile":"release","shard":0}));
        d.files
            .insert("matrix.json".into(), matrix.to_string().into_bytes());
        d.jobs.insert("R1 windows-latest debug shard 0".into(), 6);
        d.jobs.insert("R1 windows-latest release shard 0".into(), 7);
        d.pages.push(json!({"jobs":[
            {"id":6,"run_attempt":1,"status":"completed","conclusion":"success"},
            {"id":7,"run_attempt":2,"status":"completed","conclusion":"failure"},
            {"id":8,"run_attempt":3,"status":"completed","conclusion":"success"}
        ]}));
        d.passed = super::super::successful_jobs(&d.pages);
        let artifact = |name: &str, id: u64| {
            let mut a = mac.clone();
            a["name"] = json!(name);
            a["id"] = json!(id);
            a
        };
        let mut inputs = vec![
            mac.clone(),
            artifact(debug, 21),
            artifact(release, 22),
            artifact(publication, 23),
        ];
        let collect = |d: &Dispatch, a: &[Value]| plan(d, a, "head", 8, true);
        let workers = collect(&d, &inputs).unwrap();
        assert_eq!(workers.as_object().unwrap().len(), 3);
        assert!(workers.get(publication).is_none());
        assert_eq!(workers[debug]["zip"]["id"], 21);
        assert_eq!(workers[release]["state"], "unsuccessful");
        assert!(workers[release].get("zip").is_none());
        d.jobs.insert(PUBLICATION.into(), 8);
        let rows = scheduled(&d, true).unwrap();
        let order: Vec<_> = rows
            .iter()
            .map(|job| {
                (
                    job.artifact.0.as_str(),
                    job.artifact.1,
                    job.row.as_ref().map(|r| r["profile"].as_str().unwrap()),
                )
            })
            .collect();
        assert_eq!(
            order,
            [
                (NAME, 5, Some("release")),
                (debug, 6, Some("debug")),
                (release, 7, Some("release")),
                (publication, 8, None),
            ]
        );
        assert_eq!(scheduled(&d, false).unwrap().len(), 1);
        let current = collect(&d, &inputs).unwrap();
        assert_eq!(current[publication]["zip"]["id"], 23);
        assert_eq!(current[publication]["job_id"], 8);
        assert_eq!(
            plan(&d, &inputs, "head", 8, false)
                .unwrap()
                .as_object()
                .unwrap()
                .len(),
            1
        );
        inputs[3] = artifact("r1-windows-logical-publication-1", 23);
        assert_eq!(
            collect(&d, &inputs).unwrap()[publication]["state"],
            "missing"
        );
        inputs[3] = artifact(publication, 20);
        assert!(collect(&d, &inputs).is_err());
    }

    #[test]
    fn invalid_schedules_never_turn_into_empty_or_partial_download_plans() {
        let (mut d, a) = fixture();
        let collect = |d: &Dispatch, windows| plan(d, std::slice::from_ref(&a), "head", 8, windows);
        assert_eq!(collect(&d, false).unwrap()[NAME]["state"], "download");
        assert_eq!(
            collect(&d, true).unwrap_err().to_string(),
            "missing dispatch"
        );
        d.jobs.insert(PUBLICATION.into(), 99);
        // A Unix-only capture must ignore the unsupplied publication job.
        assert_eq!(collect(&d, false).unwrap()[NAME]["state"], "download");
        let matrix = |rows: Value| json!({"include":rows}).to_string().into_bytes();
        let mut rows: Value = serde_json::from_slice(&d.files["matrix.json"]).unwrap();
        rows["include"].as_array_mut().unwrap().pop();
        d.files
            .insert("matrix.json".into(), matrix(rows["include"].clone()));
        assert_eq!(collect(&d, true).unwrap_err().to_string(), "missing job");
        d.jobs.remove(PUBLICATION);
        assert_eq!(collect(&d, true).unwrap()[NAME]["state"], "download");
        for (bytes, expected) in [
            (matrix(json!([{"os":"unknown"}])), "unsupported worker"),
            (matrix(json!([{}])), "unsupported worker"),
            (matrix(Value::Null), "matrix"),
        ] {
            d.files.insert("matrix.json".into(), bytes);
            assert_eq!(collect(&d, false).unwrap_err().to_string(), expected);
        }
        d.files.insert("matrix.json".into(), b"{".to_vec());
        assert!(collect(&d, false).unwrap_err().is::<serde_json::Error>());
    }

    #[test]
    fn ambiguous_or_mismatched_artifacts_abort_collection() {
        let (dispatch, a) = fixture();
        let check = |items: &[Value]| plan(&dispatch, items, "head", 8, false);
        assert_eq!(
            check(std::slice::from_ref(&a)).unwrap()[NAME]["state"],
            "download"
        );
        for (field, message) in [
            ("id", "artifact ID"),
            ("size_in_bytes", "artifact size"),
            ("expired", "expiration status"),
            ("digest", "artifact digest"),
        ] {
            let mut absent = a.clone();
            absent.as_object_mut().unwrap().remove(field);
            assert_eq!(check(&[absent]).unwrap_err().to_string(), message);
        }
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

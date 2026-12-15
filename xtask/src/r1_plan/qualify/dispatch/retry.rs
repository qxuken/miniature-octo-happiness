//! Apply consecutive partial job retries without losing their original records.
//! A rerun of the planner starts a fresh dispatch with its own plan artifact.
use super::{BTreeMap, BTreeSet, Context, Result, Value, all_jobs, ensure};

pub(super) fn apply(
    pages: &mut Vec<Value>,
    selected: &mut BTreeMap<String, u64>,
    mut attempt: u64,
    retries: Vec<Vec<Value>>,
) -> Result<()> {
    ensure!(!retries.is_empty(), "empty retry history");
    let mut ids: BTreeSet<_> = all_jobs(pages).filter_map(|j| j["id"].as_u64()).collect();
    let mut start = 0;
    for next in retries {
        ensure!(
            all_jobs(&pages[start..])
                .all(|j| j["status"] == "completed" && j["conclusion"].is_string()),
            "unfinished prior attempt"
        );
        attempt = attempt.checked_add(1).context("attempt overflow")?;
        let initial = &pages[0]["jobs"][0];
        let prefix = if initial["workflow_name"] == "Engine checks" {
            "decision-inventory / "
        } else {
            ""
        };
        let count = all_jobs(&next).count();
        ensure!(count > 0, "empty retry");
        let mut seen = BTreeSet::new();
        for page in &next {
            ensure!(page["total_count"] == count, "incomplete retry pages");
            for job in page["jobs"].as_array().context("missing retry jobs")? {
                let id = job["id"].as_u64().context("missing retry ID")?;
                ensure!(id > 0 && ids.insert(id), "invalid or reused retry ID");
                ensure!(job["run_attempt"] == attempt, "nonconsecutive retry");
                for field in ["run_url", "run_id", "head_sha", "workflow_name"] {
                    ensure!(job[field] == initial[field], "retry changed {field}");
                }
                let name = job["name"].as_str().context("missing retry name")?;
                let Some(name) = name.strip_prefix(prefix) else {
                    continue;
                };
                ensure!(seen.insert(name), "duplicate retry {name}");
                let prior = selected.get_mut(name).context("unplanned retry")?;
                let old = all_jobs(pages)
                    .find(|j| j["id"] == *prior)
                    .context("missing prior job")?;
                ensure!(
                    job["labels"] == old["labels"] && job["conclusion"] != "skipped",
                    "changed host or skipped retry"
                );
                if carried_execution(old, job)? {
                    continue;
                }
                ensure!(
                    name != "Reconcile and select R1 cases",
                    "verify rerun planner as a fresh dispatch"
                );
                *prior = id;
            }
        }
        start = pages.len();
        pages.extend(next);
    }
    Ok(())
}

// GitHub can copy completed jobs into a partial retry under new check IDs.
// Their original execution predates the creation of the new check. Preserve
// the actual execution ID so receipts still use its artifact suffix.
fn carried_execution(old: &Value, job: &Value) -> Result<bool> {
    let (Some(created), Some(finished)) =
        (job["created_at"].as_str(), job["completed_at"].as_str())
    else {
        return Ok(false);
    };
    if finished >= created {
        return Ok(false);
    }
    let started = job["started_at"]
        .as_str()
        .context("missing execution start")?;
    ensure!(
        [started, finished, created].iter().all(|s| {
            s.len() == 20
                && s.bytes().zip(b"0000-00-00T00:00:00Z").all(|(b, &pattern)| {
                    if pattern == b'0' {
                        b.is_ascii_digit()
                    } else {
                        b == pattern
                    }
                })
        }) && started <= finished,
        "invalid carried execution times"
    );
    ensure!(
        job["status"] == "completed"
            && job["runner_id"].as_u64().is_some_and(|id| id > 0)
            && job["steps"]
                .as_array()
                .is_some_and(|steps| !steps.is_empty()),
        "missing carried execution evidence"
    );
    for field in [
        "started_at",
        "completed_at",
        "status",
        "conclusion",
        "steps",
        "runner_id",
        "runner_name",
        "runner_group_name",
        "head_branch",
    ] {
        ensure!(
            job[field] == old[field],
            "carried execution changed {field}"
        );
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::super::{Dispatch, check, successful_jobs, tests::fixture};
    use super::*;
    use serde_json::json;

    #[test]
    fn carried_planner_and_worker_keep_their_original_receipt_ids() {
        let (mut d, _) = setup();
        let mut copies = Vec::new();
        for job in d.pages[0]["jobs"].as_array_mut().unwrap() {
            job["created_at"] = json!("2026-12-14T08:53:00Z");
            job["started_at"] = json!("2026-12-14T08:54:28Z");
            job["completed_at"] = json!("2026-12-14T08:56:11Z");
            job["runner_id"] = json!(123);
            job["steps"] = json!([{"name":"run","status":"completed"}]);
            let mut copy = job.clone();
            copy["id"] = json!(job["id"].as_u64().unwrap() + 10);
            copy["run_attempt"] = json!(2);
            copy["created_at"] = json!("2026-12-14T11:45:24Z");
            copies.push(copy);
        }
        let retry = |jobs: Vec<Value>| {
            let mut selected = d.jobs.clone();
            apply(
                &mut d.pages.clone(),
                &mut selected,
                1,
                vec![vec![json!({"total_count":jobs.len(),"jobs":jobs})]],
            )?;
            Ok::<_, anyhow::Error>(selected)
        };
        assert_eq!(retry(copies.clone()).unwrap(), d.jobs);
        for (field, value) in [
            ("conclusion", json!("success")),
            ("steps", json!([{"name":"other"}])),
            ("runner_id", json!(124)),
            ("started_at", json!("2026-12-14T08:54:29Z")),
            ("created_at", json!("not a timestamp")),
        ] {
            let mut altered = copies.clone();
            altered[1][field] = value;
            assert!(retry(altered).is_err(), "{field}");
        }
        copies[1]["created_at"] = json!("2026-12-14T08:56:11Z");
        assert_eq!(
            retry(copies.clone()).unwrap()["R1 ubuntu-latest debug shard 0"],
            12
        );
        copies[0]["created_at"] = json!("2026-12-14T08:53:00Z");
        assert!(retry(copies).is_err());
    }

    fn setup() -> (Dispatch, Value) {
        let (files, manifest, mut pages) = fixture();
        let worker = &mut pages[0]["jobs"][1];
        worker["status"] = json!("completed");
        worker["conclusion"] = json!("failure");
        let mut retry = worker.clone();
        retry["id"] = json!(4);
        retry["run_attempt"] = json!(2);
        retry["conclusion"] = json!("success");
        let jobs = check(&files, &manifest, &pages, 9, 1).unwrap();
        (
            Dispatch {
                files,
                jobs,
                passed: successful_jobs(&pages),
                pages,
            },
            retry,
        )
    }

    fn one(job: Value) -> Vec<Value> {
        vec![json!({"total_count":1,"jobs":[job]})]
    }

    #[test]
    fn newest_attempt_alone_selects_the_artifact_and_verdict() {
        let (mut dispatch, retry) = setup();
        let row = json!({"os":"ubuntu-latest","profile":"debug","shard":0});
        let mut failed = retry.clone();
        failed["run_attempt"] = json!(3);
        failed["id"] = json!(5);
        failed["conclusion"] = json!("cancelled");
        apply(&mut dispatch.pages, &mut dispatch.jobs, 1, vec![one(retry)]).unwrap();
        let (name, id, _) = dispatch.worker(&row).unwrap();
        assert_eq!((name.as_str(), id), ("r1-ubuntu-latest-debug-0-2", 4));
        assert!(successful_jobs(&dispatch.pages).contains(&id));
        apply(
            &mut dispatch.pages,
            &mut dispatch.jobs,
            2,
            vec![one(failed)],
        )
        .unwrap();
        let (name, id, _) = dispatch.worker(&row).unwrap();
        assert_eq!((name.as_str(), id), ("r1-ubuntu-latest-debug-0-3", 5));
        assert!(!successful_jobs(&dispatch.pages).contains(&id));
        assert_eq!(dispatch.jobs["Windows logical publication controls"], 3);
        assert_eq!(dispatch.pages[0]["jobs"][1]["conclusion"], "failure");
    }

    #[test]
    fn every_retry_page_and_job_updates_only_its_own_dispatch() {
        let (mut d, worker) = setup();
        let mut unrelated = worker.clone();
        unrelated["name"] = json!("native (ubuntu-latest)");
        unrelated["id"] = json!(5);
        let mut publication = d.pages[1]["jobs"][0].clone();
        publication["id"] = json!(6);
        publication["run_attempt"] = json!(2);
        let mut last = worker.clone();
        last["run_attempt"] = json!(3);
        last["id"] = json!(7);
        last["conclusion"] = json!("failure");
        let second = vec![
            json!({"total_count":3,"jobs":[unrelated,worker]}),
            json!({"total_count":3,"jobs":[publication]}),
        ];
        let mut interim = d.jobs.clone();
        apply(&mut d.pages.clone(), &mut interim, 1, vec![second.clone()]).unwrap();
        assert_eq!(interim["R1 ubuntu-latest debug shard 0"], 4);
        assert_eq!(interim["Windows logical publication controls"], 6);
        apply(&mut d.pages, &mut d.jobs, 1, vec![second, one(last)]).unwrap();
        assert_eq!(d.jobs["Reconcile and select R1 cases"], 1);
        assert_eq!(d.jobs["R1 ubuntu-latest debug shard 0"], 7);
        assert_eq!(d.jobs["Windows logical publication controls"], 6);
        assert_eq!(d.jobs.len(), 3);
        assert_eq!(all_jobs(&d.pages).count(), 7);
        assert_eq!(successful_jobs(&d.pages), BTreeSet::from([1, 3, 4, 5, 6]));
    }

    #[test]
    fn standalone_retries_do_not_require_the_reusable_workflow_prefix() {
        let (mut d, mut worker) = setup();
        for job in d
            .pages
            .iter_mut()
            .flat_map(|p| p["jobs"].as_array_mut().unwrap())
            .chain(std::iter::once(&mut worker))
        {
            job["workflow_name"] = json!("R1 qualification");
            job["name"] = json!(job["name"].as_str().unwrap().split_once(" / ").unwrap().1);
        }
        apply(&mut d.pages, &mut d.jobs, 1, vec![one(worker)]).unwrap();
        assert_eq!(d.jobs["R1 ubuntu-latest debug shard 0"], 4);
    }

    #[test]
    fn retry_errors_cannot_be_silently_ignored_or_replaced_with_defaults() {
        let (d, worker) = setup();
        let reject = |mut jobs: BTreeMap<String, u64>, attempt, pages, reason: &str| {
            let error = apply(&mut d.pages.clone(), &mut jobs, attempt, vec![pages]).unwrap_err();
            assert_eq!(error.to_string(), reason);
        };
        let mut wrapped = worker.clone();
        wrapped["run_attempt"] = json!(0);
        reject(d.jobs.clone(), u64::MAX, one(wrapped), "attempt overflow");
        let mut malformed = one(worker.clone());
        malformed.push(json!({"total_count":1,"jobs":null}));
        reject(d.jobs.clone(), 1, malformed, "missing retry jobs");
        for (field, value, reason) in [
            ("id", Value::Null, "missing retry ID"),
            ("name", Value::Null, "missing retry name"),
            (
                "name",
                json!("decision-inventory / unknown"),
                "unplanned retry",
            ),
        ] {
            let mut invalid = worker.clone();
            invalid[field] = value;
            reject(d.jobs.clone(), 1, one(invalid), reason);
        }
        let mut missing = d.jobs.clone();
        missing.insert("R1 ubuntu-latest debug shard 0".into(), 99);
        reject(missing, 1, one(worker), "missing prior job");
    }

    #[test]
    fn retry_history_requires_consecutive_complete_unambiguous_attempts() {
        let (dispatch, retry) = setup();
        let reject = |groups| {
            assert!(
                apply(
                    &mut dispatch.pages.clone(),
                    &mut dispatch.jobs.clone(),
                    1,
                    groups
                )
                .is_err()
            )
        };
        reject(vec![]);
        reject(vec![vec![]]);
        reject(vec![vec![json!({"total_count":2,"jobs":[retry]})]]);
        let mut duplicate = retry.clone();
        duplicate["id"] = json!(5);
        reject(vec![vec![
            json!({"total_count":2,"jobs":[retry,duplicate]}),
        ]]);
        for (field, bad) in [
            (
                "name",
                json!("decision-inventory / Reconcile and select R1 cases"),
            ),
            ("name", json!("decision-inventory / unknown")),
            ("run_id", json!(10)),
            ("run_url", json!("elsewhere")),
            ("run_attempt", json!(3)),
            ("workflow_name", json!("R1 qualification")),
            ("head_sha", json!("other")),
            ("id", json!(2)),
            ("id", json!(0)),
            ("labels", json!(["macos-latest"])),
            ("conclusion", json!("skipped")),
        ] {
            let mut job = retry.clone();
            job[field] = bad;
            reject(vec![one(job)]);
        }
        let mut pending = retry.clone();
        pending["status"] = json!("queued");
        pending["conclusion"] = Value::Null;
        let mut third = retry.clone();
        third["run_attempt"] = json!(3);
        third["id"] = json!(5);
        reject(vec![one(pending), one(third.clone())]);
        let mut unrelated = retry.clone();
        unrelated["name"] = json!("native (macos-latest)");
        let mut jobs = dispatch.jobs.clone();
        apply(
            &mut dispatch.pages.clone(),
            &mut jobs,
            1,
            vec![one(unrelated), one(third)],
        )
        .unwrap();
        assert_eq!(jobs["R1 ubuntu-latest debug shard 0"], 5);
    }
}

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
                ensure!(
                    name != "Reconcile and select R1 cases",
                    "verify rerun planner as a fresh dispatch"
                );
                let prior = selected.get_mut(name).context("unplanned retry")?;
                let old = all_jobs(pages)
                    .find(|j| j["id"] == *prior)
                    .context("missing prior job")?;
                ensure!(
                    job["labels"] == old["labels"] && job["conclusion"] != "skipped",
                    "changed host or skipped retry"
                );
                *prior = id;
            }
        }
        start = pages.len();
        pages.extend(next);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{Dispatch, check, successful_jobs, tests::fixture, unix};
    use super::*;
    use serde_json::json;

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
        let (name, id, _) = unix::identity(&row, &dispatch).unwrap();
        assert_eq!((name.as_str(), id), ("r1-ubuntu-latest-debug-0-2", 4));
        assert!(successful_jobs(&dispatch.pages).contains(&id));
        apply(
            &mut dispatch.pages,
            &mut dispatch.jobs,
            2,
            vec![one(failed)],
        )
        .unwrap();
        let (name, id, _) = unix::identity(&row, &dispatch).unwrap();
        assert_eq!((name.as_str(), id), ("r1-ubuntu-latest-debug-0-3", 5));
        assert!(!successful_jobs(&dispatch.pages).contains(&id));
        assert_eq!(dispatch.jobs["Windows logical publication controls"], 3);
        assert_eq!(dispatch.pages[0]["jobs"][1]["conclusion"], "failure");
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

#[cfg(test)]
mod tests_planning {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_carried_job_must_retain_the_completion_time() {
        let old = json!({
            "started_at":"2026-12-14T08:54:28Z", "completed_at":"2026-12-14T08:56:11Z",
            "runner_id":123, "steps":[{"name":"run"}], "status":"completed", "conclusion":"success"
        });
        let mut job = old.clone();
        job["created_at"] = json!("2026-12-14T11:45:24Z");
        assert_eq!(carried_execution(&old, &job).ok(), Some(true));
        job["completed_at"] = json!("2026-12-14T08:56:12Z");
        assert_eq!(
            carried_execution(&old, &job)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("carried execution changed completed_at")
        );
    }
}

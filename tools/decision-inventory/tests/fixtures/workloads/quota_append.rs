#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[test]
    fn retry_replaces_only_the_current_payload_and_requires_exact_rows() {
        let old = expected("engine", "fail", 3, 41, 122);
        let retry = expected("engine", "retry", 4, 42, 122);
        assert_eq!(old["native_category"], "Quota");
        assert_eq!(old["native_raw_code"], 122);
        assert_eq!(
            old["current_rows"][0]["bytes_hex"].as_str().unwrap().len(),
            1024
        );
        assert_eq!(
            retry["current_rows"][0]["bytes_hex"]
                .as_str()
                .unwrap()
                .len(),
            131072
        );
        assert_eq!(retry["current_rows"][1]["integer"], 18);
        assert_eq!(retry["retained_rows"], old["current_rows"]);
        assert_eq!(retry["retained_rows"][1]["integer"], 17);
        assert!(verify(&retry, "engine", "retry", 4, 42, 122).is_ok());
        for field in [
            "blocked_write_error",
            "current_rows",
            "retained_rows",
            "terminal_error",
        ] {
            let mut damaged = retry.clone();
            damaged[field] = json!(null);
            assert!(verify(&damaged, "engine", "retry", 4, 42, 122).is_err());
        }
        assert!(verify(&old, "engine", "fail", 3, 41, 122).is_ok());
        assert!(verify(&old, "engine", "fail", 3, 0, 122).is_err());
        assert!(verify(&old, "engine", "fail", 2, 41, 122).is_err());
    }

    #[test]
    fn append_failures_distinguish_full_quota_and_each_sync_outcome() {
        for (stage, code, category, operation, commit) in [
            ("fail", 112, "DiskFull", "Write", 14),
            ("fail", 122, "Quota", "Write", 14),
            ("fail-sync", 5, "Other", "Sync", 14),
            ("fail-slot-sync", 5, "Other", "Sync", 15),
            ("fail-witness-sync", 5, "Other", "Sync", 15),
            ("inspect", 5, "None", "None", 0),
        ] {
            let row = expected("engine", stage, 3, 41, code);
            assert_eq!(row["native_category"], category);
            assert_eq!(row["native_operation"], operation);
            assert_eq!(row["commit_error"], commit);
        }
    }

    #[test]
    fn append_oracle_checks_the_commit_error_in_addition_to_the_write_block() {
        let mut row = expected("engine", "fail", 3, 41, 122);
        assert!(verify(&row, "engine", "fail", 3, 41, 122).is_ok());
        row["commit_error"] = json!(15);
        let result = verify(&row, "engine", "fail", 3, 41, 122);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("fixture oracle mismatch: commit_error")
        );
    }
}

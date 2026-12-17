#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn exchange_and_cleanup_need_both_apfs_and_a_compaction_request() {
        for (mode, row) in [
            (
                "space-exchange",
                json!({"stage":"exchange-completed","operation":"compact","pid":17,
                    "before_bytes":66_154_496,"after_bytes":63_074_304}),
            ),
            (
                "space-exchange",
                json!({"stage":"exchange","operation":"compact","pid":17,"error":15,
                    "native_operation":"Exchange","category":"DiskFull","raw":28}),
            ),
            (
                "space-cleanup",
                json!({"stage":"cleanup","operation":"compact","pid":17,
                    "before_bytes":66_154_496,"after_bytes":63_074_304}),
            ),
        ] {
            for (profile, label, valid) in [
                (Profile::Apfs, "compact", true),
                (Profile::Apfs, "backup", false),
                (Profile::Ntfs, "compact", false),
            ] {
                let mut trial = row.clone();
                trial["operation"] = json!(label);
                let rows = [trial, oracle::completion(mode, "id")];
                let result = verify_phase(&rows, "id", mode, label, 17, profile);
                if valid {
                    assert!(result.is_ok());
                } else {
                    assert_eq!(result.unwrap_err().to_string(), "unknown maintenance phase");
                }
            }
        }
    }

    #[test]
    fn failure_needs_a_numeric_partial_size_and_matching_category() {
        for (profile, raw, category) in [
            (Profile::NtfsQuota(1295), 1295, "Quota"),
            (Profile::NtfsQuota(112), 112, "DiskFull"),
            (Profile::Apfs, 28, "DiskFull"),
        ] {
            let mut rows = [
                json!({"stage":"fail","operation":"restore","pid":4,"error":14,
                    "category":category,"raw":raw,"native_operation":"Write",
                    "source_unchanged":true,"backup_unchanged":true}),
                oracle::completion("space-fail", "id"),
            ];
            for (value, valid) in [
                (json!(oracle::MIB), true),
                (json!(COPY_BYTES - 1), true),
                (json!(oracle::MIB - 1), false),
                (json!(COPY_BYTES), false),
                (json!("1048576"), false),
                (Value::Null, false),
            ] {
                rows[0]["partial_bytes"] = value;
                let result = verify_phase(&rows, "id", "space-fail", "restore", 4, profile);
                assert_eq!(result.is_ok(), valid);
            }
        }
    }
}

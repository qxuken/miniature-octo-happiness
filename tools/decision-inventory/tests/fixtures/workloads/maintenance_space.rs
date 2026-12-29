#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn namespace_receipts_distinguish_completed_exchange_refusal_and_cleanup() {
        for (mode, stage) in [
            ("space-exchange", "exchange-completed"),
            ("space-exchange", "exchange"),
            ("space-cleanup", "cleanup"),
        ] {
            let row = if stage == "exchange" {
                json!({"stage":stage, "operation":"compact", "pid":42, "error":15,
                    "native_operation":"Exchange", "category":"DiskFull", "raw":28})
            } else {
                json!({"stage":stage, "operation":"compact", "pid":42,
                    "before_bytes":66_154_496, "after_bytes":63_074_304})
            };
            let verify = |label, profile| {
                verify_phase(
                    &[row.clone(), oracle::completion(label, "source")],
                    "source",
                    label,
                    "compact",
                    42,
                    profile,
                )
            };
            assert!(verify(mode, Profile::Apfs).is_ok());
            assert!(verify(mode, Profile::Ntfs).is_err());
            assert!(verify("unknown", Profile::Apfs).is_err());
        }
    }

    #[test]
    fn retry_retirement_and_fresh_reopen_bind_the_right_image_and_process() {
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/resource-oracles.json")).unwrap();
        let source = fixture["source"].as_str().unwrap();
        for (mode, label, profile) in [
            ("space-check", "original", "inspect"),
            ("space-advance", "advanced", "faults"),
        ] {
            let mut row = fixture["compound"][profile][0].clone();
            row["phase"] = json!(format!("space_{label}"));
            row["detail"] = json!({"fresh_process":true});
            let verify = |row| {
                verify_phase(
                    &[row, oracle::completion(mode, source)],
                    source,
                    mode,
                    label,
                    1,
                    Profile::Apfs,
                )
            };
            assert!(verify(row.clone()).is_ok());
            for (field, bad) in [
                ("roots", json!(63)),
                ("revision", json!(211)),
                ("detail", json!({"fresh_process":false})),
            ] {
                let mut edited = row.clone();
                edited[field] = bad;
                assert!(verify(edited).is_err(), "{field}");
            }
        }
        for (profile, replaces) in [
            (Profile::Apfs, true),
            (Profile::Ntfs, false),
            (Profile::NtfsQuota(1295), false),
        ] {
            for label in ["compact", "backup", "restore"] {
                let existing_rejected = !(replaces && label == "compact");
                let row = json!({"stage":"retry","operation":label,"pid":42,"partial_rejected":true,
                    "existing_rejected":existing_rejected,"partial_preserved":true,"matches_backup":true});
                let check = |row| {
                    verify_phase(
                        &[row, oracle::completion("space-retry", source)],
                        source,
                        "space-retry",
                        label,
                        42,
                        profile,
                    )
                };
                assert!(check(row.clone()).is_ok());
                for field in [
                    "partial_rejected",
                    "partial_preserved",
                    "existing_rejected",
                    "matches_backup",
                ] {
                    let mut edited = row.clone();
                    edited[field] = json!(!row[field].as_bool().unwrap());
                    assert!(check(edited).is_err(), "{field}");
                }
                let done = [
                    json!({"stage":"retire","operation":label,"pid":42,"owned_outputs_removed":true}),
                    oracle::completion("space-retire", source),
                ];
                assert!(verify_phase(&done, source, "space-retire", label, 42, profile).is_ok());
                assert!(verify_phase(&done, source, "space-retire", label, 0, profile).is_err());
                assert!(verify_phase(&done, source, "space-retire", "other", 42, profile).is_err());
                assert!(
                    verify_phase(&done[..1], source, "space-retire", label, 42, profile).is_err()
                );
            }
        }
    }
}

#[test]
fn error_codes_distinguish_capacity_and_individual_quota() {
    assert_eq!(Profile::Ntfs.errno(), 112);
    assert_eq!(Profile::NtfsQuota(1295).errno(), 1295);
    assert_eq!(Profile::Apfs.errno(), 28);
}

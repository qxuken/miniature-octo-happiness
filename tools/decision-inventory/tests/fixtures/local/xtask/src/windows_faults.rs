#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn offline_device_unknown_exercise_mode_has_no_receipt() {
        let result = std::panic::catch_unwind(|| expected(7, Phase::Exercise));
        let message = result.err().and_then(|e| e.downcast::<&str>().ok());
        assert_eq!(
            message.as_deref().copied(),
            Some("internal error: entered unreachable code: fixture mode")
        );
    }

    #[test]
    fn recovery_receipts_are_distinct_from_exercise_and_full_disk_receipts() {
        assert_eq!(
            expected(6, Phase::VerifyFull),
            json!({"mode":6,"reopened":3,"retained_revision":2,"verified":true})
        );
        for (mode, reopened) in [(0, 4), (1, 3), (2, 4), (3, 4), (4, 3), (5, 3), (6, 3)] {
            assert_eq!(
                expected(mode, Phase::Recover),
                json!({"mode":mode,"reopened":reopened,"final":4,"retained_revision":2,"verified":true})
            );
        }
        for (mode, status, syncs, root, witness, errno) in [
            (0, 0, 3, 1, 1, 0),
            (1, 14, 1, 0, 0, 1117),
            (2, 15, 2, 1, 0, 1117),
            (3, 15, 3, 1, 1, 1117),
            (4, 15, 1, 1, 0, 1117),
            (5, 14, 0, 0, 0, 112),
            (6, 14, 0, 0, 0, 112),
        ] {
            let row = expected(mode, Phase::Exercise);
            assert_eq!(row["status"], status);
            assert_eq!(row["syncs"], syncs);
            assert_eq!(row["root_writes"], root);
            assert_eq!(row["witness_writes"], witness);
            assert_eq!(row["native_errno"], errno);
        }
    }
}

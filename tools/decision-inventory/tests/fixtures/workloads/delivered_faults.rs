#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[test]
    fn independently_recorded_exercise_and_recovery_rows_cover_six_modes() {
        assert!(self_check().is_ok());
        for (mode, status, visible, reopened, syncs, roots, witnesses, hits, errno) in [
            (0, 0, 4, 4, 3, 1, 1, 0, 0),
            (1, 14, 3, 3, 1, 0, 0, 1, 0),
            (2, 15, 3, 4, 2, 1, 0, 1, 0),
            (3, 15, 3, 4, 3, 1, 1, 1, 0),
            (4, 15, 3, 3, 1, 1, 0, 1, 0),
            (5, 14, 3, 3, 0, 0, 0, 0, 28),
        ] {
            let exercise = json!({"mode":mode,"status":status,"visible":visible,"syncs":syncs,"root_writes":roots,
                "witness_writes":witnesses,"hits":hits,"native_errno":errno,"verified":true});
            let mut recovered = json!({"mode":mode,"reopened":reopened,"final":4,"retained_revision":2,"verified":true});
            assert_eq!(
                combine(&exercise, &recovered, mode).unwrap()["reopened"],
                reopened
            );
            recovered["retained_revision"] = json!(3);
            assert!(combine(&exercise, &recovered, mode).is_err());
        }
        for (key, full) in [("seeded", false), ("reopened", true)] {
            let record = json!({"mode":5,(key):3,"retained_revision":2,"verified":true});
            assert!(full_space_phase(&record, full).is_ok());
            assert!(full_space_phase(&record, !full).is_err());
        }
    }
}

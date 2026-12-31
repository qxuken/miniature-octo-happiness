// Keep the original validators in the call path. Record their inputs only
// while checking the self-test's independent corruption matrix.
#[cfg(unix)]
#[derive(Default)]
struct Inputs {
    rows: Vec<(u32, Value)>,
    phases: Vec<(Value, Value)>,
}
#[cfg(unix)]
thread_local! {
    static INPUTS: std::cell::RefCell<Option<Inputs>> = const { std::cell::RefCell::new(None) };
}
#[cfg(unix)]
fn observed(row: &Value, mode: u32) -> Result<Value> {
    INPUTS.with_borrow_mut(|inputs| {
        if let Some(inputs) = inputs {
            inputs.rows.push((mode, row.clone()));
        }
    });
    validate(row, mode)
}
#[cfg(unix)]
fn checked(a: &Value, b: &Value, mode: u32) -> Result<Value> {
    INPUTS.with_borrow_mut(|inputs| {
        if let Some(inputs) = inputs {
            inputs.phases.push((a.clone(), b.clone()));
        }
    });
    combine(a, b, mode)
}

#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn self_check_exercises_every_field_and_both_phase_identities() {
        INPUTS.replace(Some(Inputs::default()));
        assert!(self_check().is_ok());
        let inputs = INPUTS.take().unwrap();
        let fields = [
            "status",
            "visible",
            "reopened",
            "hits",
            "native_errno",
            "final",
            "retained_revision",
            "syncs",
            "root_writes",
            "witness_writes",
            "mode",
        ];
        let width = fields.len() + 2;
        assert_eq!(inputs.rows.len(), 6 * width);
        for (mode, rows) in inputs.rows.chunks_exact(width).enumerate() {
            let valid = &rows[0].1;
            assert_eq!(valid["mode"], mode);
            assert_eq!(valid["verified"], true);
            for (field, (index, actual)) in fields.iter().zip(&rows[1..]) {
                let mut expected = valid.clone();
                expected[*field] = json!(99);
                assert_eq!(*index as usize, mode);
                assert_eq!(actual, &expected);
            }
            let mut numeric = valid.clone();
            numeric["verified"] = json!(1);
            assert_eq!(rows[width - 1], (mode as u32, numeric));
        }
        let phases = inputs
            .phases
            .iter()
            .map(|(a, b)| json!([a["mode"], b["mode"], b["verified"]]))
            .collect::<Vec<_>>();
        assert_eq!(
            phases,
            [
                json!([true, 1, true]),
                json!([1, 1.0, true]),
                json!([1, 2, true]),
                json!([1, 1, false]),
            ]
        );
    }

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

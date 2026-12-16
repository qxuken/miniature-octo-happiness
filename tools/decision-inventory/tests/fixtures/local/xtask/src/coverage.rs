#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn each_mode_and_calibration_case_has_its_own_contract() {
        for (mode, name, metric) in [
            (Mode::Line, "line", "lines"),
            (Mode::Branch, "branch", "branches"),
            (Mode::Condition, "condition", "branches"),
            (Mode::Mcdc, "mcdc", "mcdc"),
        ] {
            assert_eq!(mode.name(), name);
            assert_eq!(mode.metric(), metric);
        }
        for (case, branches, expected) in [
            ("partial", 2, 0),
            ("branch-complete", 6, 2),
            ("complete", 6, 3),
        ] {
            for covered in 0..=3 {
                let totals = json!({"branches":{"count":6,"covered":branches},"mcdc":{"count":3,"covered":covered}});
                assert_eq!(
                    validate_calibration(&totals, Mode::Mcdc, case).is_ok(),
                    covered == expected
                );
            }
        }
    }
}

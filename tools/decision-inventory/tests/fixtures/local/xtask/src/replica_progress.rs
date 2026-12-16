#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn utc_boundaries_do_not_admit_an_invalid_month_day_or_time() {
        for (year, month, max) in [
            (2023, 2, 28),
            (2024, 2, 29),
            (1900, 2, 28),
            (2000, 2, 29),
            (2024, 4, 30),
            (2024, 12, 31),
        ] {
            for day in [0, 1, max, max + 1] {
                let sample = format!("{year}-{month:02}-{day:02}T23:59:59.999999Z");
                assert_eq!(
                    valid_timestamp(&sample),
                    (1..=max).contains(&day),
                    "{sample}"
                );
            }
        }
        for sample in [
            "2024-00-01T00:00:00.000000Z",
            "2024-13-01T00:00:00.000000Z",
            "2024-01-01T24:00:00.000000Z",
            "2024-01-01T01:60:00.000000Z",
            "2024-01-01T01:00:60.000000Z",
            "2024-02-2XT01:00:00.000000Z",
            "0000-01-01T01:00:00.000000Z",
        ] {
            assert!(!valid_timestamp(sample), "{sample}");
        }
    }
}

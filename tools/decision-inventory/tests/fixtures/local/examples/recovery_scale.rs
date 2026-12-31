#[cfg(test)]
mod tests_local {
    #[test]
    fn scaling_reopens_each_shape() {
        let checks = super::v::collect(|| {
            let result = super::main();
            assert_eq!(result, Ok(()));
        });
        // The disposable adapter reduces each input size by 1000.
        let sizes = [1, 2, 4, 8, 16];
        checks.expect("rows.len(),records", sizes.len());
        checks.expect("info.revision,2", 5 * sizes.len());
        checks.expect("value.as_u64()?", sizes.iter().sum());
    }
}

// Validate sample completeness at the reporting boundary, before the
// benchmark selects its minimum, median and maximum by position.
trait SampleWindow {
    fn sort_measured(&mut self);
}
impl SampleWindow for Vec<u128> {
    fn sort_measured(&mut self) {
        assert_eq!(self.len(), 5);
        self.sort_unstable();
    }
}

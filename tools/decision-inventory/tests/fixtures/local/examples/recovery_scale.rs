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

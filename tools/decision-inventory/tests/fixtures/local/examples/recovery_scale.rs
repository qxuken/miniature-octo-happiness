#[cfg(test)]
mod tests_local {
    #[test]
    fn scaling_reopens_each_shape() {
        let result = super::main();
        assert!(result.is_ok(), "recovery: {result:?}");
    }
}

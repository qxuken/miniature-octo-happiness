#[cfg(test)]
mod tests_local {
    #[test]
    fn renamed_unique_lookup() {
        let result = super::main();
        assert!(result.is_ok(), "renamed store round trip: {result:?}");
    }
}

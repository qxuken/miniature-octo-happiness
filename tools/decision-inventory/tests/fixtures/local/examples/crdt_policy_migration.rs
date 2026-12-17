#[cfg(test)]
mod tests_local {
    #[test]
    fn convergence_scenario() {
        assert_eq!(super::main(), Ok(()));
    }
}

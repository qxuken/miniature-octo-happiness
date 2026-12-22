#[cfg(test)]
mod tests_local {
    pub(super) fn fixture_args() -> impl Iterator<Item = String> {
        ["private-consumer", weekend_db::version::SOURCE_ID]
            .map(String::from)
            .into_iter()
    }
    #[test]
    fn consumer_round_trip() {
        let result = super::main();
        assert!(result.is_ok(), "consumer: {result:?}");
    }
}
use tests_local::fixture_args;

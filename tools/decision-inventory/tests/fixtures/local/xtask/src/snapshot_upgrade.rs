#[cfg(test)]
mod tests_artifacts {
    use super::*;

    #[test]
    fn cargo_inputs_keep_both_library_paths_and_both_search_directories() {
        let artifact = |name: &str, files: &[&str]| {
            json!({
                "reason":"compiler-artifact","target":{"name":name},"filenames":files
            })
        };
        let messages = format!(
            "{}\n{}",
            artifact("weekend_db", &["a/engine.rlib"]),
            artifact("rcgen", &["b/symbols.rmeta", "b/credentials.rlib"])
        );
        let required = ["weekend_db", "rcgen"];
        let link = FixtureLink::from_build(&messages, &required);
        assert!(link.is_ok());
        assert_eq!(
            link.unwrap().flags(),
            [
                "--extern",
                "rcgen=b/credentials.rlib",
                "--extern",
                "weekend_db=a/engine.rlib",
                "-L",
                "dependency=a",
                "-L",
                "dependency=b"
            ]
            .map(OsString::from)
        );
        let missing = FixtureLink::from_build(
            &artifact("weekend_db", &["a/engine.rlib"]).to_string(),
            &required,
        );
        assert_eq!(
            missing.err().map(|e| e.to_string()).as_deref(),
            Some("missing Cargo rlib for rcgen")
        );
        let empty = FixtureLink::from_build("", &[]).unwrap();
        assert!(empty.flags().is_empty());
    }
}

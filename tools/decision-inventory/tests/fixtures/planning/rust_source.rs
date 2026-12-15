#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn depfile_enumeration_matches_exact_extension_and_visits_nested_outputs() {
        let tmp = Scratch::new(&std::env::temp_dir(), "source-deps").unwrap();
        let root = tmp.path();
        assert!(files(root, "d").unwrap().is_empty());
        fs::create_dir(root.join("nested.d")).unwrap();
        for p in ["a.d", "nested.d/b.d", "c.d.tmp", "README"] {
            fs::write(root.join(p), "").unwrap();
        }
        let mut found = files(root, "d").unwrap();
        found.sort();
        assert_eq!(found, [root.join("a.d"), root.join("nested.d/b.d")]);
        assert!(files(&root.join("missing"), "d").is_err());
    }
}

#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn preview_requires_a_new_mutated_executable_and_preserves_source_bytes() {
        let tmp = Scratch::new(&std::env::temp_dir(), "preview-artifacts").unwrap();
        let root = tmp.path();
        let file = root.join("lib.rs");
        assert!(invalidate(&file).is_err());
        fs::write(&file, "source").unwrap();
        let before = SystemTime::now();
        invalidate(&file).unwrap();
        assert!(file.metadata().unwrap().modified().unwrap() > before);
        assert_eq!(fs::read(&file).unwrap(), b"source");
        let case: Case = serde_json::from_value(
            json!({"name":"probe","file":"src/lib.rs","old":"A","new":"B",
            "test":"probe","target":"--lib","occurrence":1,"package":"weekend-db"}),
        )
        .unwrap();
        let row = |fresh| {
            format!(
                "{}\n{}\n",
                json!({"reason":"compiler-artifact","executable":"/build/core","fresh":fresh,
            "target":{"kind":["lib"],"name":"weekend_db"},"profile":{"test":true}}),
                json!({"reason":"build-finished","success":true})
            )
        };
        let mut seen = BTreeSet::new();
        let log = root.join("case.stdout.log");
        assert!(rebuilt(root, "case", &case, Builds::Baseline(&mut seen)).is_err());
        fs::write(&log, row(false)).unwrap();
        assert!(rebuilt(root, "case", &case, Builds::Baseline(&mut seen)).unwrap());
        assert!(rebuilt(root, "case", &case, Builds::Mutant(&seen)).unwrap());
        fs::write(&log, row(true)).unwrap();
        assert!(rebuilt(root, "case", &case, Builds::Baseline(&mut seen)).unwrap());
        assert!(!rebuilt(root, "case", &case, Builds::Mutant(&seen)).unwrap());
        fs::write(&log, "invalid").unwrap();
        assert!(!rebuilt(root, "case", &case, Builds::Mutant(&seen)).unwrap());
    }
}

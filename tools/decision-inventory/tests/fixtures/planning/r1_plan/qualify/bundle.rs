#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn full_candidate_classifies_unsupplied_and_unreadable_evidence() {
        let tmp = Scratch::new(&std::env::temp_dir(), "candidate-gaps").unwrap();
        let src = tmp.path().join("src");
        std::fs::create_dir(&src).unwrap();
        std::fs::write(src.join("Cargo.toml"), "[package]\nrust-version='1.100'\n").unwrap();
        let mut pins = Pins {
            revision: "a".repeat(40),
            plan_sha256: "b".repeat(64),
            receipts: BTreeMap::from([("soak".to_string(), "c".repeat(64))]),
        };
        let mut index = Index::default();
        let mut manifest = json!({"base":null,"r1":{"full":true,"windows_publication":{"required":true}},"coverage":{"required":true}});
        candidate::check(&mut index, &mut pins, tmp.path(), &src, &manifest).unwrap();
        assert!(index.rejected.contains_key("soak"));
        for key in ["fuzz", "benchmark", "resource"] {
            assert!(index.missing.contains(&key));
        }
        assert!(pins.receipts.is_empty());
        assert!(!index.complete());
        manifest["base"] = json!("other");
        assert!(candidate::check(&mut index, &mut pins, tmp.path(), &src, &manifest).is_err());
    }
}

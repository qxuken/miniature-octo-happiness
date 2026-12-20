#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::catalog;
    use std::fs;

    #[test]
    fn coordinator_oracle_needs_all_and_only_current_mutation_sources() {
        let (_guard, root) = catalog::sample("oracle");
        fs::create_dir_all(root.join("xtask/tests")).unwrap();
        let registry = json!({"cases":[
            {"name":"r1-coordinator-first","file":"lib.rs"},
            {"name":"r1-coordinator-second","file":"main.rs"},
            {"name":"r1-coordinator-shared","file":"main.rs"},
            {"name":"unrelated","file":"other.rs"}
        ]});
        let empty = json!({"cases":[]});
        let sources = BTreeMap::from([
            (String::from("lib.rs"), hash(b"library")),
            (String::from("main.rs"), hash(b"driver")),
        ]);
        let check = |mutations: &Value, pins: Value| {
            let data = serde_json::to_vec(&json!({"source_sha256":pins})).unwrap();
            fs::write(root.join(COORDINATOR_ORACLE), &data).unwrap();
            let refs = BTreeMap::from([(COORDINATOR_ORACLE.to_owned(), hash(&data))]);
            coordinator_source_pins(&root, mutations, &sources, &refs)
                .err()
                .map(|e| e.to_string())
        };
        assert!(coordinator_source_pins(&root, &empty, &sources, &BTreeMap::new()).is_ok());
        assert_eq!(
            coordinator_source_pins(&root, &registry, &sources, &BTreeMap::new())
                .unwrap_err()
                .to_string(),
            "Windows coordinator oracle must be pinned"
        );
        assert_eq!(check(&registry, json!(sources)), None);
        let mismatch = "Windows coordinator oracle source set differs from mutation inventory";
        assert_eq!(check(&empty, json!({})).as_deref(), Some(mismatch));
        let mut extra = json!(sources);
        extra["extra.rs"] = json!(hash(b"extra"));
        assert_eq!(check(&registry, extra).as_deref(), Some(mismatch));
        for name in ["lib.rs", "main.rs"] {
            let mut stale = json!(sources);
            stale[name] = json!(hash(b"old"));
            assert_eq!(
                check(&registry, stale),
                Some(format!("stale Windows coordinator source pin: {name}"))
            );
        }
    }

    #[test]
    fn ledger_paths_require_repository_files_and_exact_or_directory_selectors() {
        let (_guard, root) = catalog::sample("ledger-roots");
        assert!(matches("src/lib.rs", "src/"));
        assert!(matches("src/lib.rs", "src/lib.rs"));
        assert!(!matches("src/lib.rs", "src"));
        assert!(!matches("src/lib.rs", "lib.rs"));
        assert!(!matches("src2/lib.rs", "src/"));
        assert_eq!(read(&root, "src/lib.rs").unwrap(), b"");
        for name in ["", "../lib.rs", "src/../Cargo.toml", "./src/lib.rs"] {
            assert_eq!(
                read(&root, name).unwrap_err().to_string(),
                "repository-relative file required"
            );
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("../Cargo.toml", root.join("src/link")).unwrap();
            assert_eq!(
                read(&root.join("src"), "link").unwrap_err().to_string(),
                "reference outside source root"
            );
        }
    }

    #[test]
    fn legacy_markdown_preserves_independent_scope_counts_without_cargo_table() {
        let report = json!({"baseline":"legacy","record_counts":{"driver":2,"runtime":3},"source_files":{
            "a.rs":{"group":"old","residual":"one","matching_historical_full_file_pins":[]},
            "b.rs":{"group":"new","residual":"two","matching_historical_full_file_pins":["ledger.md"]}
        }});
        let output = markdown(&report);
        assert!(!output.contains("Cargo target"));
        assert!(output.contains("| driver | 2 |\n| runtime | 3 |"));
        assert!(output.contains("| a.rs | old | false | one |\n| b.rs | new | true | two |"));
    }
}

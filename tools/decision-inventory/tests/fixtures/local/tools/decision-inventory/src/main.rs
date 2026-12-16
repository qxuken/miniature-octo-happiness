#[cfg(test)]
mod cli {
    use super::*;
    use std::cell::Cell;

    thread_local! { static INPUT: Cell<Vec<String>> = const { Cell::new(Vec::new()) }; }

    pub(super) fn args() -> std::vec::IntoIter<String> {
        INPUT.take().into_iter()
    }

    fn invoke(args: &[&str]) -> Result<()> {
        INPUT.set(
            std::iter::once("inventory")
                .chain(args.iter().copied())
                .map(str::to_owned)
                .collect(),
        );
        main()
    }

    #[test]
    fn arguments_require_exactly_one_complete_mode_before_writing() {
        let (_guard, root) = catalog::sample("args");
        let output = root.join("out");
        let root = root.to_str().unwrap();
        assert!(
            invoke(&[])
                .unwrap_err()
                .to_string()
                .starts_with("usage: decision-inventory ")
        );
        assert_eq!(
            invoke(&[root]).unwrap_err().to_string(),
            "output directory required"
        );
        for (flags, msg) in [
            (&["--bad"][..], "unknown or repeated option"),
            (
                &["--include-tests", "--include-tests"],
                "unknown or repeated option",
            ),
            (&["--review"], "review manifest required"),
            (&["--relocate"], "baseline inventory required"),
            (&["--relocate", "old"], "baseline manifest required"),
            (
                &["--review", "pin", "--review", "pin"],
                "unknown or repeated option",
            ),
            (
                &["--relocate", "old", "pin", "--relocate"],
                "unknown or repeated option",
            ),
            (
                &["--review", "pin", "--relocate"],
                "unknown or repeated option",
            ),
            (
                &["--relocate", "old", "pin", "--review"],
                "unknown or repeated option",
            ),
            (
                &["--include-tests", "--review", "pin"],
                "review requires the production inventory, without --include-tests",
            ),
            (
                &["--relocate", "old", "pin", "--include-tests"],
                "review requires the production inventory, without --include-tests",
            ),
        ] {
            let mut argv = vec![root, output.to_str().unwrap()];
            argv.extend_from_slice(flags);
            assert_eq!(invoke(&argv).unwrap_err().to_string(), msg, "{flags:?}");
            assert!(!output.exists());
        }
    }

    #[test]
    fn explicit_test_scope_and_parse_failures_are_visible_in_both_reports() {
        let (_guard, root) = catalog::sample("reports");
        let output = root.join("out");
        let file = root.join("src/lib.rs");
        fs::write(&file,"trait T { fn visible(){ if true{} } #[cfg(test)] fn hidden(){ if true{} } } struct S; impl S { fn normal(){ if true{} } #[cfg(test)] fn extra(){ if true{} } }").unwrap();
        fs::write(
            root.join("tests/smoke.rs"),
            "fn integration(){ if false {} }",
        )
        .unwrap();
        let args = [
            root.to_str().unwrap(),
            output.to_str().unwrap(),
            "--include-tests",
        ];
        for (n, expected) in [
            (2, vec!["normal", "visible"]),
            (
                3,
                vec!["extra", "hidden", "integration", "normal", "visible"],
            ),
        ] {
            assert!(invoke(&args[..n]).is_ok());
            let doc: Value =
                serde_json::from_slice(&fs::read(output.join("inventory.json")).unwrap()).unwrap();
            let mut owners = doc["decisions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| d["owner"].as_str().unwrap())
                .collect::<Vec<_>>();
            owners.sort();
            assert_eq!(owners, expected);
            assert_eq!(doc["include_tests"], n == 3);
            assert_eq!(doc["failures"], json!([]));
            let md = fs::read_to_string(output.join("inventory.md")).unwrap();
            assert!(md.contains(&format!("| if | {} |", expected.len())));
            assert_eq!(md.contains("| tests/smoke.rs | 1 |"), n == 3);
            assert!(md.contains(&format!("| src/lib.rs | {} |", if n == 3 { 4 } else { 2 })));
            assert!(md.contains("| witness::witness | lib | src/lib.rs |"));
        }
        fs::write(file, "fn broken(").unwrap();
        assert_eq!(
            invoke(&args[..2]).unwrap_err().to_string(),
            "source inventory incomplete; inspect failures"
        );
        let md = fs::read_to_string(output.join("inventory.md")).unwrap();
        assert!(md.contains("1 parse/resolution failures."));
        assert!(md.contains("| witness::witness | lib | src/lib.rs | 0 |"));
    }

    #[test]
    fn legacy_and_empty_scopes_keep_module_totals_and_ledger_links() {
        let mut doc =
            json!({"files":{},"decisions":[],"exclusions":[],"blind_spots":[],"failures":[]});
        for key in ["src/tree.rs", "src/engine.rs", "new.rs"] {
            let out = markdown(&doc);
            assert!(!out.contains("Cargo scope"));
            assert!(!out.contains(&format!("| {key} |")));
            doc["files"][key] = json!("digest");
            doc["decisions"]
                .as_array_mut()
                .unwrap()
                .push(json!({"location":{"file":key},"kind":key}));
        }
        let out = markdown(&doc);
        for link in ["TREE-V1", "TX-V1", "TX-V2", "PUB-V1"] {
            assert!(out.contains(&format!("[{link}](DESIGN.md#")));
        }
        assert!(out.contains("| new.rs | 1 |  |"));
    }

    #[test]
    fn mixed_cfg_predicates_preserve_unknowns_and_reject_invalid_negation() {
        for (expr, expected) in [
            ("any(not(test),windows)", Some(true)),
            ("any(test,test)", Some(false)),
            ("all(windows,not(test))", None),
            ("all(not(test),not(test))", Some(true)),
            ("not(test,unix)", None),
            ("not()", None),
            ("not(unknown)", None),
            ("all(1)", None),
            ("custom(test)", None),
        ] {
            assert_eq!(
                cfg_value(&syn::parse_str(expr).unwrap(), false),
                expected,
                "{expr}"
            );
        }
    }
}

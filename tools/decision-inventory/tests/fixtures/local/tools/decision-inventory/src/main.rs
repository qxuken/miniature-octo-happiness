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

    fn report(root: &Path, path: &str) -> Value {
        serde_json::from_slice(&fs::read(root.join(path)).unwrap()).unwrap()
    }

    #[test]
    fn review_writes_both_scopes_and_relocation_does_not_copy_controls() {
        let (_guard, dir) = catalog::sample("modes");
        let root = dir.to_str().unwrap();
        let source = "fn check(ok:bool){if ok {} }";
        fs::write(dir.join("src/lib.rs"), source).unwrap();
        fs::write(dir.join("src/main.rs"), "fn main(){if false {} }").unwrap();
        fs::write(dir.join("Cargo.toml"),"[package]\nname='witness'\nversion='0.0.0'\nedition='2024'\n[[bin]]\nname='driver'\npath='src/main.rs'\n[workspace]\n").unwrap();
        let output = |name: &str| dir.join(name).to_str().unwrap().to_owned();
        assert!(invoke(&[root, &output("base")]).is_ok());
        let base = report(&dir, "base/inventory.json");
        assert_eq!(base["decisions"].as_array().unwrap().len(), 2);
        fs::create_dir_all(dir.join("xtask/tests")).unwrap();
        let mutation = "xtask/tests/mutations.json";
        let bytes = br#"{"cases":[]}"#;
        fs::write(dir.join(mutation), bytes).unwrap();
        let mut manifest = json!({
            "schema_version":2,"baseline":"two-targets","source_files":base["files"],
            "cargo_scope":base["cargo_scope"],"targets":base["targets"],
            "reference_files":{(mutation):hash(bytes)},
            "groups":[{"name":"all","paths":["src/"],"scope":"runtime","residual":"no trials","references":[mutation]}],
            "target_records":{"witness::driver":1,"witness::witness":1},
            "target_scopes":{"witness::driver":"tooling","witness::witness":"runtime"},
            "historical_targets":["witness::driver","witness::witness"],"controls":[]
        });
        let pin = serde_json::to_vec(&manifest).unwrap();
        fs::write(dir.join("manifest.json"), &pin).unwrap();
        let review = output("review");
        assert!(invoke(&[root, &review, "--review", "manifest.json"]).is_ok());
        let r = report(&dir, "review/review.json");
        assert_eq!(r["record_counts"], json!({"tooling":1,"runtime":1}));
        assert_eq!(r["individual_gap_counts"], r["record_counts"]);
        assert_eq!(r["manifest_sha256"], hash(&pin));
        assert_eq!(r["compiler_mcdc_measured"], false);
        let md = fs::read_to_string(dir.join("review/review.md")).unwrap();
        let summary = fs::read_to_string(dir.join("review/qualification.md")).unwrap();
        for (file, target, scope) in [("lib", "witness", "runtime"), ("main", "driver", "tooling")]
        {
            assert!(md.contains(&format!(
                "| witness::{target} | {scope} | src/{file}.rs | 1 |"
            )));
            assert!(md.contains(&format!("| src/{file}.rs | all | false | no trials |")));
            assert!(md.contains(&format!("| {scope} | 1 |")));
            assert!(summary.contains(&format!("| {scope} | 1 | 1 |")));
        }
        assert!(summary.contains("| A | 1 | 1 | 0 | 0 | 1 | 0 |"));
        assert_eq!(
            report(&dir, "review/inventory.json")["reconciliation_sha256"],
            hash(&serde_json::to_vec(&r).unwrap())
        );
        let from = source.find("if").unwrap();
        manifest["controls"] = json!([{"name":"check","selector":{
            "target":"witness::witness","owner":"check","kind":"if",
            "file":"src/lib.rs","conditions":["ok"],"start_byte":from
        }}]);
        fs::write(dir.join("relocate.json"), manifest.to_string()).unwrap();
        fs::write(dir.join("src/lib.rs"), format!("\n\n{source}")).unwrap();
        let moved = output("moved");
        assert!(
            invoke(&[
                root,
                &moved,
                "--relocate",
                "base/inventory.json",
                "relocate.json"
            ])
            .is_ok()
        );
        assert!(dir.join("moved/relocations.json").is_file());
        let proposal = report(&dir, "moved/relocations.json");
        assert_eq!(
            proposal["offsets"],
            json!([{"name":"check","file":"src/lib.rs","from":from,"to":from+2}])
        );
        assert_eq!(proposal["manual"], json!([]));
        assert_eq!(proposal["baseline"], base["source_set_sha256"]);
        assert_ne!(proposal["current"], proposal["baseline"]);
        assert_eq!(
            report(&dir, "moved/inventory.json")["source_set_sha256"],
            proposal["current"]
        );
        assert!(!dir.join("moved/review.json").exists());
        assert!(!dir.join("moved/qualification.md").exists());
        let rejected = output("stale");
        assert_eq!(
            invoke(&[root, &rejected, "--review", "manifest.json"])
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("stale file pin: src/lib.rs")
        );
        assert!(!Path::new(&rejected).exists());
    }

    #[test]
    fn scanner_keeps_module_context_and_excludes_test_only_syntax() {
        let (_guard, root) = catalog::sample("scan");
        let src = root.join("src");
        fs::create_dir(src.join("branch")).unwrap();
        fs::write(
            src.join("lib.rs"),
            r#"
            mod branch;
            mod nested { fn one(){ if true {} } fn two(){ if false {} } }
            #[path="other.rs"] mod side;
            #[cfg(test)] fn excluded(){ if false {} }
            fn locals(v: Option<i32>) {
                let uninitialized: bool;
                let normal = 1;
                let Some(x) = v else {return};
                #[cfg(test)] let Some(y) = v else { return };
                match x { #[cfg(test)] h if h > 0 => (), _ => () }
            }
            "#,
        )
        .unwrap();
        fs::write(src.join("branch/mod.rs"), "mod leaf;").unwrap();
        fs::write(src.join("branch/leaf.rs"), "fn leaf(){ if true {} }").unwrap();
        fs::write(
            src.join("other.rs"),
            "#![cfg(test)] fn hidden(){ if true {} }",
        )
        .unwrap();
        let mut scan = Audit {
            root,
            ..Default::default()
        };
        scan.file(&src.join("lib.rs"), src.clone(), vec![], "unit");
        assert_eq!(scan.failures, Vec::<String>::new());
        assert!(scan.blind_spots.is_empty());
        let kinds = scan
            .decisions
            .iter()
            .map(|d| (d["owner"].as_str().unwrap(), d["kind"].as_str().unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(
            kinds,
            [
                ("leaf", "if"),
                ("one", "if"),
                ("two", "if"),
                ("locals", "let_else"),
                ("locals", "match")
            ]
        );
        assert_eq!(scan.exclusions.len(), 4);
        assert_eq!(scan.files.len(), 4);
        fs::write(src.join("lib.rs"), "fn changed() {}").unwrap();
        scan.file(&src.join("lib.rs"), src.clone(), vec![], "second");
        assert_eq!(
            scan.failures,
            ["source changed between target contexts: src/lib.rs"]
        );
    }

    #[test]
    fn scanner_preserves_errors_for_missing_ambiguous_recursive_and_external_modules() {
        let (_guard, root) = catalog::sample("boundaries");
        let src = root.join("src");
        fs::write(src.join("lib.rs"), "mod ambiguous; mod missing;").unwrap();
        fs::write(src.join("ambiguous.rs"), "").unwrap();
        fs::create_dir(src.join("ambiguous")).unwrap();
        fs::write(src.join("ambiguous/mod.rs"), "").unwrap();
        let mut scan = Audit {
            root: src.clone(),
            ..Default::default()
        };
        scan.file(&src.join("lib.rs"), src.clone(), vec![], "unit");
        assert_eq!(scan.blind_spots.len(), 2);
        assert!(
            scan.blind_spots
                .iter()
                .all(|b| b["kind"] == "unresolved_module")
        );
        scan.active.push(src.join("ambiguous.rs"));
        scan.file(&src.join("ambiguous.rs"), src.clone(), vec![], "unit");
        scan.file(&root.join("tests/smoke.rs"), src.clone(), vec![], "unit");
        scan.file(&src.join("missing.rs"), src.clone(), vec![], "unit");
        assert_eq!(scan.failures.len(), 3);
        assert!(scan.failures[0].starts_with("recursive module inclusion:"));
        assert!(scan.failures[1].starts_with("module outside source root:"));
        assert!(scan.failures[2].contains("missing.rs"));
        assert_eq!(scan.files.len(), 1);
    }
}

#[cfg(test)]
mod tests_local {
    use super::*;

    fn check_attributes(attrs: &[Attribute]) {
        assert_eq!(attrs.len(), 2);
        assert!(attrs[0].path().is_ident("doc"));
        assert!(attrs[1].path().is_ident("cfg"));
    }

    #[test]
    fn item_attributes_preserve_declaration_order_and_skip_verbatim_tokens() {
        for raw in [
            "const N: usize = 2;",
            "enum Kind { A }",
            "extern crate core;",
            "fn f() {}",
            "extern \"C\" { fn imported(); }",
            "impl Data {}",
            "declare!();",
            "mod inner {}",
            "static LIMIT: usize = 1;",
            "struct Data;",
            "trait View {}",
            "trait Shared = Send + Sync;",
            "type Alias = Data;",
            "union Storage { bits: u32 }",
            "use core::fmt;",
        ] {
            let item: Item =
                syn::parse_str(&format!("#[doc = \"name\"] #[cfg(test)] {raw}")).unwrap();
            check_attributes(item_attrs(&item));
        }
        let raw = Item::Verbatim(quote::quote!(
            #[cfg(test)]
            unknown
        ));
        assert!(item_attrs(&raw).is_empty());
    }

    #[test]
    fn expression_attributes_belong_to_the_outer_node_only() {
        let attrs = || {
            vec![
                syn::parse_quote!(#[doc = "name"]),
                syn::parse_quote!(#[cfg(test)]),
            ]
        };
        // A leading attribute on a composite expression can attach to the
        // left operand. Set it on the intended node after parsing instead.
        macro_rules! check {
            ($kind:ident, $raw:literal) => {{
                let mut expr: Expr = syn::parse_str($raw).unwrap();
                let Expr::$kind(node) = &mut expr else {
                    panic!("unexpected expression {}", $raw)
                };
                node.attrs = attrs();
                check_attributes(expr_attrs(&expr));
            }};
        }
        check!(Array, "[a, b]");
        check!(Assign, "a = b");
        check!(Async, "async { f() }");
        check!(Await, "a.await");
        check!(Binary, "a && b");
        check!(Block, "{ a }");
        check!(Break, "break");
        check!(Call, "f(a)");
        check!(Cast, "n as u8");
        check!(Closure, "|x| x");
        check!(Const, "const { 2 }");
        check!(Continue, "continue");
        check!(Field, "a.b");
        check!(ForLoop, "for x in xs {}");
        let group = Expr::Group(syn::ExprGroup {
            attrs: attrs(),
            group_token: Default::default(),
            expr: Box::new(syn::parse_quote!(x)),
        });
        check_attributes(expr_attrs(&group));
        check!(If, "if a {}");
        check!(Index, "xs[0]");
        check!(Infer, "_");
        check!(Let, "let Some(x) = a");
        check!(Lit, "1");
        check!(Loop, "loop {}");
        check!(Macro, "f!()");
        check!(Match, "match a { _ => b }");
        check!(MethodCall, "a.f()");
        check!(Paren, "(a)");
        check!(Path, "a");
        check!(Range, "a..b");
        check!(RawAddr, "&raw const a");
        check!(Reference, "&a");
        check!(Repeat, "[a; 2]");
        check!(Return, "return a");
        check!(Struct, "Data { a }");
        check!(Try, "a?");
        check!(TryBlock, "try { f()? }");
        check!(Tuple, "(a, b)");
        check!(Unary, "!a");
        check!(Unsafe, "unsafe { f() }");
        check!(While, "while a {}");
        check!(Yield, "yield a");
        let raw = Expr::Verbatim(quote::quote!(
            #[cfg(test)]
            unknown
        ));
        assert!(expr_attrs(&raw).is_empty());
    }

    #[test]
    fn scanner_classifies_nested_decisions_without_treating_paths_as_blind_spots() {
        let source = r#"{
            if let Some(x) = input { while x && ready {} }
            for value in items { match value { _ => send(value)? } }
        }"#;
        let mut audit = Audit {
            root: "fixture".into(),
            ..Default::default()
        };
        let mut scanner = Scanner {
            audit: &mut audit,
            source,
            path: Path::new("fixture/src/lib.rs"),
            module_dir: "fixture/src".into(),
            cfg: vec![],
            target: "fixture",
            owner: vec!["dispatch".into()],
        };
        let expr: Expr = syn::parse_str(source).unwrap();
        scanner.visit_expr(&expr);
        scanner.visit_expr(&Expr::Verbatim(expr.to_token_stream()));
        let kinds: Vec<_> = audit
            .decisions
            .iter()
            .map(|d| d["kind"].as_str().unwrap())
            .collect();
        assert_eq!(
            kinds,
            [
                "if",
                "pattern_test",
                "while",
                "short_circuit_and",
                "for_iteration",
                "match",
                "try_propagation"
            ]
        );
        assert_eq!(audit.blind_spots.len(), 1);
        assert_eq!(audit.blind_spots[0]["kind"], "verbatim_expression");
    }

    #[test]
    fn scanner_does_not_reuse_a_previous_formula_for_a_missing_condition() {
        // Exercise the scanner's optional input directly. Current parser
        // call sites supply expressions, even for non-boolean decisions.
        let root = Path::new("fixture");
        let mut audit = Audit {
            root: root.to_owned(),
            ..Default::default()
        };
        let mut scanner = Scanner {
            audit: &mut audit,
            source: "a && b",
            path: Path::new("fixture/src/lib.rs"),
            module_dir: root.join("src"),
            cfg: vec![],
            target: "fixture",
            owner: vec!["predicate".into()],
        };
        let expr: Expr = syn::parse_str(scanner.source).unwrap();
        scanner.decision("if", expr.span(), Some(&expr), vec![]);
        scanner.decision("match", expr.span(), None, vec![]);
        scanner.visit_expr(&Expr::Verbatim(expr.to_token_stream()));
        assert_eq!(audit.decisions.len(), 2);
        assert_eq!(audit.decisions[0]["boolean_postfix"], "xx&");
        assert_eq!(audit.decisions[0]["conditions"][0]["source"], "a");
        assert_eq!(audit.decisions[0]["conditions"][1]["source"], "b");
        assert_eq!(audit.decisions[1]["boolean_postfix"], "");
        assert_eq!(audit.decisions[1]["conditions"], json!([]));
        assert_eq!(audit.blind_spots[0]["kind"], "verbatim_expression");
    }

    #[test]
    fn ledger_routes_each_module_to_its_exact_review_series() {
        for (file, labels) in [
            ("engine.rs", "tx/v1 tx/v2 pub/v1"),
            (
                "storage/codec.rs",
                "rec/v1 rec/v3 rec/v4 rec/v5 rec/v6 rec/v7",
            ),
            ("memory.rs", "mem/v1 mem/v2 mem/v3"),
            ("ffi.rs", "ffi/v1 ffi/v2"),
            ("tree.rs", "tree/v1"),
            ("value.rs", "val/v1"),
            ("storage/mod.rs", "io/v1 pub/v1 rec/v2"),
            ("storage/simulator.rs", "sim/v1"),
            ("storage/replacement.rs", "replace/v1"),
            ("replication/follower.rs", "fol/v1 fol/v2 fol/v3"),
            ("replication/mod.rs", "pri/v1 pri/v2"),
            ("mod.rs", ""),
        ] {
            let ids = ledger(&format!("src/{file}"))
                .into_iter()
                .map(|link| link.split('-').take(2).collect::<Vec<_>>().join("/"))
                .collect::<Vec<_>>();
            assert_eq!(ids.join(" "), labels, "{file}");
        }
    }

    #[test]
    fn markdown_counts_all_kinds_and_each_target_independently() {
        let report = json!({"source_set_sha256":"test","files":{"a.rs":"first","b.rs":"second"},
            "targets":[{"entry":"a.rs","target":"a","kinds":["bin"]},{"entry":"b.rs","target":"b","kinds":["lib"]}],
            "decisions":[{"kind":"if","target":"a","location":{"file":"a.rs"}},
                {"kind":"match","target":"b","location":{"file":"b.rs"}},
                {"kind":"if","target":"b","location":{"file":"b.rs"}}],
            "exclusions":[],"blind_spots":[],"failures":[]});
        let out = markdown(&report);
        for expected in [
            "| if | 2 |",
            "| match | 1 |",
            "| a | bin | a.rs | 1 |",
            "| b | lib | b.rs | 2 |",
        ] {
            assert!(out.lines().any(|line| line == expected), "{expected}");
        }
    }

    #[test]
    fn cfg_and_derive_attributes_do_not_leak_into_the_next_expression() {
        let (_guard, root) = catalog::sample("cfg-context");
        let file = root.join("src/lib.rs");
        fs::write(
            &file,
            r#"
            #[derive(Debug)]
            #[cfg_attr(windows,derive(Copy))]
            struct Event;
            #[test]
            fn marked(){ if true {} }
            fn scan(a:bool,b:bool) {
                #[cfg(test)]
                if a { if false {} }
                if a && b {}
                if a || b {}
                let z = 1 + 2;
            }
        "#,
        )
        .unwrap();
        for include_tests in [false, true] {
            let mut audit = Audit {
                root: root.clone(),
                include_tests,
                ..Default::default()
            };
            audit.file(&file, root.join("src"), vec![], "unit");
            assert!(audit.failures.is_empty());
            assert_eq!(audit.blind_spots.len(), 2);
            assert_eq!(audit.blind_spots[0]["kind"], "unexpanded_derive");
            assert_eq!(audit.blind_spots[1]["kind"], "conditional_attribute");
            assert_eq!(audit.exclusions.len(), if include_tests { 0 } else { 2 });
            assert_eq!(audit.decisions.len(), if include_tests { 7 } else { 4 });
            let tail = &audit.decisions[audit.decisions.len() - 4..];
            for (row, kind) in
                tail.iter()
                    .zip(["if", "short_circuit_and", "if", "short_circuit_or"])
            {
                assert_eq!(row["cfg"], json!([]));
                assert_eq!(row["kind"], kind);
                assert_eq!(row["owner"], "scan");
            }
        }
    }
    #[test]
    fn non_string_paths_fall_back_to_the_module_name_and_invalid_utf8_is_reported() {
        let (_guard, root) = catalog::sample("non-string-path");
        let src = root.join("src");
        let file = src.join("lib.rs");
        fs::write(
            &file,
            r#"
            #[path] mod unit;
            #[path = alternate] mod symbol;
            #[path = 17] mod number;
            #[path = "other.rs"] mod explicit;
        "#,
        )
        .unwrap();
        for name in ["unit", "symbol", "number", "other"] {
            fs::write(
                src.join(format!("{name}.rs")),
                format!("fn {name}() {{ if true {{}} }}"),
            )
            .unwrap();
        }
        let mut audit = Audit {
            root,
            ..Default::default()
        };
        audit.file(&file, src.clone(), vec![], "unit");
        assert!(audit.failures.is_empty());
        assert!(audit.blind_spots.is_empty());
        assert_eq!(
            audit
                .decisions
                .iter()
                .map(|d| d["owner"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["unit", "symbol", "number", "other"]
        );
        fs::write(src.join("bad.rs"), [0xff]).unwrap();
        audit.file(&src.join("bad.rs"), src, vec![], "unit");
        assert_eq!(audit.failures.len(), 1);
        assert_eq!(audit.files.len(), 5);
    }

    type Args = Punctuated<Meta, Token![,]>;

    // The acceptance mutant reuses this test's previous valid parse on
    // a real parser error. Never invent an AST or share one across threads.
    pub(crate) fn previous_args(
        activate: impl FnOnce() -> bool,
        value: Option<Args>,
    ) -> Option<Args> {
        thread_local! {
            static LAST: std::cell::Cell<Option<Args>> = const { std::cell::Cell::new(None) };
        }
        if let Some(args) = &value {
            LAST.set(Some(args.clone()));
        } else if let Some(previous) = LAST.take()
            && activate()
        {
            return Some(previous);
        }
        value
    }

    #[test]
    fn a_malformed_cfg_list_cannot_reuse_prior_arguments() {
        // Both inputs are Meta lists. Only the first has valid Meta arguments.
        let valid = syn::parse_str("all(test)").unwrap();
        let malformed = syn::parse_str("all(1)").unwrap();
        assert_eq!(cfg_value(&valid, false), Some(false));
        assert_eq!(cfg_value(&malformed, false), None);
    }

    #[test]
    fn stale_cfg_parse_requires_an_unused_success_and_a_real_error() {
        assert!(previous_args(|| unreachable!(), None).is_none());
        let valid = || {
            let mut args = Args::new();
            args.push(syn::parse_str("test").unwrap());
            args
        };
        assert_eq!(
            previous_args(|| unreachable!(), Some(valid()))
                .unwrap()
                .len(),
            1
        );
        assert!(previous_args(|| false, None).is_none());
        assert!(previous_args(|| unreachable!(), None).is_none());
        assert!(previous_args(|| unreachable!(), Some(valid())).is_some());
        let saved = previous_args(|| true, None).unwrap();
        assert_eq!(saved.len(), 1);
        assert!(saved[0].path().is_ident("test"));
        assert!(previous_args(|| unreachable!(), None).is_none());
    }
}

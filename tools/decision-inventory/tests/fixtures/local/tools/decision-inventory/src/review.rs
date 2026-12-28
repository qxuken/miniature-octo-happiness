// Change a real scratch file after pin validation, just before the second read.
thread_local! {
    static REWRITE: std::cell::Cell<Option<std::path::PathBuf>> = const { std::cell::Cell::new(None) };
}
fn late(root: &Path, name: &str) -> Result<Vec<u8>> {
    if name == "src/main.rs"
        && let Some(path) = REWRITE.take()
    {
        assert_eq!(path, root.join(name));
        fs::write(path, "fn main() { } // changed")?;
    }
    read(root, name)
}

#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::catalog;
    // A source-derived report, with independently pinned control and ledger
    // files. Two sources, scopes and histories make dropping a second input
    // observable, including when one target has no decisions of its own.
    fn sample(root: &Path) -> (Value, Value) {
        const SOURCE: &str = r#"
fn apply(v: Option<u8>) -> Option<bool> {
    let n = v?;
    Some(match n { 0 => false, _ => true })
}
#[test] fn empty() { assert_eq!(apply(None),None); }
#[test] fn nonempty() { assert_eq!(apply(Some(1)),Some(true)); }
"#;
        fs::write(root.join("src/lib.rs"), SOURCE).unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        let mut audit = crate::Audit {
            root: root.into(),
            ..Default::default()
        };
        for (file, target) in [
            ("src/lib.rs", "witness::lib"),
            ("src/main.rs", "witness::cli"),
        ] {
            audit.file(&root.join(file), root.join("src"), vec![], target);
        }
        assert!(audit.failures.is_empty());
        assert_eq!(audit.decisions.len(), 2);
        let report = json!({
            "cargo_scope":{"mode":"root_workspace","manifests_sha256":{"Cargo.toml":hash(&fs::read(root.join("Cargo.toml")).unwrap())},"lockfiles_sha256":{"Cargo.lock":hash(&fs::read(root.join("Cargo.lock")).unwrap())},"catalog":null},
            "targets":[{"target":"witness::lib","package":"witness","name":"lib","entry":"src/lib.rs","kinds":["lib"]},{"target":"witness::cli","package":"witness","name":"cli","entry":"src/main.rs","kinds":["bin"]}],
            "files":audit.files,"source_set_sha256":hash(&serde_json::to_vec(&audit.files).unwrap()),
            "failures":[],"decisions":audit.decisions,"blind_spots":audit.blind_spots,"exclusions":audit.exclusions
        });
        fs::create_dir_all(root.join("xtask/tests")).unwrap();
        let registry = "xtask/tests/mutations.json";
        let guards=json!({"cases":[{"name":"missing","file":"src/lib.rs","target":"--lib","package":"witness","exact_test":"empty"},{"name":"value","file":"src/lib.rs","target":"--lib","package":"witness","exact_test":"nonempty"}]}).to_string();
        fs::write(root.join(registry), &guards).unwrap();
        let mut refs = json!({(registry):hash(guards.as_bytes())});
        for (file, status) in [("reviewed.md", "E"), ("pending.md", "G")] {
            let mut md = format!("| src/lib.rs | {} |\n", audit.files["src/lib.rs"]);
            for d in &audit.decisions {
                let loc = &d["location"];
                md.push_str(&format!("| {status} | witness::lib | src/lib.rs:{}:{}–{}:{} | {}..{} | {} | apply | note |\n",
                    loc["line"],loc["column"],loc["end_line"],loc["end_column"],loc["start_byte"],loc["end_byte"],d["kind"].as_str().unwrap()));
            }
            fs::write(root.join(file), &md).unwrap();
            refs[file] = json!(hash(md.as_bytes()));
        }
        let manifest = json!({
            "schema_version":2,"baseline":"local","source_files":audit.files,"reference_files":refs,
            "cargo_scope":report["cargo_scope"],"targets":report["targets"],
            "target_records":{"witness::lib":2,"witness::cli":0},
            "target_scopes":{"witness::lib":"runtime","witness::cli":"tooling"},
            "historical_targets":["witness::cli","witness::lib"],
            "groups":[
                {"name":"engine","scope":"runtime","residual":"test bodies","paths":["src/lib.rs"],"references":["reviewed.md","pending.md"],"single_source_ledgers":["reviewed.md","pending.md"]},
                {"name":"driver","scope":"tooling","residual":"zero rows","paths":["src/main.rs"],"references":[registry]}
            ],
            "controls":[
                {"name":"absence","disposition":"propagation_control","selector":{"target":"witness::lib","file":"src/lib.rs","owner":"apply","kind":"try_propagation","conditions":["v"]},"tests":[{"file":"src/lib.rs","name":"empty"}],"mutations":["missing"]},
                {"name":"dispatch","disposition":"directed_source_pair","selector":{"target":"witness::lib","file":"src/lib.rs","owner":"apply","kind":"match","conditions":["n"]},"tests":[{"file":"src/lib.rs","name":"nonempty"}],"mutations":["value"],"table":[{"conditions":[false],"outcome":false},{"conditions":[true],"outcome":true}]}
            ]
        });
        (report, manifest)
    }
    fn reject(root: &Path, r: &Value, m: &Value, msg: &str) {
        assert_eq!(
            reconcile(root, r, m)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some(msg)
        );
    }

    #[test]
    fn missing_selector_fields_do_not_match_empty_scope_labels() {
        let (_guard, root) = catalog::sample("review-scope-index");
        let (report, manifest) = sample(&root);
        // The candidate index normalizes absent and empty labels to the
        // same key. Exact selection must still distinguish them.
        for field in ["owner", "target"] {
            let (mut r, mut m) = (report.clone(), manifest.clone());
            if field == "target" {
                // Legacy inputs have no Cargo catalog to enforce target names.
                r["cargo_scope"] = Value::Null;
                m["schema_version"] = json!(1);
                m["target_records"] = json!({"":1,"witness::lib":1});
            }
            r["decisions"][0][field] = json!("");
            m["controls"][0]["selector"]
                .as_object_mut()
                .unwrap()
                .remove(field);
            reject(&root, &r, &m, "ambiguous or missing decision: absence");
        }
    }

    #[test]
    fn cached_test_names_still_require_the_expected_ignore_state_for_each_control() {
        let (_guard, root) = catalog::sample("review-test-cache");
        let (report, mut manifest) = sample(&root);
        // Both controls refer to the same source file. The second lookup
        // must check the named test against its own declared ignore state.
        manifest["controls"][1]["tests"][0]["ignored"] = json!(true);
        reject(
            &root,
            &report,
            &manifest,
            "missing/ambiguous #[test] for dispatch",
        );
    }

    #[test]
    fn arm_controls_require_two_distinct_mutations_and_exact_labels() {
        let (_guard, root) = catalog::sample("arm-pins");
        let (report, mut manifest) = sample(&root);
        let control = &mut manifest["controls"][1];
        control["disposition"] = json!("match_arm_control");
        control["arms"] = report["decisions"][1]["alternatives"].clone();
        control["mutations"] = json!(["missing", "value"]);
        control["tests"] = json!([
            {"file":"src/lib.rs","name":"empty"},
            {"file":"src/lib.rs","name":"nonempty"}
        ]);
        assert!(reconcile(&root, &report, &manifest).is_ok());
        manifest["controls"][1]["mutations"] = json!(["value", "value"]);
        reject(
            &root,
            &report,
            &manifest,
            "one distinct mutation required for each arm",
        );
        manifest["controls"][1]["arms"][1] = json!("unknown");
        reject(
            &root,
            &report,
            &manifest,
            "arm labels must match all source alternatives in order",
        );
    }

    #[test]
    fn a_zero_decision_source_still_requires_an_exact_digest() {
        let (_guard, root) = catalog::sample("stale-cli");
        let (report, manifest) = sample(&root);
        assert!(reconcile(&root, &report, &manifest).is_ok());
        REWRITE.set(Some(root.join("src/main.rs")));
        reject(&root, &report, &manifest, "source changed during review");
        assert_eq!(REWRITE.take(), None);
    }

    #[test]
    fn all_operand_pins_and_secondary_references_are_independently_checked() {
        let (_guard, root) = catalog::sample("review-compound");
        let (mut report, mut manifest) = sample(&root);
        let path = "src/main.rs";
        let text = "fn run(a:bool,b:bool){ if a && b {} }";
        fs::write(root.join(path), text).unwrap();
        let mut audit = crate::Audit {
            root: root.clone(),
            ..Default::default()
        };
        audit.file(&root.join(path), root.join("src"), vec![], "witness::cli");
        assert!(audit.failures.is_empty());
        assert_eq!(audit.decisions.len(), 2);
        let selected = audit
            .decisions
            .iter()
            .position(|d| d["kind"] == "if")
            .unwrap();
        report["decisions"]
            .as_array_mut()
            .unwrap()
            .extend(audit.decisions);
        report["files"][path] = json!(hash(text.as_bytes()));
        report["source_set_sha256"] = json!(hash(&serde_json::to_vec(&report["files"]).unwrap()));
        manifest["source_files"] = report["files"].clone();
        manifest["target_records"]["witness::cli"] = json!(2);
        assert!(reconcile(&root, &report, &manifest).is_ok());
        for i in [1, 0] {
            let mut invalid = report.clone();
            invalid["decisions"][2 + selected]["conditions"][i]["sha256"] = json!("changed");
            reject(
                &root,
                &invalid,
                &manifest,
                "source range text/hash mismatch",
            );
        }
        // A non-markdown reference has no fallback ledger parsing. Its
        // absence must be caught even if all other references resolve.
        manifest["groups"][0]
            .as_object_mut()
            .unwrap()
            .remove("single_source_ledgers");
        manifest["groups"][0]["references"][1] = json!("unlisted.txt");
        reject(
            &root,
            &report,
            &manifest,
            "unpinned reference: unlisted.txt",
        );
    }

    #[test]
    fn control_selection_pins_optional_offsets_and_exact_operands() {
        let (_guard, root) = catalog::sample("review-selector");
        let (r, mut m) = sample(&root);
        let byte = r["decisions"][0]["location"]["start_byte"]
            .as_u64()
            .unwrap();
        m["controls"][0]["selector"]["start_byte"] = json!(byte);
        assert!(reconcile(&root, &r, &m).is_ok());
        for (key, bad) in [
            ("start_byte", json!(byte + 1)),
            ("conditions", json!(["n"])),
            ("target", json!("witness::cli")),
            ("file", json!("src/main.rs")),
            ("owner", json!("another")),
            ("kind", json!("match")),
        ] {
            let mut edited = m.clone();
            edited["controls"][0]["selector"][key] = bad;
            reject(&root, &r, &edited, "ambiguous or missing decision: absence");
        }
        m["controls"][0]["selector"]["start_byte"] = json!("0");
        reject(&root, &r, &m, "invalid control start byte");
    }

    #[test]
    fn ambiguous_rows_disqualify_only_the_affected_reference() {
        let (_guard, root) = catalog::sample("multiple-lines");
        let (report, mut manifest) = sample(&root);
        let path = root.join("reviewed.md");
        let ledger = fs::read_to_string(&path).unwrap();
        let extra = ledger.lines().nth(1).unwrap().replace("| E |", "| G |");
        let updated = format!("{ledger}{extra}\n");
        fs::write(path, &updated).unwrap();
        manifest["reference_files"]["reviewed.md"] = json!(hash(updated.as_bytes()));
        let result = reconcile(&root, &report, &manifest).unwrap();
        let rows = &result["records"][0]["historical_rows"];
        assert_eq!(rows.as_array().unwrap().len(), 1);
        assert_eq!(rows[0]["status"], "G");
        assert_eq!(rows[0]["reference"], "pending.md");
        assert_eq!(rows[0]["ledger_line"], 2);
        assert_eq!(
            result["records"][1]["historical_rows"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(result["historical_status_counts"], json!({"E":1,"G":2}));
    }

    #[test]
    fn root_workspace_preserves_both_source_histories_and_named_controls() {
        let (_guard, root) = catalog::sample("review-witness");
        let (report, mut m) = sample(&root);
        let result = reconcile(&root, &report, &m);
        assert!(result.is_ok(), "{result:?}");
        let result = result.unwrap();
        assert_eq!(result["historical_status_counts"], json!({"G":2,"E":2}));
        assert_eq!(result["historical_targets"], m["historical_targets"]);
        assert_eq!(result["target_record_counts"], m["target_records"]);
        assert_eq!(result["source_files"]["src/main.rs"]["group"], "driver");
        assert_eq!(result["individual_gap_counts"], json!({}));
        assert_eq!(result["exclusions"].as_array().unwrap().len(), 2);
        for (i, name) in [(0, "absence"), (1, "dispatch")] {
            let r = &result["records"][i];
            assert_eq!(r["disposition"], "named_source_control");
            assert_eq!(r["controls"], json!([name]));
            assert_eq!(r["historical_rows"][0]["reference"], "reviewed.md");
            assert_eq!(r["historical_rows"][1]["reference"], "pending.md");
            assert_eq!(r["historical_rows"][1]["ledger_line"], i + 2);
        }
        m["controls"] = json!([]);
        let history = reconcile(&root, &report, &m);
        assert!(history.is_ok());
        assert!(
            history.unwrap()["records"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["disposition"] == "historical_scoped_disposition")
        );
    }
    #[test]
    fn missing_or_duplicate_target_and_group_inputs_are_rejected() {
        let (_guard, root) = catalog::sample("review-scope");
        let (report, manifest) = sample(&root);
        for (path, value, msg) in [
            (
                "/cargo_scope",
                Value::Null,
                "Cargo input scope differs from reviewed catalog",
            ),
            (
                "/targets",
                json!([]),
                "Cargo target catalog differs from reviewed catalog",
            ),
            (
                "/exclusions/1/target",
                json!("outside"),
                "source boundary outside target catalog",
            ),
            (
                "/exclusions/1/location/source",
                json!("changed"),
                "source range text/hash mismatch",
            ),
        ] {
            let mut r = report.clone();
            *r.pointer_mut(path).unwrap() = value;
            reject(&root, &r, &manifest, msg);
        }
        for (path, value, msg) in [
            (
                "/cargo_scope/mode",
                json!("different"),
                "Cargo input scope differs from reviewed catalog",
            ),
            (
                "/historical_targets/1",
                json!("witness::cli"),
                "duplicate or unknown historical target",
            ),
            ("/groups/0/name", json!(""), "duplicate/empty review group"),
            (
                "/groups/1/name",
                json!("engine"),
                "duplicate/empty review group",
            ),
            (
                "/groups/0/paths",
                json!(["src/"]),
                "single-source ledger requires one explicit source",
            ),
            (
                "/groups/0/single_source_ledgers/1",
                json!("absent.md"),
                "single-source ledger must be a pinned group reference",
            ),
            (
                "/groups/0/single_source_ledgers/0",
                json!("absent.md"),
                "single-source ledger must be a pinned group reference",
            ),
            (
                "/controls/1/disposition",
                json!("propagation_control"),
                "propagation control must select a residual",
            ),
            (
                "/controls/1/disposition",
                json!("unknown"),
                "unknown control disposition",
            ),
        ] {
            let mut m = manifest.clone();
            *m.pointer_mut(path).unwrap() = value;
            reject(&root, &report, &m, msg);
        }
    }
    #[test]
    fn every_group_reference_and_boundary_record_needs_its_own_pin() {
        let (_guard, root) = catalog::sample("review-second");
        let (report, mut manifest) = sample(&root);
        manifest["groups"][0]
            .as_object_mut()
            .unwrap()
            .remove("single_source_ledgers");
        for i in [0, 1] {
            let mut m = manifest.clone();
            m["groups"][0]["references"][i] = json!("unlisted.md");
            reject(&root, &report, &m, "unpinned reference: unlisted.md");
            let mut r = report.clone();
            r["exclusions"][i]["target"] = json!("foreign");
            reject(
                &root,
                &r,
                &manifest,
                "source boundary outside target catalog",
            );
        }
        let mut legacy = manifest.clone();
        legacy["schema_version"] = json!(1);
        legacy["target_records"] = json!({"witness::lib": 2});
        let mut old = report.clone();
        old["cargo_scope"] = Value::Null;
        assert!(reconcile(&root, &old, &legacy).is_ok());
        old["exclusions"][1]["location"]["sha256"] = json!("altered");
        reject(&root, &old, &legacy, "source range text/hash mismatch");
    }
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

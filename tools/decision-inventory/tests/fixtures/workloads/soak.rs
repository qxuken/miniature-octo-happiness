#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn offline_archived_driver_requires_matching_pinned_nested_history() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "soak-receipt")?;
        let root = tmp.path();
        let context = setup(
            root,
            r#"
if test "$1" = -V;then echo cargo-fixture;exit 0;fi
test "$1" = build
while test "$1" != --target-dir;do shift;done
mkdir -p "$2/release"
cp "$FIXTURES/driver" "$2/release/weekend-native-soak"
"#,
        );
        for name in ["Cargo.toml", "Cargo.lock", "src/main.rs"] {
            let input = root.join(HARNESS).join(name);
            fs::create_dir_all(input.parent().unwrap())?;
            fs::write(input, name)?;
        }
        script(
            &root.join("transcripts/driver"),
            r#"
test "$2" = 1
test "$3" = 2
test "$4" = 2
test "$5" = --nested
cat "$FIXTURES/records"
"#,
        );
        let mut rows = String::new();
        for n in 1..=2 {
            let row = json!({"round":n,"revision":2+65*n,"retained":n,"reads":n*2,"elapsed_ms":0,
                "records":8,"nested_bytes":128,"live_bytes":100,"peak_bytes":200,
                "append_bytes":16384,"compacted_bytes":8192,
                "timing_ns":{"round":1000,"concurrent":50,"compact":25,"reopen":30,"backup":10,"restore":10}});
            rows.push_str(&format!("{row}\n"));
        }
        let last = json!({"complete":true,"rounds":2,"elapsed_ms":0,"reads":4,"records":8,"nested_bytes":128});
        fs::write(root.join("transcripts/records"), format!("{rows}{last}\n"))?;
        let output = root.join("output");
        let outcome = run(
            &context,
            Options {
                revision: "HEAD".into(),
                output: output.clone(),
                seconds: 1,
                rounds: 2,
                pairs_per_writer: 2,
                nested: true,
            },
        );
        assert!(outcome.is_ok(), "{outcome:#?}");
        let pin = sha(&output.join("evidence.json"))?;
        let proof = replay(&output, Some(&pin));
        assert!(proof.is_ok(), "{proof:?}");
        let (summary, report) = proof?;
        assert_eq!(summary["last_record"], last);
        assert_eq!(report["driver_overlay"].as_object().unwrap().len(), 3);
        assert_eq!(report["engine_revision"], summary["engine_revision"]);
        assert_eq!(report["binary_sha256"], sha(&output.join(BINARY))?);
        assert_eq!(
            replay(&output, Some("changed")).unwrap_err().to_string(),
            "soak evidence pin mismatch"
        );
        fs::write(output.join("rounds.jsonl"), rows)?;
        assert_eq!(
            replay(&output, Some(&pin)).unwrap_err().to_string(),
            "soak artifacts differ from manifest"
        );
        Ok(())
    }
}

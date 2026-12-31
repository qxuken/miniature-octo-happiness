#[cfg(all(test, unix))]
pub(crate) mod tests_local {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn refusal_record_is_exclusive_to_the_ninth_full_nested_round() {
        check_refusals(&[(false, 256, None), (true, 255, None), (true, 256, Some(9))]);
    }

    #[test]
    fn refusal_at_full_width_is_required_exactly_once() {
        check_refusals(&[(true, 256, Some(9))]);
    }

    fn check_refusals(cases: &[(bool, u64, Option<u64>)]) {
        for &(nested, pairs, expected_round) in cases {
            let profile = Some(Workload {
                pairs,
                nested,
                refusal_bytes: 4_325_376,
            });
            let check = |refused: Option<u64>| {
                let mut log = String::new();
                for n in 1..=11u64 {
                    let mut row = if n == 11 {
                        json!({"complete":true,"rounds":10,"reads":10,"elapsed_ms":0})
                    } else {
                        json!({"round":n,"revision":2+65*n+n.saturating_sub(8),"retained":n.min(8),
                            "reads":n,"elapsed_ms":0,"live_bytes":100,"peak_bytes":200,"append_bytes":16384,"compacted_bytes":8192,
                            "timing_ns":{"round":1000,"concurrent":50,"compact":25,"reopen":30,"backup":10,"restore":10}})
                    };
                    row["records"] = json!(4 * pairs);
                    if nested {
                        row["nested_bytes"] = json!(128);
                    }
                    if Some(n) == refused {
                        row["refused_compaction_bytes"] = json!(4_325_376);
                    }
                    log.push_str(&format!("{row}\n"));
                }
                summary(log.as_bytes(), 10, profile)
            };
            for refused in [None, Some(8), Some(9), Some(10)] {
                let result = check(refused);
                let error = (refused != expected_round)
                    .then_some("soak compaction refusal differs from workload");
                assert_eq!(result.err().map(|e| e.to_string()).as_deref(), error);
            }
        }
    }

    // A separate fixture keeps the pinned success as the first call
    // in the archived driver, including its CString conversion.
    #[test]
    fn block_size_requires_an_existing_output() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "soak-absent")?;
        assert!(block_size(&tmp.path().join("absent")).is_err());
        Ok(())
    }

    pub(crate) fn archived_driver(
        root: &Path,
        output: &Path,
        clean: bool,
    ) -> Result<(String, Value)> {
        let mut context = setup(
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
        if clean {
            // Complete the disposable Git workspace before recording a clean
            // candidate. The stand-in tools and output are outside its inputs.
            context.status(&cmd(["git", "read-tree", "HEAD"]))?;
            context.status(&cmd(["git", "checkout-index", "--all"]))?;
            let manifest = root.join("Cargo.toml");
            fs::write(
                &manifest,
                fs::read_to_string(&manifest)?.replacen(
                    "[package]",
                    "[package]\nrust-version=\"1.100\"",
                    1,
                ),
            )?;
            fs::create_dir_all(root.join(".git/info"))?;
            fs::write(root.join(".git/info/exclude"), "transcripts/\n")?;
            context.status(&cmd(["git", "add", "Cargo.toml", HARNESS]))?;
            context.status(&cmd([
                "git",
                "-c",
                "user.email=fixture@localhost",
                "-c",
                "user.name=Fixture",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "soak candidate",
            ]))?;
        }
        let outcome = run(
            &context,
            Options {
                revision: "HEAD".into(),
                output: output.to_owned(),
                seconds: 1,
                rounds: 2,
                pairs_per_writer: 2,
                nested: true,
            },
        );
        assert!(outcome.is_ok(), "{outcome:#?}");
        Ok((rows, last))
    }

    #[test]
    fn offline_archived_driver_requires_matching_pinned_nested_history() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "soak-receipt")?;
        let root = tmp.path();
        let output = root.join("output");
        let (rows, last) = archived_driver(root, &output, false)?;
        let pin = sha(&output.join("evidence.json"))?;
        let proof = replay(&output, Some(&pin));
        assert!(proof.is_ok(), "{proof:?}");
        let (summary, report) = proof?;
        assert_eq!(
            replay(&output, None).ok(),
            Some((summary.clone(), report.clone()))
        );
        assert_eq!(summary["last_record"], last);
        assert_eq!(report["driver_overlay"].as_object().unwrap().len(), 3);
        assert_eq!(report["engine_revision"], summary["engine_revision"]);
        assert_eq!(report["binary_sha256"], sha(&output.join(BINARY))?);
        assert_eq!(
            replay(&output, Some("changed"))
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("soak evidence pin mismatch")
        );
        // Even a symlink to identical private bytes must fail before hashing.
        let release = output.join("build/release");
        let moved = output.join("build/saved");
        fs::rename(&release, &moved)?;
        std::os::unix::fs::symlink("saved", &release)?;
        assert_eq!(
            replay(&output, Some(&pin))
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("soak executable directory must be regular")
        );
        fs::remove_file(&release)?;
        fs::rename(moved, release)?;
        // A new outer digest cannot excuse a stale second stream.
        let mut stale = report;
        stale["logs_sha256"]["stderr.log"] = json!("0".repeat(64));
        let manifest = output.join("evidence.json");
        let original = fs::read(&manifest)?;
        fs::write(&manifest, stale.to_string())?;
        assert_eq!(
            replay(&output, Some(&sha(&manifest)?))
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("soak log differs from receipt: stderr.log")
        );
        fs::write(manifest, original)?;
        fs::write(output.join("rounds.jsonl"), rows)?;
        assert_eq!(
            replay(&output, Some(&pin)).unwrap_err().to_string(),
            "soak artifacts differ from manifest"
        );
        Ok(())
    }
}

#[cfg(unix)]
#[test]
fn only_an_existing_path_supplies_a_positive_block_size() {
    let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "allocation-size").unwrap();
    assert!(block_size(&tmp.path().join("absent")).is_err());
    assert!(block_size(tmp.path()).is_ok_and(|size| size > 0));
}

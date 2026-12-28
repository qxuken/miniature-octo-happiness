#[cfg(all(test, unix))]
pub(crate) mod tests_workloads {
    use super::*;
    #[test]
    fn retained_history_size_supersedes_the_memory_sample() -> anyhow::Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "benchmark-last")?;
        let history = tmp.path().join("history.db");
        let rows: Vec<_> = BASE
            .iter()
            .map(|&(name, operations, _)| Row {
                name: name.into(),
                operations,
                elapsed: 1,
                bytes: match name {
                    "codec_memory_image" => 8,
                    "file_retained_history_image" => 12,
                    _ => 0,
                },
            })
            .collect();
        fs::write(&history, [0; 12])?;
        assert!(workload(&rows, false, tmp.path(), 1.0).is_ok());
        fs::write(&history, [0; 8])?;
        assert_eq!(
            workload(&rows, false, tmp.path(), 1.0)
                .unwrap_err()
                .to_string(),
            "benchmark final history image size mismatch"
        );
        Ok(())
    }

    // Alternate two distinct timings, so dropping either run also changes
    // the expected median. Keep the transcript, digest and image independent
    // of parse(), workload() and summarize().
    pub(crate) fn compact_receipt(
        root: &Path,
        tree: &Path,
        revision: &str,
    ) -> anyhow::Result<Value> {
        fs::create_dir_all(root)?;
        let files = json!(snapshot(tree)?);
        let mut raw = [format!("{HEADER}\n"), format!("{HEADER}\n")];
        let mut summary = SUMMARY.to_owned();
        for (idx, &(name, count, image)) in BASE.iter().chain(COMPACT).enumerate() {
            let bytes = if image { idx + 1 } else { 0 };
            for (run, multiplier) in raw.iter_mut().zip([1, 4]) {
                run.push_str(&format!("{name},{count},{},{bytes}\n", count * multiplier));
            }
            let sample = if count == 0 { "0,0,0" } else { "2.5,1.0,4.0" };
            summary.push_str(&format!("{name},{count},{sample},{bytes}\n"));
        }
        let record = |name: &str, argv: Value, text: &str, pid: u32| -> anyhow::Result<Value> {
            let process = json!({"returncode":0,"pid":pid,"elapsed_seconds":1.0,"stdout_bytes":text.len(),"stderr_bytes":0,
                "cleanup_verified":true,"timed_out":false,"stopped":false,"cancelled":false});
            fs::write(
                root.join(format!("{name}.process.json")),
                process.to_string(),
            )?;
            fs::write(root.join(format!("{name}.stdout.log")), text)?;
            fs::write(root.join(format!("{name}.stderr.log")), "")?;
            Ok(
                json!({"name":name,"argv":argv,"cwd":"/work","supervision":process,"passed":true,"exit_code":0,
                "stdout":format!("{name}.stdout.log"),"stderr":format!("{name}.stderr.log"),
                "timeout_seconds":if name=="build"{300.0}else{180.0},"maximum_bytes":67_108_864}),
            )
        };
        let mut commands = vec![
            json!({"name":"source"}),
            json!({"name":"dirty"}),
            record(
                "build",
                json!([
                    "cargo",
                    "build",
                    "--offline",
                    "--locked",
                    "--release",
                    "--bin",
                    "benchmark",
                    "--target-dir",
                    "/target"
                ]),
                "",
                1,
            )?,
        ];
        let mut hashes = vec![];
        for (seq, csv) in (1..=2).zip(raw) {
            let file = root.join(format!("run-{seq}.csv"));
            fs::write(&file, &csv)?;
            hashes.push(sha(&file)?);
            let dir = root.join(format!("files-{seq}"));
            fs::create_dir(&dir)?;
            fs::write(dir.join("history.db"), [0; 17])?;
            commands.push(record(
                &format!("sample-{seq}"),
                json!([
                    "/target/release/benchmark",
                    format!("/output/files-{seq}"),
                    "--compact"
                ]),
                &csv,
                seq + 1,
            )?);
        }
        let path = root.join("summary.csv");
        fs::write(&path, summary)?;
        let report = json!({"scope":SCOPE,"source":revision,"git_identity_available":true,"dirty":false,"cancelled":false,"passed":true,
            "source_hashes":files,"benchmark_source_sha256":files["tools/benchmark.rs"],"compact":true,"requested_runs":2,
            "summary_sha256":sha(&path)?,"raw_csv_sha256":hashes,"commands":commands});
        fs::write(root.join("evidence.json"), report.to_string())?;
        Ok(report)
    }
    #[test]
    fn compact_replay_binds_both_samples_and_the_later_history() -> anyhow::Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "compact-benchmark")?;
        let root = tmp.path();
        let tree = root.join("source");
        fs::create_dir_all(tree.join("tools"))?;
        fs::write(tree.join("Cargo.lock"), "locked")?;
        fs::write(tree.join("tools/benchmark.rs"), "benchmark")?;
        let report = compact_receipt(root, &tree, "fixture")?;
        let check = |value: &Value| {
            fs::write(root.join("evidence.json"), value.to_string()).unwrap();
            verify(root, "fixture", &tree)
        };
        assert_eq!(
            check(&report).ok().map(|r| r["runs"].clone()),
            Some(json!(2))
        );
        let build = &report["commands"][2];
        assert_eq!(successful_command(root, build, "build").ok(), Some(1.0));
        let stderr = root.join("build.stderr.log");
        fs::write(&stderr, "extra")?;
        assert_eq!(
            successful_command(root, build, "build")
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("benchmark build stderr transcript length mismatch")
        );
        fs::write(stderr, "")?;
        for (index, reason) in [
            (2, "missing benchmark build target"),
            (4, "benchmark sample 2 used different arguments"),
        ] {
            let mut modified = report.clone();
            modified["commands"][index as usize]["argv"] = json!([]);
            assert_eq!(check(&modified).unwrap_err().to_string(), reason);
        }
        fs::write(root.join("files-2/history.db"), [0; 16])?;
        assert_eq!(
            check(&report).unwrap_err().to_string(),
            "benchmark final history image size mismatch"
        );
        Ok(())
    }
    // The binary emits deterministic rows. This exercises command admission,
    // sample collection and aggregation, and makes no performance claim.
    #[test]
    fn archived_samples_bind_each_raw_stream_and_the_summary_to_the_driver() {
        verify_archived(true);
    }
    #[test]
    fn archived_uncompacted_samples_preserve_history_length_and_omit_the_flag() {
        verify_archived(false);
    }
    fn verify_archived(compact: bool) {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "sample-build").unwrap();
        let root = tmp.path();
        let (mut context, _) = crate::source_archive::tests_workloads::frozen(root);
        context
            .env
            .insert("CARGO_TARGET_DIR".into(), root.join("target").into());
        fs::create_dir(root.join("tools")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            r#"[package]
name="timings"
version="0.1.0"
publish=false
edition="2024"
[[bin]]
name="benchmark"
path="tools/benchmark.rs"
[workspace]
"#,
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version=4\n[[package]]\nname=\"timings\"\nversion=\"0.1.0\"\n",
        )
        .unwrap();
        let source = root.join("tools/benchmark.rs");
        fs::write(
            &source,
            r#"fn main(){
let input=std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
let compact=match std::env::args().nth(2).as_deref(){Some("--compact")=>true,None=>false,Some(other)=>panic!("unexpected flag {other}")};
std::fs::create_dir(&input).unwrap();
let bytes:&[u8]=if compact{b"tiny"}else{b"uncompacted!"};
std::fs::write(input.join("history.db"),bytes).unwrap();
println!("case,operations,elapsed_ns,file_bytes
memory_point_read,100000,100000,0
memory_nested_edit,10000,10000,0
memory_list_middle_pair,1000,1000,0
memory_batch16_commit,500,500,0
memory_conflict_pair,2000,2000,0
codec_memory_commit,64,64,0
codec_memory_image,0,0,8
file_fullsync_commit,64,64,0
file_fullsync_batch16_commit,64,64,0
file_retained_history_commit,128,128,0
file_head_read,10000,10000,0
file_retained_history_image,0,0,12
file_history_reopen,3,3,0");
if compact {println!("file_compaction,1,1,8
file_compacted_reopen,3,3,0
file_compacted_head_read,10000,10000,0
file_compaction_without_retention,1,1,4");}
}"#,
        )
        .unwrap();
        let output = root.join("target/results");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                runs: 2,
                compact,
            },
        );
        assert_eq!(result.as_ref().err().map(|e| format!("{e:#}")), None);
        let report = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["passed"], true);
        assert_eq!(report["raw_csv_sha256"].as_array().map(Vec::len), Some(2));
        assert_eq!(report["benchmark_source_sha256"], sha(&source).unwrap());
        assert_eq!(
            report["benchmark_binary_sha256"],
            sha(&context.target().join("release/benchmark")).unwrap()
        );
        let summary = output.join("summary.csv");
        assert_eq!(report["summary_sha256"], sha(&summary).unwrap());
        assert_eq!(
            fs::read_to_string(summary).unwrap().lines().count(),
            if compact { 18 } else { 14 }
        );
        for index in 1..=2 {
            let raw = output.join(format!("run-{index}.csv"));
            let log = output.join(format!("sample-{index}.stdout.log"));
            assert_eq!(report["raw_csv_sha256"][index - 1], sha(&raw).unwrap());
            assert_eq!(
                fs::metadata(output.join(format!("files-{index}/history.db")))
                    .unwrap()
                    .len(),
                if compact { 4 } else { 12 }
            );
            assert_eq!(fs::read(raw).unwrap(), fs::read(log).unwrap());
        }
    }
}

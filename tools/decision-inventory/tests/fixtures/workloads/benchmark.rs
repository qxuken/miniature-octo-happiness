#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    // The binary emits deterministic rows. This exercises command admission,
    // sample collection and aggregation, and makes no performance claim.
    #[test]
    fn archived_samples_bind_each_raw_stream_and_the_summary_to_the_driver() {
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
assert_eq!(std::env::args().nth(2).as_deref(),Some("--compact"));
std::fs::create_dir(&input).unwrap();
std::fs::write(input.join("history.db"),b"tiny").unwrap();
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
file_history_reopen,3,3,0
file_compaction,1,1,8
file_compacted_reopen,3,3,0
file_compacted_head_read,10000,10000,0
file_compaction_without_retention,1,1,4");
}"#,
        )
        .unwrap();
        let output = root.join("target/results");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                runs: 2,
                compact: true,
            },
        );
        assert!(result.is_ok(), "{result:?}");
        let report = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["passed"], true);
        assert_eq!(report["benchmark_source_sha256"], sha(&source).unwrap());
        assert_eq!(
            report["benchmark_binary_sha256"],
            sha(&context.target().join("release/benchmark")).unwrap()
        );
        let summary = output.join("summary.csv");
        assert_eq!(report["summary_sha256"], sha(&summary).unwrap());
        assert_eq!(fs::read_to_string(summary).unwrap().lines().count(), 18);
        for index in 1..=2 {
            let raw = output.join(format!("run-{index}.csv"));
            let log = output.join(format!("sample-{index}.stdout.log"));
            assert_eq!(report["raw_csv_sha256"][index - 1], sha(&raw).unwrap());
            assert_eq!(fs::read(raw).unwrap(), fs::read(log).unwrap());
        }
    }
}

#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};
    #[test]
    fn alternating_rounds_pin_the_runtime_and_pool_raw_timings() {
        verify_rounds(false);
    }

    #[test]
    fn offline_packed_rounds_bind_arrivals_to_all_three_images() {
        verify_rounds(true);
    }

    fn verify_rounds(paced: bool) {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "sql-pair").unwrap();
        let root = tmp.path();
        let runner = setup(
            root,
            r#"
test "$1" = build
if test "$9" = weekend-sqlite-baseline; then
    test "$7" = "$(cat "$FIXTURES/feature")"
fi
while test "$1" != --bin; do shift; done
name=$2
while test "$1" != --target-dir; do shift; done
mkdir -p "$2/release"
cp "$FIXTURES/$name" "$2/release/$name"
"#,
        );
        for file in [
            "Cargo.toml",
            "Cargo.lock",
            "src/arrivals.rs",
            "src/main.rs",
            "src/sqlite.rs",
            "src/workload.rs",
        ] {
            let f = root.join(HARNESS).join(file);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, file).unwrap();
        }
        let bin = root.join("transcripts");
        fs::write(
            bin.join("feature"),
            if paced {
                "packed-pages"
            } else {
                "weekend-engine"
            },
        )
        .unwrap();
        for name in ["ldd", "otool"] {
            script(&bin.join(name), "echo fixture-linkage");
        }
        let mut row = json!({
            "oracle_digest":14_964_336_404_429_242_912_u64, "history_count":4,
            "commit_ns":vec![1_u64;64],"transaction_ns":vec![2_u64;64],
            "pin_ns":vec![3_u64;4],"reopen_ns":vec![4_u64;32],"reopen_verify_ns":vec![5_u64;32],
            "backup_ns":6,"restore_ns":7,"compact_ns":8,
        });
        let images = if paced {
            row["write_period_us"] = json!(1000);
            row["write_arrivals_ns"] = json!(
                (0..64_u64)
                    .map(|i| {
                        // The first request runs 100 ns past the second deadline.
                        // The second starts 7 ns after it becomes available.
                        match i {
                            0 => [0, 1_000_100],
                            1 => [1_000_107, 1_000_150],
                            _ => [i * 1_000_000 + 7, i * 1_000_000 + 50],
                        }
                    })
                    .collect::<Vec<_>>()
            );
            r#"
test "$8" = 1000
mkdir "$1"
for file in main backup restored; do
    printf 'WEEKDB01\003\000\000\000' > "$1/$file.wdb"
done
"#
        } else {
            r#"test "$#" = 7"#
        };
        script(
            &bin.join("weekend-sqlite-baseline"),
            &format!("{images}\necho '{row}'"),
        );
        row["commit_ns"] = json!(vec![18; 64]);
        row["checkpoint_result"] = json!([0, 0, 0]);
        row["settings"] = json!({"journal_mode":"wal","synchronous":2,"fullfsync":1,"checkpoint_fullfsync":1,"wal_autocheckpoint":1000,"cache_size":-2000,"mmap_size":0,"busy_timeout":5000,"page_size":4096});
        row["compile_options"] = json!(["fixture"]);
        row["sqlite_source_id"] = json!("example");
        row["sqlite_version"] = json!("example-1");
        script(&bin.join("sqlite-comparator"), &format!("echo '{row}'"));
        let output = root.join("rounds");
        let opts = Options {
            commits: 64,
            keys: 32,
            batch: 4,
            payload: 256,
            retain_every: 16,
            reopens: 32,
            rounds: 2,
            packed_pages: paced,
            sample_rss: false,
            write_period_us: paced.then_some(1000),
            revision: "HEAD".into(),
            output: output.clone(),
        };
        let result = run(&runner, opts);
        assert_eq!(result.as_ref().err().map(|err| format!("{err:#}")), None);
        let report = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], true);
        assert_eq!(report["workload"]["packed_pages"], paced);
        assert_eq!(
            report["workload"]["write_period_us"],
            json!(paced.then_some(1000))
        );
        assert_eq!(report["rounds"][0]["order"], json!(["weekend", "sqlite"]));
        assert_eq!(report["rounds"][1]["order"], json!(["sqlite", "weekend"]));
        assert_eq!(report["sqlite_runtime"]["source_id"], "example");
        for (engine, ns) in [("weekend", 1), ("sqlite", 18)] {
            let arrivals = &report["summary"][engine]["write_arrivals"];
            if paced {
                assert_eq!(arrivals["queued"], 2);
                for (phase, p50) in [
                    ("queue_ns", 0),
                    ("dispatch_ns", 7),
                    ("service_ns", 43),
                    ("response_ns", 50),
                ] {
                    assert_eq!(arrivals[phase]["samples"], 128);
                    assert_eq!(arrivals[phase]["p50_ns"], p50);
                }
            } else {
                assert!(arrivals.is_null());
            }
            assert_eq!(
                report["summary"][engine]["commit_ns"],
                json!({"samples":128,"p50_ns":ns,"p95_ns":ns,"p99_ns":ns})
            );
        }
    }
}

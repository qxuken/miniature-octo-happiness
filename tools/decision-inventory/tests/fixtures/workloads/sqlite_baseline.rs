// Observe the inputs to linkage inspection and the actual final hashes.
#[cfg(all(test, unix))]
fn sqlite<'a>(binaries: &'a BTreeMap<&str, (PathBuf, String)>) -> &'a PathBuf {
    assert_eq!(
        binaries.keys().copied().collect::<Vec<_>>(),
        ["sqlite", "weekend"]
    );
    &binaries["sqlite"].0
}
#[cfg(all(test, unix))]
thread_local! {
    static DARWIN:std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(target_os = "macos")) };
    static CHECKED:std::cell::RefCell<Vec<PathBuf>>=const{std::cell::RefCell::new(Vec::new())};
}
#[cfg(all(test, unix))]
fn sum(binary: &Path) -> Result<String> {
    let hash = sha(binary)?;
    CHECKED.with_borrow_mut(|paths| paths.push(binary.to_owned()));
    Ok(hash)
}
#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};
    #[test]
    fn all_three_packed_headers_must_be_present_and_current() -> Result<()> {
        let scratch = crate::support::Scratch::new(&std::env::temp_dir(), "packed-inputs")?;
        let dir = scratch.path();
        let files = ["main.wdb", "backup.wdb", "restored.wdb"];
        for file in files {
            fs::write(dir.join(file), b"WEEKDB01\x03\0\0\0")?;
        }
        assert!(verify_packed_images(dir).is_ok());
        for file in files {
            fs::write(dir.join(file), b"WEEKDB01\x02\0\0\0")?;
            assert_eq!(
                verify_packed_images(dir).err().map(|e| e.to_string()),
                Some(format!("{file} did not preserve packed format 3"))
            );
            fs::write(dir.join(file), b"WEEKDB01\x03\0\0\0")?;
        }
        Ok(())
    }
    #[test]
    fn all_timings_are_required_and_each_sample_series_is_pooled() {
        let work = Work {
            commits: 3,
            keys: 7,
            batch: 2,
            payload: 16,
            retain_every: 2,
            reopens: 2,
        };
        let expected = work.expected();
        let row = json!({
            "oracle_digest":13_295_722_047_526_087_815_u64, "history_count":2,
            "commit_ns":[10,11,12],"transaction_ns":[20,21,22],"pin_ns":[30,31],
            "reopen_ns":[40,41],"reopen_verify_ns":[50,51],
            "backup_ns":60,"restore_ns":70,"compact_ns":80
        });
        assert!(check_round(&row, work, &expected, "weekend").is_ok());
        let pair = json!({"weekend":row,"sqlite":row});
        let pooled = summarize(&[pair.clone(), pair]).unwrap();
        for (name, low, high, count) in [
            ("commit_ns", 11, 12, 6),
            ("transaction_ns", 21, 22, 6),
            ("pin_ns", 30, 31, 4),
            ("reopen_ns", 40, 41, 4),
            ("reopen_verify_ns", 50, 51, 4),
        ] {
            for engine in ["weekend", "sqlite"] {
                assert_eq!(
                    pooled[engine][name],
                    json!({"samples":count,"p50_ns":low,"p95_ns":high,"p99_ns":high})
                );
            }
            let mut broken = row.clone();
            broken[name].as_array_mut().unwrap().pop();
            assert_eq!(
                check_round(&broken, work, &expected, "weekend")
                    .err()
                    .map(|e| e.to_string()),
                Some(format!("weekend incomplete or malformed {name}"))
            );
        }
        for name in ["backup_ns", "restore_ns", "compact_ns"] {
            let mut broken = row.clone();
            broken[name] = Value::Null;
            assert_eq!(
                check_round(&broken, work, &expected, "weekend")
                    .err()
                    .map(|e| e.to_string()),
                Some(format!("weekend missing {name}"))
            );
        }
    }
    #[test]
    fn alternating_rounds_pin_the_runtime_and_pool_raw_timings() {
        DARWIN.set(false);
        verify_rounds(false);
    }

    #[test]
    fn offline_packed_rounds_bind_arrivals_to_all_three_images() {
        DARWIN.set(true);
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
        script(&bin.join("ldd"), "test \"$#\" = 1 && echo linux-linkage");
        script(
            &bin.join("otool"),
            "test \"$#\" = 2 && test \"$1\" = -L && echo darwin-linkage",
        );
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
        assert_eq!(
            CHECKED.take(),
            ["sqlite-comparator", "weekend-sqlite-baseline"]
                .map(|name| output.join("build/release").join(name))
        );
        let report = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], true);
        let (linkage, sync) = if DARWIN.get() {
            ("darwin-linkage", "F_FULLFSYNC")
        } else {
            ("linux-linkage", "fsync")
        };
        assert_eq!(report["sqlite_linkage"], linkage);
        for round in report["rounds"].as_array().unwrap() {
            assert_eq!(round["weekend"]["settings"]["native_sync"], sync);
        }
        assert_eq!(report["harness_overlay"].as_object().unwrap().len(), 6);
        for file in [
            "Cargo.toml",
            "Cargo.lock",
            "src/main.rs",
            "src/sqlite.rs",
            "src/workload.rs",
            "src/arrivals.rs",
        ] {
            let relative = Path::new(HARNESS).join(file);
            assert_eq!(
                report["harness_overlay"][relative.to_str().unwrap()],
                sha(&root.join(relative)).unwrap()
            );
        }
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

#[cfg(test)]
pub(crate) mod tests_workloads {
    use super::*;
    #[test]
    fn resource_observer_binds_the_raw_rows_and_group_measurements() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "observer-rows").unwrap();
        let root = temp.path();
        let context = Run::new(root.into());
        // Use the provided executor seam so no external process is needed.
        let run = |label: &str, bad: bool| {
            let report = root.join(format!("{label}.json"));
            let request = Observation {
                binary: Path::new("resource"),
                data: &root.join("data"),
                report: &report,
                args: &["test".into()],
                context: &context,
                deadline: 1.,
                inspect_group: false,
            };
            observe_with(
                request,
                |req| {
                    assert_eq!(req.argv[0], "resource");
                    assert_eq!(req.argv[2], "test");
                    assert!(req.sample_rss && req.exclusive_limit);
                    let row = if bad {
                        b"{\"total\":2}\n"
                    } else {
                        b"{\"total\":1}\n"
                    };
                    fs::write(&req.stdout, row).unwrap();
                    fs::write(&req.stderr, b"").unwrap();
                    Ok(Report {
                        pid: Some(72),
                        returncode: Some(0),
                        stdout_bytes: row.len() as u64,
                        rss_samples_kib: vec![10, 20],
                        group_rss_samples: vec![
                            GroupRssSample {
                                leader_kib: 10,
                                group_kib: 10,
                                members: 1,
                            },
                            GroupRssSample {
                                leader_kib: 20,
                                group_kib: 33,
                                members: 2,
                            },
                        ],
                        cleanup_verified: true,
                        ..Default::default()
                    })
                },
                |rows| {
                    ensure!(rows == [json!({"total":1})], "unverified count");
                    Ok(())
                },
            )
        };
        let good = run("sample", false).unwrap();
        assert_eq!(good["passed"], true);
        assert_eq!(good["rows"], json!([{"total":1}]));
        assert_eq!(good["sampled_peak_rss_kib"], 20);
        assert_eq!(good["group_rss"]["sampled_peak_non_leader_kib"], 13);
        assert_eq!(good["group_rss"]["sampled_peak_kib"], 33);
        assert_eq!(good["group_rss"]["overlap_samples"], 1);
        assert!(run("sample", true).is_err());
        assert_eq!(
            delivery::read_json(&root.join("sample.json")).unwrap()["passed"],
            true
        );
        let err = run("bad", true).unwrap_err();
        assert!(err.to_string().contains("unverified count"), "{err}");
        let bad = delivery::read_json(&root.join("bad.json")).unwrap();
        assert_eq!(bad["passed"], false);
        assert_eq!(bad["failure"], "unverified count");
        assert!(bad.get("rows").is_none());
    }
    #[test]
    fn driver_overlay_tracks_each_current_input_while_pin_comes_from_the_archive() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "resource-sources").unwrap();
        let root = temp.path();
        let (run, id) = crate::source_archive::tests_workloads::frozen(root);
        let mut files = BTreeMap::new();
        for name in BASE
            .iter()
            .chain(COMPOUND)
            .map(|p| Path::new(DRIVER).join(p))
            .chain([PathBuf::from("tests/support/allocator.rs")])
        {
            let path = root.join(&name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, name.to_str().unwrap()).unwrap();
            files.insert(name, sha(&path).unwrap());
        }
        let mut campaign = Campaign::detached(&run, &root.join("out"), "resource archive").unwrap();
        let (observed, source) = archive(&mut campaign, "HEAD").unwrap();
        assert_eq!(observed, id);
        assert_eq!(campaign.evidence["engine_revision"], id);
        assert_eq!(campaign.evidence["driver_overlay"], json!(files));
        for (file, expected) in files {
            assert_eq!(sha(&source.join(&file)).unwrap(), expected);
        }
        assert_eq!(Profile::Envelope.binary(), "weekend-resource-envelope");
        assert_eq!(Profile::Compound.binary(), "weekend-compound-resource");
        fs::remove_file(root.join("tests/support/allocator.rs")).unwrap();
        let mut broken =
            Campaign::detached(&run, &root.join("incomplete"), "missing source").unwrap();
        let err = archive(&mut broken, "HEAD").unwrap_err();
        assert_eq!(
            err.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::NotFound
        );
        assert!(broken.evidence.get("driver_overlay").is_none());
    }
    // Replay the captured measurements with a tiny dependency-free Rust
    // executable. The short marker images exercise byte identity only. They
    // must be rejected by the separate near-cap image verifier.
    pub(crate) fn driver_source(source: &Path) -> Value {
        let driver = source.join(DRIVER);
        fs::create_dir_all(driver.join("src")).unwrap();
        fs::write(
            driver.join("Cargo.toml"),
            r#"[package]
name="weekend-compound-resource"
version="0.1.0"
edition="2024"
publish=false
[features]
compound=[]
[workspace]
"#,
        )
        .unwrap();
        fs::write(
            driver.join("Cargo.lock"),
            "version=4\n[[package]]\nname=\"weekend-compound-resource\"\nversion=\"0.1.0\"\n",
        )
        .unwrap();
        let corpus: Value =
            serde_json::from_str(include_str!("../tests/resource-oracles.json")).unwrap();
        for group in ["compound", "resilience"] {
            for (name, rows) in corpus[group].as_object().unwrap() {
                let output = rows
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>()
                    .join("\n");
                fs::write(driver.join(name), output).unwrap();
            }
        }
        fs::write(driver.join("src/main.rs"),r#"
use std::{fs,path::Path};
fn main() {
    let args:Vec<_>=std::env::args().collect();
    let dir=Path::new(&args[1]);
    fs::create_dir(dir).unwrap();
    let mode=match &args[2..] {
        []=>{
            fs::write(dir.join("source.wdb"),"seed").unwrap();
            fs::write(dir.join("backup.wdb"),"backup").unwrap();
            "native".to_owned()
        }
        [source] if Path::new(source).is_file()=> "faults".to_owned(),
        [source,label] if Path::new(source).is_file()=>{
            if label.starts_with("maintenance-") {fs::write(dir.join("control.wdb"),"backup").unwrap();}
            label.clone()
        }
        [_,label,n] if label=="resilience-recovery"=>format!("recovery-{n}"),
        _=>panic!("unexpected worker phase")
    };
    let path=Path::new(env!("CARGO_MANIFEST_DIR")).join(&mode);
    let rows=fs::read_to_string(path).unwrap();
    println!("{}",rows.replace(&"a".repeat(40),env!("WEEKEND_DB_SOURCE_ID")));
    if env!("WEEKEND_DB_SOURCE_ID").ends_with("-probe"){
        eprintln!("GROWTH_DOMAIN cap=268435456 peak=2048 used=0 grows=3 old=128 new=320");
        eprintln!("CACHE_WORK value_clones=2 data_clones=4 value_rebuild_entries=6 data_sort_entries=8 data_compares=10 value_slots_copied=12 data_positions_copied=14 data_shifted=16");
    }
    std::thread::sleep(std::time::Duration::from_millis(120));
}
"#).unwrap();
        corpus
    }

    #[test]
    fn recovery_driver_replays_all_phases_and_distinguishes_a_missing_control_image() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "resource-cases").unwrap();
        let root = tmp.path();
        let source = root.join("archive");
        let output = root.join("results");
        let corpus = driver_source(&source);
        let revision = corpus["source"].as_str().unwrap();
        let context = Run::new(root.into());
        let result = worker(
            &context,
            &source,
            &output,
            revision,
            Profile::Resilience,
            BreadthSchedule::default(),
        );
        assert!(result.is_ok(), "{result:?}");
        let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(proof["passed"], true);
        assert_eq!(proof["verified"], true);
        assert_eq!(
            proof["image_sha256"],
            sha(&output.join("native-data/source.wdb")).unwrap()
        );
        for label in RESILIENCE_PROFILES {
            assert_eq!(
                proof["resilience_runs"][label]["rows"],
                corpus["resilience"][label]
            );
        }
        let verify = || {
            check_compound_runs(
                &output,
                revision,
                Profile::Resilience,
                cfg!(target_os = "macos"),
                &proof,
            )
        };
        verify().unwrap();
        assert!(check_compound_images(&output, &proof).is_err());
        fs::remove_file(output.join("maintenance-publish-data/control.wdb")).unwrap();
        assert_eq!(
            verify().unwrap_err().to_string(),
            "unexpected maintenance artifacts"
        );
    }
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn profiles_keep_the_driver_cycles_and_pacing_mode_distinct() {
        let cases = [
            (Profile::Envelope, "envelope", None, &[][..]),
            (Profile::Compound, "compound", None, &[]),
            (
                Profile::CompoundCycles,
                "compound-cycles",
                None,
                &["cycles"],
            ),
            (
                Profile::CompoundIsolation,
                "compound-isolation",
                None,
                &["cycles", "cycles-isolated"],
            ),
            (
                Profile::CompoundBreadth,
                "compound-breadth",
                Some("breadth"),
                &[],
            ),
            (
                Profile::CompoundBreadthSustained,
                "compound-breadth-sustained",
                Some("breadth-sustained"),
                &[],
            ),
            (
                Profile::CompoundBreadthArrivals,
                "compound-breadth-arrivals",
                Some("breadth-arrivals"),
                &[],
            ),
            (Profile::Resilience, "resilience", None, &[]),
            (Profile::NamespaceFailures, "namespace-failures", None, &[]),
        ];
        for (profile, name, mode, cycles) in cases {
            assert_eq!(profile.name(), name);
            assert_eq!(profile.breadth_mode(), mode);
            assert_eq!(profile.cycles(), cycles);
        }
    }

    #[test]
    fn a_failed_worker_receipt_cannot_qualify_even_after_successful_copyback_and_cleanup() {
        copyback(Profile::CompoundBreadthArrivals, 600.);
    }

    #[test]
    fn namespace_workers_drop_capabilities() {
        copyback(Profile::NamespaceFailures, 600.);
    }

    #[test]
    fn envelope_workers_use_the_work_directory() {
        copyback(Profile::Envelope, 300.);
    }

    #[test]
    fn cycle_workers_keep_the_fifteen_minute_deadline() {
        copyback(Profile::CompoundCycles, 900.);
    }

    #[test]
    fn isolation_workers_keep_the_extended_deadline() {
        copyback(Profile::CompoundIsolation, 1400.);
    }

    #[test]
    fn resilience_workers_keep_the_twenty_minute_deadline() {
        copyback(Profile::Resilience, 1200.);
    }

    fn copyback(profile: Profile, seconds: f64) {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "resource-copyback").unwrap();
        let root = tmp.path();
        let context = setup(root, "exit 1");
        fs::create_dir_all(root.join("xtask")).unwrap();
        fs::write(root.join("xtask/main.rs"), "fixture").unwrap();
        fs::write(root.join("Cargo.lock"), "lock").unwrap();
        assert!(
            std::process::Command::new("git")
                .args(["add", "xtask", "Cargo.lock"])
                .current_dir(root)
                .env_clear()
                .envs(&context.env)
                .status()
                .unwrap()
                .success()
        );
        for name in BASE
            .iter()
            .chain(COMPOUND)
            .map(|p| Path::new(DRIVER).join(p))
            .chain([PathBuf::from("tests/support/allocator.rs")])
        {
            let dest = root.join(&name);
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            fs::write(dest, name.to_str().unwrap()).unwrap();
        }
        script(
            &root.join("transcripts/docker"),
            r#"
case $1 in
image) echo "$4" ;;
volume|ps|rm) exit 0 ;;
run) printf '%s\n' "$@" ;;
cp) mkdir "$3";echo '{"verified":false,"passed":true}' >"$3/evidence.json";;
*) exit 2 ;;
esac
"#,
        );
        let output = root.join("result");
        let paced = profile == Profile::CompoundBreadthArrivals;
        let options = Options {
            profile,
            output: output.clone(),
            revision: "HEAD".into(),
            docker_image: Some(format!("sha256:{}", "a".repeat(64))),
            arrival_period_us: paced.then_some(500),
            writer_period_us: paced.then_some(5000),
            cycles: paced.then_some(8),
            worker: None,
        };
        let result = run(&context, options);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("resource worker did not qualify")
        );
        let evidence = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(evidence["verified"], false);
        assert_eq!(evidence["docker"]["cleanup_verified"], true);
        assert!(evidence.get("worker_sha256").is_none());
        let args = fs::read_to_string(output.join("docker-run.stdout.log")).unwrap();
        let command = evidence["commands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|cmd| cmd["name"] == "docker-run")
            .unwrap();
        assert_eq!(command["timeout_seconds"].as_f64(), Some(seconds));
        assert!(args.lines().any(|line| line == profile.name()));
        assert_eq!(
            args.lines().any(|line| line == "--cap-drop=ALL"),
            profile == Profile::NamespaceFailures
        );
        let trailer = if paced {
            "/owned/result\n--arrival-period-us\n500\n--writer-period-us\n5000\n--cycles\n8\n"
        } else if profile == Profile::Envelope {
            "/work/result\n"
        } else {
            "/owned/result\n"
        };
        assert!(args.ends_with(trailer));
    }
}

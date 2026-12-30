// Supply the candidate verifier with a pinned synthetic controller and
// worker. The retained files are sparse. No resource driver runs here.
#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
pub(crate) fn envelope_receipt(dir: &Path, revision: &str, tree: &Path) -> Result<String> {
    let source = crate::support::qualification_inventory(tree, &[])?;
    let worker = dir.join("run");
    let data = worker.join("data");
    fs::create_dir_all(data.join("stack-worker"))?;
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../tests/resource-envelope-rows.json"))?;
    for (index, name) in ENVELOPE_IMAGES {
        fs::File::create(data.join(name))?.set_len(rows[index]["file_bytes"].as_u64().unwrap())?;
    }
    let mut raw = vec![];
    for row in &rows {
        serde_json::to_writer(&mut raw, row)?;
        raw.push(b'\n');
    }
    fs::write(worker.join("run.jsonl"), &raw)?;
    fs::write(worker.join("run.stderr"), [])?;
    let mut run = json!({"passed":true,"rows":rows});
    process_evidence(
        &mut run,
        &Report {
            pid: Some(22),
            elapsed_seconds: 1.,
            returncode: Some(0),
            stdout_bytes: raw.len() as u64,
            rss_samples_kib: vec![100, 400, 200],
            cleanup_verified: true,
            ..Report::default()
        },
    )?;
    write_json(&worker.join("run.json"), &run)?;
    let binary = worker.join("driver");
    fs::write(&binary, b"inert fixture")?;
    let proof = worker.join("evidence.json");
    write_json(
        &proof,
        &json!({
            "offline_fixture":true,"verified":true,"passed":true,
            "revision":revision,"profile":"envelope","source_hashes":source,
            "binary_sha256":sha(&binary)?,"run":run,
            "rustc":"host: aarch64-apple-darwin","filesystem":"APFS",
            "artifacts":inventory(&worker, &[])?,
        }),
    )?;
    let archive = dir.join("source.tar");
    fs::write(&archive, b"synthetic archive")?;
    let receipt = dir.join("evidence.json");
    write_json(
        &receipt,
        &json!({
            "offline_fixture":true,"scope":"frozen resource qualification",
            "verified":true,"passed":true,"dirty":false,"cancelled":false,
            "archive_sha256":sha(&archive)?,"engine_revision":revision,
            "worker_sha256":sha(&proof)?,"filesystem":"APFS","source_sha256":source,
        }),
    )?;
    sha(&receipt)
}

#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;

    // The recorded revision digests are the independent expectations used
    // in the breadth oracle's golden workload. No engine runs in this test.
    pub(super) fn breadth_rows() -> Vec<Value> {
        const MIB: u64 = 1 << 20;
        // Use a small copy for the controller-only transcript. Its length
        // determines the exact fit and torn-append lengths below.
        const COPY: u64 = 8192;
        const APPEND: u64 = 62_840_832;
        const FIT: u64 = COPY + (64 * MIB - APPEND);
        const BREADTH_PHASES: [&str; 24] = [
            "near_cap",
            "image_limit",
            "reopen",
            "backup",
            "restore",
            "compact",
            "overlapping_drafts",
            "concurrent_limit",
            "concurrent_retry",
            "concurrent_reopen",
            "acknowledged",
            "slot_drop",
            "witness_drop",
            "append_torn",
            "slot_before_checksum",
            "slot_through_checksum",
            "witness_before_checksum",
            "witness_through_checksum",
            "tail_before_fit",
            "tail_before_recovered",
            "tail_exact_fit",
            "tail_exact_recovered",
            "tail_limit_rejected",
            "tail_compact_retry",
        ];
        const OLD: u64 = 7_918_828_611_224_877_843;
        const FIRST: u64 = 12_349_113_872_356_617_204;
        const RETRIED: u64 = 11_331_111_483_656_711_877;
        let mut rows: Vec<_> = BREADTH_PHASES
            .iter()
            .enumerate()
            .map(|(i, phase)| {
                let (revision, digest, witness, bytes) = match i {
                    0..3 => (133, OLD, None, 63_574_016),
                    3..6 => (133, OLD, None, COPY),
                    6 => {
                        return json!({
                            "phase":phase,"digest":OLD,"drafts":3,"writes_per_draft":1024,
                            "baseline_live_bytes":79_174_728,"draft_live_bytes":79_862_856,
                        "acquire_ns":1,"reader_ns":12,"first_ns":36,"conflict_ns":21,
                        });
                    }
                    7 => (134, FIRST, None, APPEND),
                    8 | 9 => (135, RETRIED, None, 62_967_808),
                    10 | 17 | 23 => (134, FIRST, Some(true), APPEND),
                    11 | 14 => (133, OLD, Some(true), APPEND),
                    13 => (133, OLD, Some(true), COPY + 4096),
                    18 => (133, OLD, Some(true), FIT - 1),
                    20 => (133, OLD, Some(true), FIT),
                    22 => (133, OLD, Some(true), FIT + 1),
                    19 | 21 => (134, FIRST, Some(false), 64 * MIB),
                    _ => (134, FIRST, Some(false), APPEND),
                };
                json!({
                    "phase":phase,"revision":revision,"roots":64,
                    "width":4096,"depth":64,"digest":digest,"file_bytes":bytes,
                    "elapsed_ns":1,"core_peak_bytes":1,"rss_kib":1,
                    "inspected_witness":witness
                })
            })
            .collect();
        rows.push(resource_oracle::completion("breadth", "fixture"));

        rows
    }

    #[test]
    fn breadth_copies_must_match_the_backup_and_the_concurrent_reopen_size() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "breadth-copies")?;
        let output = tmp.path();
        let data = output.join("data");
        fs::create_dir(&data)?;
        fs::write(output.join("driver"), "fixture")?;
        let rows = breadth_rows();
        for (name, index) in [
            ("source", 0),
            ("backup", 3),
            ("restored", 4),
            ("compact", 5),
            ("concurrent", 9),
        ] {
            let image = fs::File::create(data.join(format!("{name}.wdb")))?;
            image.set_len(rows[index]["file_bytes"].as_u64().unwrap())?;
        }
        let mut raw = Vec::new();
        for row in &rows {
            serde_json::to_writer(&mut raw, row)?;
            raw.push(b'\n');
        }
        fs::write(output.join("run.jsonl"), &raw)?;
        fs::write(output.join("run.stderr"), [])?;
        let mut run = json!({"passed":true,"rows":rows,"owned_live_processes_absent":true});
        process_evidence(
            &mut run,
            &Report {
                pid: Some(42),
                elapsed_seconds: 1.,
                returncode: Some(0),
                stdout_bytes: raw.len() as u64,
                rss_samples_kib: vec![1, 2],
                cleanup_verified: true,
                ..Default::default()
            },
        )?;
        write_json(&output.join("run.json"), &run)?;
        let proof = json!({"verified":true,"passed":true,"revision":"fixture",
            "profile":"compound-breadth","source_hashes":{},
            "artifacts":inventory(output,&[])?,"binary_sha256":sha(&output.join("driver"))?,
            "run":run});
        let schedule = BreadthSchedule {
            reader_period_us: None,
            writer_period_us: None,
            cycles: None,
        };
        let checked = check_proof(
            output,
            &BTreeMap::new(),
            "fixture",
            Profile::CompoundBreadth,
            schedule,
            false,
            &proof,
        );
        assert!(checked.is_ok(), "{checked:?}");
        // An intact copy inventory cannot establish that the standalone
        // report and the included process receipt agree.
        let mut drift = proof.clone();
        drift["run"]["pid"] = json!(43);
        assert_eq!(
            check_proof(
                output,
                &BTreeMap::new(),
                "fixture",
                Profile::CompoundBreadth,
                schedule,
                false,
                &drift
            )
            .err()
            .map(|e| e.to_string())
            .as_deref(),
            Some("standalone report differs: run")
        );
        // Keep length equal and supply a changed second copy. Skipping the
        // second loop item would otherwise go unnoticed.
        let restored = data.join("restored.wdb");
        OpenOptions::new()
            .write(true)
            .open(&restored)?
            .write_all(&[1])?;
        let rejected = check_breadth(&run, &data, "fixture");
        assert!(
            rejected.is_err_and(|e| e.to_string()
                == "breadth copy bytes differ from report or backup: restored.wdb")
        );
        OpenOptions::new()
            .write(true)
            .open(&restored)?
            .write_all(&[0])?;
        fs::write(data.join("concurrent.wdb"), "short")?;
        assert_eq!(
            check_breadth(&run, &data, "fixture")
                .unwrap_err()
                .to_string(),
            "breadth concurrent image size differs from report"
        );
        Ok(())
    }

    #[test]
    fn existing_observation_report_is_rejected_before_dispatch() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "existing-report")?;
        let root = tmp.path();
        let context = Run::new(root.into());
        let report = root.join("run.json");
        let attempt = || {
            observe_with(
                Observation {
                    binary: Path::new("unused"),
                    data: &root.join("data"),
                    report: &report,
                    args: &[],
                    context: &context,
                    deadline: 1.,
                    inspect_group: false,
                },
                |_| anyhow::bail!("no child requested"),
                |_| anyhow::bail!("no check requested"),
            )
        };
        assert_eq!(attempt().unwrap_err().to_string(), "no child requested");
        let before = fs::read(&report)?;
        assert_eq!(
            attempt().unwrap_err().to_string(),
            "observer outputs must be new"
        );
        assert_eq!(fs::read(&report)?, before);
        Ok(())
    }

    #[test]
    fn observer_preserves_process_failure_and_distinguishes_missing_group_identity() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "resource-identity")?;
        let root = tmp.path();
        let context = Run::new(root.into());
        let _table = reply::process_fixture();
        for (label, inspect, failure, expected) in [
            ("complete", false, None, None),
            ("missing", true, None, Some("missing resource PID")),
            ("zombie", true, None, None),
            ("live", true, None, Some("owned process group still live")),
            (
                "exit",
                false,
                Some("child exit Some(2)"),
                Some("child exit Some(2)"),
            ),
        ] {
            let report = root.join(format!("{label}.json"));
            let result = observe_with(
                Observation {
                    binary: Path::new("transcript"),
                    data: &root.join(label),
                    report: &report,
                    args: &[],
                    context: &context,
                    deadline: 1.,
                    inspect_group: inspect,
                },
                |request| {
                    fs::write(&request.stdout, b"{}\n")?;
                    Ok(Report {
                        pid: match label {
                            "zombie" => Some(80_000_001),
                            "live" => Some(80_000_002),
                            _ => None,
                        },
                        returncode: Some(if failure.is_some() { 2 } else { 0 }),
                        failure: failure.map(str::to_owned),
                        stdout_bytes: 3,
                        rss_samples_kib: vec![7],
                        cleanup_verified: true,
                        ..Default::default()
                    })
                },
                |rows| {
                    assert_eq!(rows, [json!({})]);
                    Ok(())
                },
            );
            let receipt = delivery::read_json(&report)?;
            assert_eq!(result.is_ok(), expected.is_none());
            assert_eq!(receipt["passed"], expected.is_none());
            assert_eq!(receipt["failure"], json!(expected));
            if matches!(label, "zombie" | "live") {
                assert_eq!(receipt["owned_live_processes_absent"], label == "zombie");
            }
        }
        Ok(())
    }
}

// Supply the original observers and oracles with explicit tool responses.
// The worker still selects its own binary, phases and cleanup checks.
#[cfg(all(unix, test))]
mod reply {
    use super::*;
    use crate::support::Scratch;
    const MARKER: &str = "offline-resource-mode";
    // Only the transcript uses these synthetic identities. Native receipts
    // still inspect their original process table.
    thread_local! {static MOCK:std::cell::Cell<bool> = const{std::cell::Cell::new(false)};}
    pub(super) struct ProcessFixture;
    pub(super) fn process_fixture() -> ProcessFixture {
        assert!(!MOCK.replace(true));
        ProcessFixture
    }
    impl Drop for ProcessFixture {
        fn drop(&mut self) {
            MOCK.set(false);
        }
    }
    pub(super) fn process_table() -> Result<BTreeMap<i32, supervise::Identity>> {
        if !MOCK.get() {
            return supervise::process_table();
        }
        let row = |pid, group, state: &str| supervise::Identity {
            pid,
            group,
            parent: 1,
            start: "fixture".into(),
            state: state.into(),
        };
        Ok(BTreeMap::from([
            (61, row(61, 80_000_002, "S")),
            (62, row(62, 80_000_001, "Z+")),
        ]))
    }
    impl Campaign<'_> {
        pub(super) fn capture(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            expected: Option<&str>,
            timeout: f64,
        ) -> Result<String> {
            if !self.run.root.join(MARKER).is_file() {
                return self.command(args, label, expected, timeout);
            }
            self.evidence["offline_fixture"] = json!(true);
            match label {
                "rustc" => Ok("transcript".into()),
                "filesystem" => {
                    crate::expect_filesystem_args(&args, &self.output);
                    Ok("private fixture".into())
                }
                _ => anyhow::bail!("unexpected command {label}"),
            }
        }
        pub(super) fn capture_at(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            expected: Option<&str>,
            timeout: f64,
            cwd: &Path,
        ) -> Result<String> {
            if !self.run.root.join(MARKER).is_file() {
                return self.command_at(args, label, expected, timeout, cwd);
            }
            let arg = |name: &str| {
                args.windows(2)
                    .find(|w| w[0] == name)
                    .map(|w| &w[1])
                    .context("missing build argument")
            };
            match label {
                "fixture-build" => {
                    let binary = arg("--bin")?;
                    let target = Path::new(arg("--target-dir")?).join("release");
                    ensure!(
                        target == self.output.join("cargo-target/release"),
                        "wrong target"
                    );
                    ensure!(
                        args.iter().any(|x| x == "compound")
                            == (binary == "weekend-compound-resource"),
                        "wrong features"
                    );
                    fs::create_dir_all(&target)?;
                    fs::write(target.join(binary), b"inert driver")?;
                }
                "namespace-build" => {
                    let shim = self.output.join("namespace-shim");
                    for (flag, present) in [
                        ("-dynamiclib", !crate::linux_args()),
                        ("-shared", crate::linux_args()),
                        ("-fPIC", crate::linux_args()),
                        ("-ldl", crate::linux_args()),
                    ] {
                        assert_eq!(
                            args.iter().filter(|x| *x == flag).count(),
                            usize::from(present),
                            "{flag}: {args:?}"
                        );
                    }
                    ensure!(arg("-o")? == shim.as_os_str(), "wrong linker output");
                    fs::write(shim, b"inert shim")?;
                }
                _ => anyhow::bail!("unexpected build {label}"),
            }
            Ok(String::new())
        }
    }

    // Feed both complete transcripts through the observer and the copied
    // artifact verifier. The compacted length matches the frozen native row.
    const COMPACTED: u64 = 63_074_304;
    fn cycle_rows(revision: &str, isolated: bool) -> Vec<Value> {
        use resource_oracle::{CORE, MIB, digests};
        let mut rows = Vec::new();
        let mut previous = digests(4, false);
        for n in 1..=24_u64 {
            let after = digests(4 + 4 * n, false);
            for (phase, bytes, mut detail) in [
                ("cycle_open", COMPACTED, json!({"cycle":n})),
                (
                    "contended_commits",
                    63 * MIB,
                    json!({"writers":8,"rounds":4,"commit_ns":vec![2;32],"reader_ns":vec![3;256]}),
                ),
                (
                    "image_limit_rejected",
                    63 * MIB,
                    json!({"error":"Limit","new_payload_bytes":4*MIB}),
                ),
                (
                    "cycle_backup_rejected",
                    63 * MIB,
                    json!({"error":"Limit","copy_budget":CORE}),
                ),
                ("cycle_backup", COMPACTED, json!({"copy_budget":256*MIB})),
                ("cycle_restore", COMPACTED, json!({"copy_budget":256*MIB})),
                ("cycle_compact", COMPACTED, json!({"copy_budget":256*MIB})),
            ] {
                let before = phase == "cycle_open";
                if isolated && phase.starts_with("cycle_") && !before {
                    detail["maintenance_peak_rss_bytes"] = json!(4096);
                }
                let completed = n - u64::from(before);
                rows.push(
                    json!({"phase":phase,"revision":212+32*completed,"seq":4+4*completed,
                    "changed":false,"roots":64,"digests":if before {previous}else{after},
                    "live_bytes":1,"peak_bytes":2,"cap_bytes":CORE,"rss_kib":3,"elapsed_ns":5,
                    "file_bytes":bytes,"detail":detail}),
                );
            }
            previous = after;
        }
        rows.push(resource_oracle::completion("cycles", revision));
        rows
    }

    fn stream(req: &Request, group: bool) -> Result<Report> {
        let root = req.cwd.as_deref().context("worker root")?;
        if !root.join(MARKER).is_file() {
            return if group {
                supervise::run_group_rss(req)
            } else {
                supervise::run(req)
            };
        }
        let mode = fs::read_to_string(root.join(MARKER))?;
        let name = req.stdout.file_stem().unwrap().to_str().unwrap();
        let data = Path::new(&req.argv[1]);
        ensure!(data.starts_with(root), "non-private worker data");
        fs::create_dir(data)?;
        let corpus: Value = serde_json::from_str(include_str!("../tests/resource-oracles.json"))?;
        let sparse = |name: &str, n: u64| fs::File::create(data.join(name))?.set_len(n);
        let rows: Vec<Value> = match name {
            "run" => match mode.as_str() {
                "envelope" => {
                    serde_json::from_str(include_str!("../tests/resource-envelope-rows.json"))?
                }
                "breadth" => {
                    ensure!(req.argv[2..] == ["--", "breadth"], "wrong breadth args");
                    let rows = tests_planning::breadth_rows();
                    for (name, i) in [
                        ("source", 0),
                        ("backup", 3),
                        ("restored", 4),
                        ("compact", 5),
                        ("concurrent", 9),
                    ] {
                        sparse(
                            &format!("{name}.wdb"),
                            rows[i]["file_bytes"].as_u64().unwrap(),
                        )?;
                    }
                    rows
                }
                "sustained" | "archived-sustained" => {
                    ensure!(
                        req.argv[2..] == ["--", "breadth-sustained"],
                        "wrong sustained args"
                    );
                    sparse("seed.wdb", 58_523_648)?;
                    sparse("sustained.wdb", 58_654_720)?;
                    let mut rows = resource_oracle::tests::sustained_fixture();
                    if mode == "archived-sustained" {
                        let revision = &req.env.as_ref().context("missing source environment")?["WEEKEND_DB_SOURCE_ID"];
                        *rows.last_mut().unwrap() =
                            resource_oracle::completion("breadth-sustained", revision);
                    }
                    rows
                }
                "arrivals" => {
                    ensure!(
                        req.argv[2..] == ["--", "breadth-arrivals", "500", "2000", "8"],
                        "wrong scheduling args"
                    );
                    // A paced transcript must never certify fixed arrivals.
                    resource_oracle::tests::sustained_fixture()
                }
                _ => anyhow::bail!("unexpected profile {mode}"),
            },
            "native" | "inspect" | "faults" => {
                if name == "native" {
                    fs::write(data.join("source.wdb"), b"seed")?;
                    if mode == "complete-cycles" {
                        ensure!(corpus["compound"]["native"][10]["file_bytes"] == COMPACTED);
                        sparse("compact.wdb", COMPACTED)?;
                    } else {
                        fs::write(data.join("compact.wdb"), b"small")?;
                    }
                }
                serde_json::from_value(corpus["compound"][name].clone())?
            }
            "namespace" => {
                ensure!(
                    req.argv[3] == "namespace-failures" && fs::read(&req.argv[4])? == b"inert shim",
                    "wrong shim"
                );
                let mut rows = resource_oracle::tests::namespace_rows();
                if cfg!(target_os = "linux") {
                    for row in &mut rows {
                        if row["raw"] == 69 {
                            row["raw"] = json!(122);
                        }
                    }
                }
                rows
            }
            "cycles" | "cycles-isolated" if mode == "complete-cycles" => {
                ensure!(req.argv[3] == name && group, "unexpected cycle request");
                sparse("cycles.wdb", COMPACTED)?;
                cycle_rows(
                    corpus["source"].as_str().unwrap(),
                    name == "cycles-isolated",
                )
            }
            "cycles" => {
                ensure!(
                    req.argv[3] == "cycles" && group == (mode == "isolated"),
                    "wrong RSS mode"
                );
                // An incomplete transcript and a short seed must be rejected.
                vec![resource_oracle::completion(
                    "cycles",
                    corpus["source"].as_str().unwrap(),
                )]
            }
            _ => anyhow::bail!("unexpected worker phase {name}"),
        };
        let mut bytes = vec![];
        for row in rows {
            serde_json::to_writer(&mut bytes, &row)?;
            bytes.push(b'\n');
        }
        fs::write(&req.stdout, &bytes)?;
        fs::write(&req.stderr, [])?;
        Ok(Report {
            pid: Some(80_000_001),
            returncode: Some(0),
            cleanup_verified: true,
            rss_samples_kib: vec![3],
            group_rss_samples: if group && mode == "complete-cycles" {
                let isolated = name == "cycles-isolated";
                vec![GroupRssSample {
                    leader_kib: 3,
                    group_kib: if isolated { 7 } else { 3 },
                    members: if isolated { 2 } else { 1 },
                }]
            } else {
                Vec::new()
            },
            sampled_peak_rss_kib: 3,
            elapsed_seconds: 1.,
            stdout_bytes: bytes.len() as u64,
            ..Default::default()
        })
    }
    pub(super) fn collect(req: &Request) -> Result<Report> {
        stream(req, false)
    }
    pub(super) fn collect_group_rss(req: &Request) -> Result<Report> {
        stream(req, true)
    }

    #[cfg(test)]
    mod tests_local {
        use super::*;
        #[test]
        fn sustained_archive_worker_rechecks_copied_samples_before_qualification() -> Result<()> {
            let temp = Scratch::new(&std::env::temp_dir(), "resource-archive")?;
            let root = temp.path();
            let (context, revision) = crate::source_archive::tests_workloads::frozen(root);
            for name in BASE
                .iter()
                .chain(COMPOUND)
                .map(|p| Path::new(DRIVER).join(p))
                .chain([PathBuf::from("tests/support/allocator.rs")])
            {
                let file = root.join(&name);
                fs::create_dir_all(file.parent().unwrap())?;
                fs::write(file, name.to_string_lossy().as_bytes())?;
            }
            fs::write(root.join(MARKER), "archived-sustained")?;
            let output = root.join("report");
            let profile = Profile::CompoundBreadthSustained;
            let result = run(
                &context,
                Options {
                    profile,
                    revision: "HEAD".into(),
                    output: output.clone(),
                    docker_image: None,
                    arrival_period_us: None,
                    writer_period_us: None,
                    cycles: None,
                    worker: None,
                },
            );
            assert!(result.is_ok(), "{result:#?}");
            let parent = delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(parent["verified"], true);
            assert_eq!(parent["engine_revision"], revision);
            let worker = output.join("run");
            let proof = delivery::read_json(&worker.join("evidence.json"))?;
            assert_eq!(proof["offline_fixture"], true);
            assert_eq!(parent["worker_sha256"], sha(&worker.join("evidence.json"))?);
            assert_eq!(proof["source_hashes"], parent["source_sha256"]);
            assert_eq!(
                proof["run"]["sample_log_sha256"],
                sha(&worker.join("run.jsonl"))?
            );
            assert!(proof["summary"].is_object());
            Ok(())
        }

        fn replay(
            mode: &str,
            profile: Profile,
            revision: &str,
            error: Option<&str>,
        ) -> Result<Value> {
            let temp = Scratch::new(&std::env::temp_dir(), "resource-reply")?;
            let root = temp.path();
            let context = Run::new(root.into());
            fs::write(root.join(MARKER), mode)?;
            let source = root.join("fixture");
            fs::create_dir(&source)?;
            fs::write(source.join("driver"), "unchanged")?;
            let output = root.join("report");
            let schedule = mode == "arrivals";
            let result = run(
                &context,
                Options {
                    profile,
                    revision: revision.into(),
                    output: output.clone(),
                    docker_image: None,
                    arrival_period_us: schedule.then_some(500),
                    writer_period_us: schedule.then_some(2000),
                    cycles: schedule.then_some(8),
                    worker: Some(source),
                },
            );
            assert_eq!(
                result.as_ref().err().map(ToString::to_string).as_deref(),
                error,
                "{result:?}"
            );
            let proof = delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(proof["offline_fixture"], true);
            assert_eq!(proof["verified"], error.is_none());
            assert_eq!(proof["passed"], error.is_none());
            assert_eq!(proof["profile"], profile.name());
            assert_eq!(proof["binary_sha256"], sha(&output.join("driver"))?);
            if mode == "complete-cycles" {
                assert_eq!(proof["runs"].as_object().unwrap().len(), 5);
                assert!(output.join("cycles-isolated-data/cycles.wdb").is_file());
                let verify = || {
                    check_compound_runs(
                        &output,
                        revision,
                        profile,
                        cfg!(target_os = "macos"),
                        &proof,
                    )
                };
                let checked = verify();
                assert!(checked.is_ok(), "{checked:#?}");
                fs::write(output.join("cycles-isolated-data/stale.wdb"), "unexpected")?;
                assert_eq!(
                    verify().err().map(|e| e.to_string()).as_deref(),
                    Some("compound cycle seed or compacted file changed")
                );
            }
            Ok(proof)
        }
        #[test]
        fn offline_breadth_files_and_envelope_are_bound_to_their_profile() -> Result<()> {
            let proof = replay("envelope", Profile::Envelope, "fixture", None)?;
            assert_eq!(proof["run"]["rows"].as_array().unwrap().len(), 21);
            let proof = replay("breadth", Profile::CompoundBreadth, "fixture", None)?;
            assert_eq!(proof["run"]["rows"], json!(tests_planning::breadth_rows()));
            Ok(())
        }
        #[test]
        fn offline_sustained_breadth_keeps_the_raw_sample_log() -> Result<()> {
            let proof = replay(
                "sustained",
                Profile::CompoundBreadthSustained,
                "sample",
                None,
            )?;
            assert!(proof["run"].get("rows").is_none());
            assert_eq!(
                proof["run"]["sample_log_sha256"],
                proof["artifacts"]["run.jsonl"]
            );
            assert!(proof["summary"].is_object());
            Ok(())
        }
        #[test]
        fn offline_arrivals_reject_paced_reader_rows() -> Result<()> {
            let proof = replay(
                "arrivals",
                Profile::CompoundBreadthArrivals,
                "sample",
                Some("incomplete sustained breadth cycles or wrong build identity"),
            )?;
            assert_eq!(proof["writer_period_us"], 2000);
            assert_eq!(proof["arrival_period_us"], 500);
            assert_eq!(proof["cycles"], 8);
            Ok(())
        }
        #[test]
        fn offline_namespace_requires_control_and_each_reopened_image() -> Result<()> {
            let proof = replay(
                "namespace",
                Profile::NamespaceFailures,
                &"a".repeat(40),
                None,
            )?;
            assert_eq!(proof["runs"].as_object().unwrap().len(), 3);
            assert_eq!(proof["namespace_run"]["rows"].as_array().unwrap().len(), 31);
            assert_eq!(
                proof["namespace_shim_sha256"],
                proof["artifacts"]["namespace-shim"]
            );
            assert_eq!(
                proof["image_sha256"],
                proof["artifacts"]["native-data/source.wdb"]
            );
            Ok(())
        }
        #[test]
        fn offline_cycle_copy_binds_complete_transcript_and_rejects_stale_outputs() -> Result<()> {
            let proof = replay(
                "complete-cycles",
                Profile::CompoundIsolation,
                &"a".repeat(40),
                None,
            )?;
            let rows = proof["runs"]["cycles"]["rows"].as_array().unwrap();
            assert_eq!(rows.len(), 24 * 7 + 1);
            assert_eq!(rows[0]["revision"], 212);
            assert_eq!(rows[167]["revision"], 980);
            assert_eq!(rows[167]["file_bytes"], COMPACTED);
            let isolated = &proof["runs"]["cycles-isolated"];
            assert_eq!(isolated["group_rss"]["overlap_samples"], 1);
            assert_eq!(
                isolated["rows"][167]["detail"]["maintenance_peak_rss_bytes"],
                4096
            );
            assert_eq!(
                proof["cycle_seed_sha256"],
                proof["artifacts"]["native-data/compact.wdb"]
            );
            Ok(())
        }
        #[test]
        fn offline_cycle_dispatch_requires_complete_rows_in_both_rss_modes() -> Result<()> {
            for (name, profile) in [
                ("cycles", Profile::CompoundCycles),
                ("isolated", Profile::CompoundIsolation),
            ] {
                let proof = replay(
                    name,
                    profile,
                    &"a".repeat(40),
                    Some("incomplete cycle sequence or wrong build identity"),
                )?;
                assert_eq!(proof["runs"].as_object().unwrap().len(), 3);
                assert!(proof["runs"].get("cycles").is_none());
            }
            Ok(())
        }
        #[test]
        fn offline_worker_selects_filesystem_and_linker_flags() -> Result<()> {
            for linux in [true, false] {
                crate::LINUX_ARGS.set(linux);
                replay(
                    "namespace",
                    Profile::NamespaceFailures,
                    &"a".repeat(40),
                    None,
                )?;
            }
            Ok(())
        }

        #[test]
        fn offline_native_copyback_forwards_the_controller_platform() -> Result<()> {
            let host = crate::linux_args();
            for linux in [false, true] {
                crate::LINUX_ARGS.set(linux);
                let proof = sustained_archive_worker_rechecks_copied_samples_before_qualification();
                crate::LINUX_ARGS.set(host);
                proof?;
                assert_eq!(COPYBACK_MACOS.take(), Some(!linux));
            }
            Ok(())
        }
    }
}

#[cfg(all(test, unix))]
thread_local! {
    static COPYBACK_MACOS: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}
#[cfg(all(test, unix))]
fn copyback_macos_platform() -> bool {
    !crate::linux_args()
}
#[cfg(all(test, unix))]
fn trace_proof(
    output: &Path,
    source: &BTreeMap<String, String>,
    revision: &str,
    profile: Profile,
    schedule: BreadthSchedule,
    macos: bool,
    proof: &Value,
) -> Result<()> {
    COPYBACK_MACOS.set(Some(macos));
    check_proof(output, source, revision, profile, schedule, macos, proof)
}

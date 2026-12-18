#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;

    // The recorded revision digests are the independent expectations used
    // in the breadth oracle's golden workload. No engine runs in this test.
    fn breadth_rows() -> Vec<Value> {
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
        for (label, inspect, failure, expected) in [
            ("complete", false, None, None),
            ("missing", true, None, Some("missing resource PID")),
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
        }
        Ok(())
    }
}

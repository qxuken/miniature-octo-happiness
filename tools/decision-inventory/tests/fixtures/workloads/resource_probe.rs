#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn instrumentation_updates_only_the_requested_independent_copies() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "frozen-probe").unwrap();
        let root = temp.path();
        let memory = root.join("src/memory.rs");
        let codec = root.join("src/storage/codec.rs");
        let module = root.join("src/storage/mod.rs");
        fs::create_dir_all(codec.parent().unwrap()).unwrap();
        for mode in [Probe::Cache, Probe::Growth] {
            fs::write(&memory, include_str!("../../src/memory.rs")).unwrap();
            fs::write(&codec, include_str!("../../src/storage/codec.rs")).unwrap();
            fs::write(&module, "mod codec;\n").unwrap();
            assert!(instrument(root, mode).is_ok());
            let report = fs::read_to_string(&memory).unwrap();
            assert_eq!(report.matches("VEC_GROWS.fetch_add(").count(), 1);
            assert_eq!(
                report
                    .matches("crate::storage::report_cache_work();")
                    .count(),
                usize::from(mode == Probe::Cache)
            );
            let read = || [&memory, &codec, &module].map(|p| fs::read_to_string(p).unwrap());
            let current = read();
            assert_eq!(
                current[1].matches("CACHE_WORK").count(),
                usize::from(mode == Probe::Cache)
            );
            assert_eq!(
                current[2].contains("codec::report_cache_work()"),
                mode == Probe::Cache
            );
            assert!(instrument(root, mode).is_err());
            assert_eq!(current, read());
        }
        fs::write(&memory, include_str!("../../src/memory.rs")).unwrap();
        fs::write(&module, "fn report_cache_work() {}").unwrap();
        assert!(
            instrument(root, Probe::Cache)
                .unwrap_err()
                .to_string()
                .contains("already instrumented storage module")
        );
        assert_eq!(
            fs::read_to_string(&memory).unwrap(),
            include_str!("../../src/memory.rs")
        );
        assert_eq!(
            fs::read_to_string(&codec).unwrap(),
            include_str!("../../src/storage/codec.rs")
        );
    }
    #[test]
    fn cache_measurements_bind_the_unmodified_reference_to_the_instrumented_copy() {
        verify_reference(Probe::Cache);
    }
    #[test]
    fn growth_probe_omits_cache_fields_and_keeps_domain_peaks() {
        verify_reference(Probe::Growth);
    }
    fn verify_reference(mode: Probe) {
        let tmp =
            crate::support::Scratch::new(&std::env::temp_dir(), "resource-reference").unwrap();
        let root = tmp.path();
        let (context, _) = crate::source_archive::tests_workloads::frozen(root);
        let source = root.join("archive");
        let output = root.join("report");
        let corpus = crate::resource_campaign::tests_workloads::driver_source(&source);
        fs::create_dir_all(source.join("src/storage")).unwrap();
        fs::write(
            source.join("src/memory.rs"),
            include_str!("../../src/memory.rs"),
        )
        .unwrap();
        fs::write(
            source.join("src/storage/codec.rs"),
            include_str!("../../src/storage/codec.rs"),
        )
        .unwrap();
        fs::write(source.join("src/storage/mod.rs"), "mod codec;\n").unwrap();
        let before = inventory(&source, &[]).unwrap();
        let revision = corpus["source"].as_str().unwrap();
        let reference = root.join("reference.json");
        let mut proof =
            json!({"verified":true,"source_hashes":before,"revision":revision,"runs":{}});
        for profile in PROFILES {
            proof["runs"][profile] = json!({"passed":true,"owned_live_processes_absent":true,"rows":corpus["compound"][profile]});
        }
        fs::write(&reference, proof.to_string()).unwrap();
        let options = |probe| Options {
            probe,
            source: source.clone(),
            reference: reference.clone(),
            revision: revision.into(),
            output: output.clone(),
        };
        let result = run(&context, options(mode));
        assert_eq!(result.as_ref().err().map(|e| format!("{e:#}")), None);
        let measured = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(measured["verified"], true);
        assert_eq!(measured["reference_sha256"], sha(&reference).unwrap());
        assert_eq!(
            measured["run_sha256"],
            sha(&output.join("run/evidence.json")).unwrap()
        );
        for profile in PROFILES {
            let row = &measured["profiles"][profile];
            assert_eq!(row["copy_domain_peaks"], json!([2048]));
            assert_eq!(row["total_grows"], 3);
            if mode == Probe::Growth {
                assert!(row.get("cache").is_none());
            } else {
                assert_eq!(row["cache"]["data_shifted"], 16);
            }
        }
        assert_eq!(inventory(&source, &[]).unwrap(), before);
        assert_ne!(measured["instrumented_source_hashes"], json!(before));
        fs::write(source.join("src/storage/mod.rs"), "drift").unwrap();
        let mut stale = options(Probe::Growth);
        stale.output = root.join("stale");
        assert_eq!(
            run(&context, stale).unwrap_err().to_string(),
            "unverified or different clean reference"
        );
        assert!(!root.join("stale").exists());
    }

    #[test]
    fn chronological_totals_include_every_matching_line_and_each_nonterminal_phase() {
        let rows = measurements(
            "ignored\nG count=4\nG count=7\nG count=8",
            "G",
            &["count"],
            &["count"],
        );
        assert_eq!(
            rows.as_ref()
                .map(|r| r.iter().map(|row| row["count"]).collect::<Vec<_>>())
                .ok(),
            Some(vec![4, 7, 8])
        );
        let first = json!({"phase":"one","revision":1,"seq":1,"changed":true,"roots":2,"digests":[],"live_bytes":16,"file_bytes":64});
        let mut second = first.clone();
        second["phase"] = json!("two");
        let reference = json!({"rows":[first,second,{}]});
        let mut changed = reference.clone();
        changed["rows"][1]["revision"] = json!(3);
        assert_eq!(
            compare_runs(&changed, &reference)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("instrumentation changed state/layout: revision")
        );
        changed["rows"][1]["revision"] = json!(1);
        changed["rows"][1]["file_bytes"] = json!(8);
        assert_eq!(
            compare_runs(&changed, &reference)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("instrumentation changed state/layout: file_bytes")
        );
        assert!(compare_runs(&reference, &reference).is_ok());
    }
}

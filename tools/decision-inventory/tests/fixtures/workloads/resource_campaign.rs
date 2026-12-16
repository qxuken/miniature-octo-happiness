#[cfg(test)]
mod tests_workloads {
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
}

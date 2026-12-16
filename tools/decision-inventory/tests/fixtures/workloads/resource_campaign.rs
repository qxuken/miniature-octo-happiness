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
}

#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[test]
    fn quota_driver_identity_and_overlay_are_rechecked_before_reuse() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "quota-inputs").unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let source = "ad1c".repeat(10);
        assert!(valid_source(&source));
        for invalid in [&source[..39], &source.to_uppercase(), &"x".repeat(40)] {
            assert!(!valid_source(invalid));
        }
        let ctx = command_context(&root, &source).unwrap();
        assert_eq!(
            ctx.env[OsStr::new("WEEKEND_DB_SOURCE_ID")],
            OsStr::new(&source)
        );
        assert_eq!(ctx.env[OsStr::new("LC_ALL")], OsStr::new("C"));
        assert_eq!(
            fresh_output(&root, Path::new("fresh")).unwrap(),
            root.join("fresh")
        );
        assert!(fresh_output(&root, Path::new("missing/output")).is_err());
        let mut expected = BTreeMap::new();
        for name in [
            "Cargo.lock",
            "xtask/Cargo.toml",
            "xtask/src/main.rs",
            "xtask/src/quota_host.rs",
            "xtask/src/quota_guest.rs",
            "xtask/src/quota_oracle.rs",
            "xtask/src/quota_append.rs",
            "xtask/src/quota_writeback.rs",
            "xtask/src/supervise.rs",
            "xtask/src/assurance.rs",
            "tools/quota/fixture.rs",
            "xtask/src/resource_oracle.rs",
            "tools/resource-envelope/Cargo.toml",
            "tools/resource-envelope/Cargo.lock",
            "tools/resource-envelope/src/compound.rs",
            "tools/resource-envelope/src/resilience.rs",
            "tools/resource-envelope/src/space.rs",
            "tools/resource-envelope/writeback_gate.c",
        ] {
            let p = root.join(name);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, name).unwrap();
            expected.insert(name.to_string(), sha(&p).unwrap());
        }
        let small = qualification_files(&root, false).unwrap();
        assert_eq!(small.len(), 11);
        assert_eq!(qualification_files(&root, true).unwrap(), expected);
        assert!(compare_tree(&root, &expected).is_ok());
        assert!(recheck_qualification_files(&root, true, &expected).is_ok());
        fs::write(
            root.join("tools/resource-envelope/writeback_gate.c"),
            "changed",
        )
        .unwrap();
        assert!(recheck_qualification_files(&root, false, &small).is_ok());
        assert!(recheck_qualification_files(&root, true, &expected).is_err());
        assert!(compare_tree(&root, &expected).is_err());
        let executable = root.join("input");
        let staged = root.join("output");
        fs::write(&executable, b"example").unwrap();
        assert!(copy_executable(&executable, &staged, 6).is_err());
        assert_eq!(
            copy_executable(&executable, &staged, 7).unwrap(),
            sha(&executable).unwrap()
        );
        assert!(copy_executable(&executable, &staged, 7).is_err());
        assert_eq!(fs::read(&staged).unwrap(), b"example");
        assert!(fresh_output(&root, &staged).is_err());
        let tools = BTreeMap::from([("sample".to_string(), staged)]);
        assert_eq!(
            executable_hashes(&tools).unwrap()["sample"]["sha256"],
            sha(&executable).unwrap()
        );
    }

    #[test]
    fn cleanup_requeries_absence_before_removing_only_the_owned_directory() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "cleanup-rows").unwrap();
        for (i, confirmed) in [false, true].into_iter().enumerate() {
            let directory = tmp.path().join(format!("weekend-quota-{:032x}-{i}", i));
            fs::create_dir(&directory).unwrap();
            let mut scratch = Scratch {
                mount: directory.join("mount"),
                image: directory.join("image.ext4"),
                directory,
                image_identity: None,
            };
            scratch.prepare(4096).unwrap();
            let mut observations = 0;
            let mut waits = 0;
            let mut calls = Vec::new();
            // No device operations. Feed fixed inventory snapshots through
            // the callback and record the requests it would have issued.
            let result=cleanup_with(&scratch,|op|{
                calls.push(format!("{op:?}"));
                match op {
                    CleanupOp::LoopInventory=>{
                        observations+=1;
                        let rows=if confirmed && observations>3 {json!([])}else{
                            json!([{"name":"/dev/loop12","back-file":scratch.image}])
                        };
                        Ok(Some(json!({"loopdevices":rows}).to_string()))
                    }
                    CleanupOp::Mount if observations==1=>Ok(Some(json!({"filesystems":[{"target":scratch.mount,"source":"/dev/loop12","fstype":"ext4"}]}).to_string())),
                    CleanupOp::Detach(name)=>{assert_eq!(name,"/dev/loop12");Ok(None)}
                    CleanupOp::Mount|CleanupOp::Unmount=>Ok(None)
                }
            },||waits+=1).unwrap();
            assert_eq!(
                &calls[..5],
                [
                    "LoopInventory",
                    "Mount",
                    "Unmount",
                    "LoopInventory",
                    "Detach(\"/dev/loop12\")"
                ]
            );
            assert_eq!(waits, if confirmed { 1 } else { 10 });
            assert_eq!(result["verified"], confirmed);
            assert_eq!(result["mount_absent"], true);
            assert_eq!(result["loops_absent"], confirmed);
            assert_eq!(scratch.directory.exists(), !confirmed);
        }
    }

    #[test]
    fn query_errors_are_not_absence_and_capability_success_is_not_qualification() {
        let parse = |exit, stdout: &str, stderr: &str| {
            mount_state(Output {
                exit,
                stdout: stdout.into(),
                stderr: stderr.into(),
                pid: 1,
            })
        };
        assert_eq!(parse(1, "", "").unwrap(), None);
        assert_eq!(parse(0, "owned", "").unwrap().as_deref(), Some("owned"));
        for result in [
            parse(1, "owned", ""),
            parse(0, "", ""),
            parse(2, "", ""),
            parse(1, "", "failed"),
        ] {
            assert!(result.is_err());
        }
        assert_eq!(json_rows("{}\n{}\n").unwrap().len(), 2);
        assert!(json_rows("{}\n[1]\n").is_err());
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "quota-status").unwrap();
        let run = Run::new(tmp.path().into());
        for (label, operation, retired, probe, passed) in [
            ("qualified", Ok(()), true, false, true),
            ("capability-only", Ok(()), true, true, true),
            (
                "failed",
                Err(anyhow::anyhow!("fixture failure")),
                true,
                false,
                false,
            ),
            (
                "cleanup-failed",
                Err(anyhow::anyhow!("fixture failure")),
                false,
                false,
                false,
            ),
            (
                "unsupported",
                Err(unsupported(anyhow::anyhow!("missing"), "fixture")),
                true,
                true,
                true,
            ),
        ] {
            let dir = tmp.path().join(label);
            let campaign = Campaign::detached(&run, &dir, "offline").unwrap();
            let finished = finish_qualification(campaign, operation, retired, probe);
            assert_eq!(finished.is_ok(), passed);
            let evidence = crate::delivery::read_json(&dir.join("evidence.json")).unwrap();
            assert_eq!(evidence["status"], label);
            assert_eq!(evidence["verified"], label == "qualified");
            assert_eq!(evidence["passed"], passed);
        }
    }
}

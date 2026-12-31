#[cfg(all(test, target_os = "macos"))]
mod tests_workloads {
    use super::*;
    use crate::support::Scratch;
    use std::os::unix::fs::PermissionsExt;

    fn script(root: &Path, body: &str) -> PathBuf {
        let file = root.join("fixture.sh");
        fs::write(&file, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
        file
    }

    fn runner<'a>(
        binary: &'a Path,
        runs: &'a Path,
        output: &'a Path,
        source: &'a str,
    ) -> Fixture<'a> {
        Fixture {
            binary,
            runs,
            output,
            source,
            env: BTreeMap::new(),
            processes: BTreeSet::new(),
            profile: Profile::Apfs,
        }
    }

    #[test]
    fn partial_selection_requires_one_scratch_and_exact_copy_length() {
        let scratch = Scratch::new(&std::env::temp_dir(), "copy-lookup").unwrap();
        let root = scratch.path();
        let source = root.join("source.wdb");
        let target = root.join("backup.wdb");
        fs::write(&source, b"complete").unwrap();
        assert!(verified_copy(&source, &target, 9).is_err());
        assert!(!target.exists());
        assert_eq!(
            verified_copy(&source, &target, 8).unwrap(),
            sha(&source).unwrap()
        );
        assert_eq!(fs::read(&target).unwrap(), b"complete");
        for label in ["backup", "restore"] {
            assert_eq!(
                partial_path(root, label).unwrap(),
                root.join(format!("failed-{label}.wdb"))
            );
        }
        assert!(partial_path(root, "compact").is_err());
        let first = root.join(".wdb-compact-one");
        fs::write(&first, b"partial").unwrap();
        assert_eq!(partial_path(root, "compact").unwrap(), first);
        fs::write(root.join(".wdb-compact-two"), b"different").unwrap();
        assert!(partial_path(root, "compact").is_err());
        assert_eq!(fs::read(&first).unwrap(), b"partial");
    }

    #[test]
    fn phase_evidence_requires_complete_state_and_a_new_process() {
        let scratch = Scratch::new(&std::env::temp_dir(), "phase-rows").unwrap();
        let root = scratch.path();
        let runs = root.join("runs");
        fs::create_dir(&runs).unwrap();
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/resource-oracles.json")).unwrap();
        let source = fixture["source"].as_str().unwrap();
        let mut advanced = fixture["compound"]["faults"][0].clone();
        advanced["phase"] = json!("space_advanced-source");
        advanced["detail"] = json!({"fresh_process":true});
        let completion = oracle::completion("space-check", source);
        let binary = script(
            root,
            &format!(
                r#"
case "$4" in
 advanced-source) test "$5" = changed ;;
 initial-source) test "$#" = 4 ;;
 *) exit 1 ;;
esac
printf '%s\n' '{advanced}' '{completion}'
"#
            ),
        );
        let mut f = runner(&binary, &runs, root, source);
        let mut proof = json!({"commands":[],"maintenance_records":[]});
        let source_image = root.join("source.wdb");
        let first = f
            .phase(
                &mut proof,
                root,
                &source_image,
                "space-check",
                "advanced-source",
            )
            .unwrap();
        assert_eq!(first["observation"], advanced);
        assert!(first["pid"].as_u64().unwrap() > 0);
        assert_eq!(first["label"], "advanced-source");
        assert_eq!(first["mode"], "space-check");
        assert_eq!(
            delivery::read_json(&root.join("evidence.json")).unwrap(),
            proof
        );
        // The driver emits an advanced image even for a request for the old one.
        assert!(
            f.phase(
                &mut proof,
                root,
                &source_image,
                "space-check",
                "initial-source"
            )
            .is_err()
        );
        assert_eq!(proof["commands"].as_array().unwrap().len(), 2);
        assert_eq!(f.processes.len(), 2);
        assert_eq!(proof["maintenance_records"], json!([first]));
        let broken = root.join("broken.jsonl");
        fs::write(&broken, b"{}\n{\n").unwrap();
        assert!(rows(&broken).is_err());
    }

    #[test]
    fn interrupted_copy_requires_the_expected_compaction_diagnostic() {
        let scratch = Scratch::new(&std::env::temp_dir(), "copy-diagnostic").unwrap();
        let root = scratch.path();
        let runs = root.join("runs");
        fs::create_dir(&runs).unwrap();
        let binary = script(root, "printf '%s\\n' \"$1\" >&2; exit 101");
        let mut f = runner(&binary, &runs, root, "fixture");
        let mut proof = json!({"commands":[]});
        for (label, text, accepted) in [
            ("wrong", "Result::unwrap_err()", false),
            ("right", "Result::unwrap_err() CompactionStats", true),
        ] {
            assert_eq!(
                f.command(&mut proof, vec![text.into()], label, true)
                    .is_ok(),
                accepted
            );
        }
        assert_eq!(proof["commands"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn incomplete_seed_is_recorded_before_native_qualification() {
        let scratch = Scratch::new(&std::env::temp_dir(), "seed-rejection").unwrap();
        let root = scratch.path();
        let binary = script(root, "printf '%s\\n' 'incomplete'; exit 2");
        let source = "c".repeat(40);
        let inputs = root.join("tools/resource-envelope");
        fs::create_dir_all(inputs.join("src")).unwrap();
        for name in [
            "src/compound.rs",
            "src/space.rs",
            "Cargo.toml",
            "Cargo.lock",
        ] {
            fs::write(inputs.join(name), name).unwrap();
        }
        let output = root.join("result");
        let options = |source: String| Options {
            fixture: binary.clone(),
            source,
            output: output.clone(),
            namespace_enospc: false,
            cleanup_enospc: false,
        };
        let r = Run::new(root.into());
        assert!(run(&r, options("C".repeat(40))).is_err());
        assert!(!output.exists());
        assert!(run(&r, options(source.clone())).is_err());
        let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["source_id"], source);
        assert_eq!(proof["fixture_sha256"], sha(&binary).unwrap());
        let artifacts = &proof["artifact_sha256"];
        assert_eq!(artifacts["fixture"], sha(&binary).unwrap());
        for log in ["runs/near-cap-seed.stdout", "runs/near-cap-seed.stderr"] {
            assert_eq!(artifacts[log], sha(&output.join(log)).unwrap());
        }
        assert!(artifacts.get("evidence.json").is_none());
        assert_eq!(proof["fixture_inputs_sha256"].as_object().unwrap().len(), 4);
        assert_eq!(proof["commands"].as_array().unwrap().len(), 1);
        assert!(proof["failure"].is_string());
        assert!(proof.get("seed").is_none());
        assert!(!output.join("volume").exists());
        assert!(run(&r, options(source)).is_err());
    }
    // The standalone fixture is a transcript, not a database. It emits
    // known state rows and makes the private names the controller checks.
    fn transcript(root: &Path, completed: bool) -> Result<Options> {
        let () = super::super::PRIVATE_TRANSCRIPT;
        let fixture: Value = serde_json::from_str(include_str!("../tests/resource-oracles.json"))?;
        let inputs = root.join("tools/resource-envelope");
        fs::create_dir_all(inputs.join("src"))?;
        for name in [
            "src/compound.rs",
            "src/space.rs",
            "Cargo.toml",
            "Cargo.lock",
        ] {
            fs::write(inputs.join(name), name)?;
        }
        let body = r#"
cd "$1"
partial=.wdb-compact-local
case "$3" in
  space-cleanup|space-exchange)
    if test "$3" = space-cleanup; then
        mv source.wdb "$partial"
        cp backup.wdb source.wdb
        chmod 640 source.wdb
        step=cleanup
    else
        cp backup.wdb "$partial"
        chmod 640 "$partial"
        step=exchange
    fi
    echo "ready $step $$"
    count=0
    while ! test -d "$5"; do
        count=$((count+1))
        test "$count" -lt 400
        sleep 0.02
    done
    if test "$step" = cleanup; then
        rm "$partial"
    elif test @completed@ = yes; then
        mv "$partial" source.wdb
        step=exchange-completed
    fi
    if test "$step" = exchange; then
        printf '{"stage":"exchange","operation":"compact","pid":%s,"error":15,"native_operation":"Exchange","category":"DiskFull","raw":28}\n' "$$"
    else
        printf '{"stage":"%s","operation":"compact","pid":%s,"before_bytes":66154496,"after_bytes":63074304}\n' "$step" "$$"
    fi ;;
  *) exit 2 ;;
esac
printf '{"complete":true,"profile":"%s","source_id":@source@,"features":4,"abi":1,"format":2}\n' "$3"
"#.replace("@completed@", if completed {"yes"}else{"no"})
.replace("@source@", &fixture["source"].to_string());
        Ok(Options {
            fixture: script(root, &body),
            source: fixture["source"].as_str().unwrap().into(),
            output: root.join("output"),
            namespace_enospc: false,
            cleanup_enospc: false,
        })
    }

    #[test]
    fn admission_and_missing_seed_files_leave_no_volume() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "maintenance-inputs")?;
        let fixture = script(root.path(), "exit 1");
        let output = root.path().join("proof");
        let request = |id: String, fixture: &Path| {
            run(
                &Run::new(root.path().into()),
                Options {
                    source: id,
                    fixture: fixture.to_owned(),
                    output: output.clone(),
                    namespace_enospc: false,
                    cleanup_enospc: false,
                },
            )
        };
        for wrong in ["a".repeat(39), "F".repeat(40), "z".repeat(40)] {
            assert_eq!(
                request(wrong, &fixture).unwrap_err().to_string(),
                "exact source SHA-1 required"
            );
            assert!(!output.exists());
        }
        assert!(request("1".repeat(40), &root.path().join("absent")).is_err());
        assert!(request("1".repeat(40), root.path()).is_err());
        assert!(!output.exists());
        assert!(request("1".repeat(40), &fixture).is_err());
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["commands"], json!([]));
        assert!(proof["failure"].as_str().unwrap().contains("compound.rs"));
        // Admission copied the fixture, but no command produced a log.
        assert_eq!(proof["artifact_sha256"], json!({"fixture":sha(&fixture)?}));
        assert!(!output.join("volume").exists());
        Ok(())
    }

    fn check_seed_retirement(output: &Path) {
        for name in ["rejected-backup.wdb", "restored.wdb", "compact.wdb"] {
            assert!(!output.join("seed").join(name).try_exists().unwrap());
        }
    }

    #[test]
    fn after_seed_the_worker_rechecks_its_original_build_inputs() -> Result<()> {
        for name in ["unchanged", "changed-manifest"] {
            let root = Scratch::new(&std::env::temp_dir(), "maintenance-inputs")?;
            let mut opts = transcript(root.path(), false)?;
            opts.output = root.path().join(name);
            let output = opts.output.clone();
            let (result, _) = allowance::replay(&Run::new(root.path().into()), opts, false);
            let proof = delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(proof["maintenance_cases"].as_array().unwrap().len(), 3);
            assert_eq!(proof["verified"], name == "unchanged");
            let expected = (name == "changed-manifest").then_some("fixture source changed");
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), expected);
            assert_eq!(proof["failure"].as_str(), expected);
        }
        Ok(())
    }

    #[test]
    fn owner_quota_rows_bind_all_three_partial_copies_and_retire_ballast_measurements() -> Result<()>
    {
        for drift in [false, true] {
            let root = Scratch::new(&std::env::temp_dir(), "quota-transcript")?;
            let opts = transcript(root.path(), false)?;
            let output = opts.output.clone();
            let (result, files) = allowance::replay(&Run::new(root.path().into()), opts, drift);
            let proof = delivery::read_json(&output.join("evidence.json"))?;
            if drift {
                assert_eq!(
                    result.err().map(|e| e.to_string()).as_deref(),
                    Some("fresh opens changed the pressure boundary")
                );
                assert_eq!(proof["verified"], false);
                assert!(proof["maintenance_cases"].as_array().unwrap().is_empty());
                continue;
            }
            assert!(result.is_ok());
            assert_eq!(proof["verified"], true);
            assert_eq!(proof["private_volume"]["fixture"], "directory");
            assert_eq!(
                proof["scope"],
                "near-cap copy exhaustion under an owner quota on private fixed NTFS"
            );
            assert_eq!(proof["simulated_owner"], true);
            assert_eq!(
                files,
                [
                    "failed-backup.wdb",
                    "retry-backup.wdb",
                    "failed-restore.wdb",
                    "retry-restore.wdb",
                    "failed-compact.wdb",
                    "retry-compact.wdb"
                ]
            );
            let cases = proof["maintenance_cases"].as_array().unwrap();
            assert_eq!(cases.len(), 3);
            for (case, op) in cases.iter().zip(["backup", "restore", "compact"]) {
                assert_eq!(case["operation"], op);
                assert_eq!(case["failure"]["observation"]["category"], "Quota");
                assert_eq!(case["failure"]["observation"]["partial_bytes"], 8388608);
                assert_eq!(case["retry"]["observation"]["existing_rejected"], true);
                assert_eq!(case["physical_free_before"], 96 * oracle::MIB);
                assert_eq!(case["physical_free_after_raise"], 88 * oracle::MIB);
                assert_eq!(case["free_at_fresh_opens"], 88 * oracle::MIB);
                assert_eq!(case["free_after_fresh_opens"], 88 * oracle::MIB);
                assert_eq!(case["quota_still_full_after_reopen"], true);
                assert_eq!(case["quota_headroom"], 8388608);
                for field in [
                    "initial_ballast_bytes",
                    "free_at_calibration",
                    "copy_headroom",
                    "free_after_removal",
                    "ballast_at_reopen_bytes",
                ] {
                    assert!(case.get(field).is_none());
                }
            }
            assert_eq!(
                proof["allowance_steps"],
                json!([
                    "quota-cap-backup",
                    "probe-backup",
                    "raise-backup",
                    "quota-cap-restore",
                    "probe-restore",
                    "raise-restore",
                    "quota-cap-compact",
                    "probe-compact",
                    "raise-compact"
                ])
            );
            assert_eq!(
                fs::metadata(output.join("advanced.wdb"))?.len(),
                SOURCE_BYTES + 1
            );
        }
        Ok(())
    }

    #[test]
    fn offline_device_limit_failure_does_not_issue_a_query() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "owner-steps")?;
        let dir = root.path();
        let fixture = runner(dir, dir, dir, "source");
        let quota = OwnerQuota {
            drive: "Z:".into(),
            owner: ntfs_reply::Owner {
                account: "fixture".into(),
            },
            code: 1295,
        };
        let mut proof = json!({"commands":[]});
        let result = quota.limit(&fixture, &mut proof, "cap", HEADROOM);
        assert!(result.is_ok());
        assert_eq!(
            proof["commands"],
            json!([
                [
                    "cap",
                    "fsutil.exe",
                    ["quota", "modify", "Z:", "4194304", "8388608", "fixture"]
                ],
                ["cap-query", "fsutil.exe", ["quota", "query", "Z:"]]
            ])
        );
        proof["commands"] = json!([]);
        let result = quota.limit(&fixture, &mut proof, "refuse", HEADROOM);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("quota modification denied")
        );
        assert_eq!(
            proof["commands"],
            json!([[
                "refuse",
                "fsutil.exe",
                ["quota", "modify", "Z:", "4194304", "8388608", "fixture"]
            ]])
        );
        Ok(())
    }

    #[test]
    fn offline_device_physical_free_requires_more_than_a_copy() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "owner-space")?;
        let dir = root.path();
        let missing = OwnerQuota::free(dir);
        assert_eq!(
            missing
                .err()
                .and_then(|e| e.downcast::<std::io::Error>().ok())
                .map(|e| e.kind()),
            Some(std::io::ErrorKind::NotFound)
        );
        let reading = fs::File::create_new(dir.join("free"))?;
        reading.set_len(63_074_305)?;
        assert_eq!(OwnerQuota::free(dir).ok(), Some(63_074_305));
        reading.set_len(63_074_304)?;
        assert_eq!(
            OwnerQuota::free(dir)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("physical volume must have headroom for a full copy")
        );
        Ok(())
    }

    #[test]
    fn offline_device_full_probe_checks_creation_and_removal_separately() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "owner-check")?;
        let dir = root.path();
        let mut fixture = runner(dir, dir, dir, "source");
        let quota = OwnerQuota {
            drive: "Z:".into(),
            owner: ntfs_reply::Owner {
                account: "fixture".into(),
            },
            code: 1295,
        };
        let mut proof = json!({});
        for (op, reason) in [
            ("backup", None),
            ("missing", Some("quota probe unavailable")),
        ] {
            let result = quota.probe_full(&mut fixture, &mut proof, dir, op);
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), reason);
            assert_eq!(proof["probe"], format!("quota-full-{op}"));
            assert!(!dir.join("quota-probe").try_exists()?);
        }
        fs::write(dir.join("vanished"), [])?;
        let result = quota.probe_full(&mut fixture, &mut proof, dir, "restore");
        assert_eq!(
            result
                .err()
                .and_then(|e| e.downcast::<std::io::Error>().ok())
                .map(|e| e.kind()),
            Some(std::io::ErrorKind::NotFound)
        );
        assert_eq!(proof["probe"], "quota-full-restore");
        assert!(!dir.join("quota-probe").try_exists()?);
        Ok(())
    }

    #[test]
    fn offline_device_fixed_ntfs_requires_zero_free_bytes_after_fresh_opens() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "fixed-ntfs")?;
        let opts = transcript(root.path(), false)?;
        let output = opts.output.clone();
        let result = allowance::fixed(&Run::new(root.path().into()), opts);
        assert!(result.is_ok(), "{result:#?}");
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], true);
        assert_eq!(
            proof["scope"],
            "near-cap copy exhaustion on private fixed NTFS"
        );
        assert_eq!(proof["host_volume"]["fixture"], "NTFS host");
        let cases = proof["maintenance_cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for (row, name) in cases.iter().zip(["backup", "restore", "compact"]) {
            assert_eq!(row["operation"], name);
            assert_eq!(row["free_at_fresh_opens"], 0);
            assert_eq!(row["free_after_fresh_opens"], 0);
            assert_eq!(row["failure"]["observation"]["raw"], 112);
            assert_eq!(row["retry"]["observation"]["existing_rejected"], true);
            assert!(row.get("quota_headroom").is_none());
        }
        check_seed_retirement(&output);
        Ok(())
    }

    #[test]
    fn offline_device_fixed_ntfs_reports_the_first_unavailable_volume() -> Result<()> {
        for (name, reason, seeded) in [
            ("host-refused", "host volume unavailable", false),
            ("volume-refused", "private volume unavailable", true),
        ] {
            let root = Scratch::new(&std::env::temp_dir(), "fixed-denied")?;
            let mut opts = transcript(root.path(), false)?;
            let output = root.path().join(name);
            opts.output = output.clone();
            let result = allowance::fixed(&Run::new(root.path().into()), opts);
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), Some(reason));
            let proof = delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(proof["verified"], false);
            assert_eq!(proof["failure"], reason);
            assert_eq!(proof.get("seed").is_some(), seeded);
            assert!(proof.get("private_volume").is_none());
            assert_eq!(proof["maintenance_cases"], json!([]));
        }
        Ok(())
    }

    #[test]
    fn protected_images_survive_all_three_partial_copies_and_retries() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "retry-receipts")?;
        let opts = transcript(root.path(), false)?;
        let output = opts.output.clone();
        let result = offline_disk::replay(&Run::new(root.path().into()), opts);
        assert!(result.is_ok(), "{result:#?}");
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], true);
        assert_eq!(
            proof["scope"],
            "near-cap copy exhaustion on private APFS disk image"
        );
        check_seed_retirement(&output);
        assert_eq!(proof["private_volume"]["fixture"], "directory");
        assert_eq!(proof["negative_control"]["exit"], 101);
        assert_eq!(proof["maintenance_records"].as_array().unwrap().len(), 24);
        let cases = proof["maintenance_cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for (case, op) in cases.iter().zip(["backup", "restore", "compact"]) {
            assert_eq!(case["operation"], op);
            assert_eq!(case["failure"]["observation"]["partial_bytes"], oracle::MIB);
            assert_eq!(case["copy_headroom"], 8 * oracle::MIB);
            assert_eq!(case["free_after_copy"], 7 * oracle::MIB);
            assert_eq!(case["free_after_removal"], 96 * oracle::MIB);
            assert_eq!(
                case["retry"]["observation"]["existing_rejected"],
                op != "compact"
            );
            assert_eq!(case["full_source"]["observation"]["revision"], 212);
            assert_eq!(case["full_backup"]["observation"]["roots"], 64);
        }
        assert_eq!(fs::metadata(output.join("backup.wdb"))?.len(), COPY_BYTES);
        assert_eq!(
            fs::metadata(output.join("advanced.wdb"))?.len(),
            COPY_BYTES + 1
        );
        Ok(())
    }

    #[test]
    fn offline_namespace_rejects_bad_readiness_and_absent_scratch_before_release() -> Result<()> {
        for (line, reason) in [
            ("ready cleanup 5", "wrong APFS namespace boundary"),
            ("ready exchange bad", "invalid digit"),
            ("ready exchange 0", "invalid APFS namespace PID"),
            ("ready exchange 5", "in-place compaction scratch missing"),
        ] {
            let root = Scratch::new(&std::env::temp_dir(), "gate-rejection")?;
            let data = root.path();
            let binary = script(data, &format!("echo '{line}'\nexec /bin/sleep 3"));
            let source = data.join("original");
            fs::write(&source, "protected")?;
            let images = NamespaceImages {
                original_meta: fs::metadata(&source)?,
                source_hash: sha(&source)?,
                source,
                backup: data.join("copy"),
                backup_hash: String::new(),
                ballast: data.join("ballast"),
            };
            let mut f = runner(&binary, data, data, "unused");
            let mut proof = json!({"maintenance_records":[]});
            let err = namespace_pressure(
                &Run::new(data.into()),
                &mut f,
                &mut proof,
                data,
                &images,
                NamespacePhase::Exchange,
            )
            .err()
            .context("invalid gate accepted")?;
            assert!(format!("{err:#}").contains(reason), "{err:#}");
            assert!(f.processes.is_empty());
            assert_eq!(proof["maintenance_records"], json!([]));
            let campaign = data.join("exchange-child");
            assert!(!campaign.join("release").try_exists()?);
            assert!(!images.ballast.try_exists()?);
            let evidence = delivery::read_json(&campaign.join("evidence.json"))?;
            assert_eq!(evidence["passed"], false);
            assert_eq!(
                evidence["commands"][0]["supervision"]["cleanup_verified"],
                true
            );
            assert_eq!(fs::read(&images.source)?, b"protected");
        }
        Ok(())
    }

    #[test]
    fn offline_failed_seed_surfaces_both_command_and_inventory_failures() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "maintenance-rejection")?;
        let opts = transcript(root.path(), false)?;
        let output = opts.output.clone();
        script(root.path(), "ln -s ./missing alias\nexit 2");
        let result = run(&Run::new(root.path().into()), opts);
        assert!(result.is_err());
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], false);
        assert!(proof["failure"].is_string());
        assert_eq!(proof["inventory_failure"], "package symlink/reparse input");
        assert!(proof["artifact_sha256"].is_null());
        assert!(!output.join("seed").try_exists()?);
        Ok(())
    }

    #[test]
    fn failed_exchange_retries_without_retiring_the_earlier_scratch() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "exchange-receipts")?;
        let mut opts = transcript(root.path(), false)?;
        opts.namespace_enospc = true;
        let output = opts.output.clone();
        let result = offline_disk::replay(&Run::new(root.path().into()), opts);
        assert!(result.is_ok(), "{result:#?}");
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], true);
        assert_eq!(proof["scope"], "kernel ENOSPC at APFS compaction exchange");
        check_seed_retirement(&output);
        assert_eq!(proof["retry_mount"]["fixture"], "reopen");
        let case = &proof["maintenance_cases"][0];
        assert_eq!(case["exchange"]["stage"], "exchange");
        assert_eq!(case["scratch_preserved_after_remount"], true);
        assert_ne!(case["scratch_inode"], case["retried_inode"]);
        assert_ne!(case["original_inode"], case["retried_inode"]);
        assert_eq!(case["scratch_sha256"], sha(&output.join("backup.wdb"))?);
        assert_eq!(case["scratch_sha256"], sha(&output.join("scratch.wdb"))?);
        Ok(())
    }

    #[test]
    fn cleanup_checks_publication_while_ballast_stays_present() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "cleanup-receipts")?;
        let mut opts = transcript(root.path(), false)?;
        opts.cleanup_enospc = true;
        let output = opts.output.clone();
        let result = offline_disk::replay(&Run::new(root.path().into()), opts);
        assert!(result.is_ok(), "{result:#?}");
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], true);
        assert_eq!(
            proof["scope"],
            "APFS compaction cleanup after allocation reaches ENOSPC"
        );
        check_seed_retirement(&output);
        assert_eq!(proof["cleanup_mount"]["fixture"], "reopen");
        let case = &proof["maintenance_cases"][0];
        assert_eq!(case["cleanup"]["stage"], "cleanup");
        assert_eq!(case["advanced_with_ballast"], true);
        assert_eq!(case["scratch_absent_after_remount"], true);
        assert_ne!(case["old_inode"], case["canonical_inode"]);
        assert_eq!(case["canonical_sha256"], sha(&output.join("backup.wdb"))?);
        assert_eq!(
            fs::metadata(output.join("advanced.wdb"))?.len(),
            COPY_BYTES + 1
        );
        Ok(())
    }

    #[test]
    fn successful_exchange_at_capacity_cannot_count_as_refusal() -> Result<()> {
        let root = Scratch::new(&std::env::temp_dir(), "no-refusal")?;
        let mut opts = transcript(root.path(), true)?;
        opts.namespace_enospc = true;
        let output = opts.output.clone();
        let result = offline_disk::replay(&Run::new(root.path().into()), opts);
        assert_eq!(
            result.unwrap_err().to_string(),
            "APFS exchange completed at capacity without the required kernel ENOSPC"
        );
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["maintenance_cases"], json!([]));
        assert_eq!(
            proof["exchange_completed_at_capacity"]["observation"]["stage"],
            "exchange-completed"
        );
        assert_eq!(
            proof["exchange_completed_at_capacity"]["advanced_with_ballast"],
            true
        );
        Ok(())
    }
}

// The runner redirects only controller calls, never a production build.
// The ballast is one block. No path here represents a mount or a device.
#[cfg(all(test, target_os = "macos"))]
mod offline_disk {
    use super::*;
    use crate::support::Scratch;

    use crate::trace_process::Report;
    use std::cell::Cell;

    thread_local! {
        static TRANSCRIPT: Cell<bool> = const { Cell::new(false) };
        pub(super) static RESERVE: Cell<Option<fs::File>> = const { Cell::new(None) };
    }

    pub(super) fn replay(controller: &Run, opts: Options) -> Result<()> {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                TRANSCRIPT.set(false);
            }
        }
        assert!(!TRANSCRIPT.replace(true));
        let _reset = Reset;
        run(controller, opts)
    }

    // Keep the readiness gate as a supervised child. Reproduce the short
    // commands locally to avoid launching a separate process per state row.
    pub(super) fn feed(
        proof: &mut Value,
        output: &Path,
        argv: Vec<OsString>,
        cwd: &Path,
        label: &str,
        env: &BTreeMap<OsString, OsString>,
        any_exit: bool,
    ) -> Result<Report> {
        if !TRANSCRIPT.get() {
            return call(proof, output, argv, cwd, label, env, any_exit);
        }
        let fixture: Value = serde_json::from_str(include_str!("../tests/resource-oracles.json"))?;
        let source = fixture["source"].as_str().unwrap();
        let commands = proof["commands"].as_array_mut().unwrap();
        let pid = 1_000_000 + u32::try_from(commands.len())?;
        ensure!(cwd == output.join("runs") && argv.first() == Some(&path(output.join("fixture"))));
        ensure!(any_exit == (label == "ample-space-control"));
        let stdout = cwd.join(format!("{label}.stdout"));
        let mut bytes = Vec::new();
        if label == "near-cap-seed" {
            if output.ends_with("changed-manifest") {
                let manifest = output
                    .parent()
                    .unwrap()
                    .join("tools/resource-envelope/Cargo.toml");
                ensure!(fs::read(&manifest)? == b"Cargo.toml");
                fs::write(manifest, "different")?;
            }
            let seed = output.join("seed");
            ensure!(argv[1..] == [path(&seed)]);
            fs::create_dir(&seed)?;
            for (name, len) in [
                ("source.wdb", 66_154_496),
                ("backup.wdb", 63_074_304),
                ("restored.wdb", 0),
                ("compact.wdb", 0),
                ("rejected-backup.wdb", 0),
            ] {
                fs::File::create_new(seed.join(name))?.set_len(len)?;
            }
            for row in fixture["compound"]["native"].as_array().unwrap() {
                writeln!(bytes, "{row}")?;
            }
        } else {
            let [_, dir, image, mode, op, tail @ ..] = argv.as_slice() else {
                anyhow::bail!("missing phase arguments")
            };
            let data = Path::new(dir);
            ensure!(data.parent() == Some(output) && Path::new(image).parent() == Some(data));
            let mode = mode.to_str().unwrap();
            let op = op.to_str().unwrap();
            match label {
                "retry-exchange" => ensure!((mode, op) == ("namespace-failure-child", "0")),
                "ample-space-control" => ensure!((mode, op) == ("space-fail", "backup")),
                _ => ensure!(label == format!("{mode}-{op}")),
            }
            if op == "advanced-source" {
                ensure!(tail == ["changed"]);
            } else {
                ensure!(tail.is_empty());
            }
            let source_file = data.join("source.wdb");
            let backup = data.join("backup.wdb");
            let partial = if op == "compact" && !nt_mode() {
                data.join(".wdb-compact-local")
            } else {
                data.join(format!("failed-{op}.wdb"))
            };
            let expected = if mode == "space-check" {
                match op {
                    "retried-compact" if nt_mode() => "retry-compact.wdb",
                    "initial-source"
                    | "full-source"
                    | "retry-source"
                    | "cleaned-source"
                    | "advanced-source"
                    | "retried-compact"
                    | "full-source-backup"
                    | "full-source-restore"
                    | "full-source-compact" => "source.wdb",
                    "initial-backup"
                    | "full-backup"
                    | "final-backup"
                    | "cleaned-backup"
                    | "full-backup-backup"
                    | "full-backup-restore"
                    | "full-backup-compact" => "backup.wdb",
                    "full-scratch" | "retry-preserved-scratch" => ".wdb-compact-local",
                    "ample-space-backup" => "failed-backup.wdb",
                    "retried-backup" => "retry-backup.wdb",
                    "retried-restore" => "retry-restore.wdb",
                    _ => anyhow::bail!("unexpected check label {op}"),
                }
            } else {
                "source.wdb"
            };
            ensure!(Path::new(image) == data.join(expected));
            let row = match (mode, op) {
                ("space-check", _) | ("space-advance", "advanced") => {
                    ensure!(Path::new(image).is_file());
                    if mode == "space-advance" {
                        OpenOptions::new()
                            .append(true)
                            .open(&source_file)?
                            .write_all(b"X")?;
                    }
                    let state = if matches!(op, "advanced" | "advanced-source") {
                        "faults"
                    } else {
                        "inspect"
                    };
                    let mut row = fixture["compound"][state][0].clone();
                    row["phase"] = json!(format!("space_{op}"));
                    row["detail"] = json!({"fresh_process":true});
                    Some(row)
                }
                ("space-fail", "backup") if any_exit => {
                    ensure!(!data.join("ballast").exists());
                    fs::copy(&backup, &partial)?;
                    fs::write(
                        cwd.join(format!("{label}.stderr")),
                        "Result::unwrap_err() CompactionStats",
                    )?;
                    None
                }
                ("space-fail", "backup" | "restore" | "compact") => {
                    ensure!(data.join("ballast").exists() != owner_mode());
                    let (count, category, code) = if owner_mode() {
                        (8 * oracle::MIB, "Quota", 1295)
                    } else if plain() {
                        (8 * oracle::MIB, "DiskFull", 112)
                    } else {
                        (oracle::MIB, "DiskFull", 28)
                    };
                    fs::File::create_new(&partial)?.set_len(count)?;
                    Some(
                        json!({"stage":"fail","operation":op,"pid":pid,"error":14,"category":category,"raw":code,"native_operation":"Write","partial_bytes":count,"source_unchanged":true,"backup_unchanged":true}),
                    )
                }
                ("space-retry", "backup" | "restore" | "compact") => {
                    ensure!(!data.join("ballast").exists() && partial.exists());
                    let dest = if op == "compact" && !nt_mode() {
                        source_file
                    } else {
                        data.join(format!("retry-{op}.wdb"))
                    };
                    fs::copy(&backup, &dest)?;
                    Some(
                        json!({"stage":"retry","operation":op,"pid":pid,"partial_rejected":true,"existing_rejected":op!="compact" || nt_mode(),"partial_preserved":true,"matches_backup":true}),
                    )
                }
                ("space-retire", "backup" | "restore" | "compact") => {
                    fs::remove_file(partial)?;
                    if op != "compact" || nt_mode() {
                        fs::remove_file(data.join(format!("retry-{op}.wdb")))?;
                    }
                    Some(
                        json!({"stage":"retire","operation":op,"pid":pid,"owned_outputs_removed":true}),
                    )
                }
                ("namespace-failure-child", "0") if label == "retry-exchange" => {
                    use std::os::unix::fs::PermissionsExt;
                    ensure!(!data.join("ballast").exists());
                    let dest = data.join("replacement");
                    fs::copy(&backup, &dest)?;
                    fs::set_permissions(&dest, fs::Permissions::from_mode(0o640))?;
                    fs::rename(dest, source_file)?;
                    writeln!(bytes, "namespace compaction completed")?;
                    None
                }
                _ => anyhow::bail!("unexpected transcript phase {mode} {op}"),
            };
            if let Some(row) = row {
                writeln!(bytes, "{row}\n{}", oracle::completion(mode, source))?;
            }
        }
        fs::write(stdout, bytes)?;
        commands.push(json!({"transcript":label,"pid":pid}));
        write_proof(output, proof)?;
        Ok(Report {
            pid: Some(pid),
            exit: Some(if any_exit { 101 } else { 0 }),
            cleanup_verified: true,
            ..Report::default()
        })
    }

    pub(super) fn host_volume(root: &Path) -> Result<Value> {
        ensure!(root.is_dir());
        Ok(json!({"fixture":"host"}))
    }

    pub(super) fn with_volume(
        proof: &mut Value,
        output: &Path,
        _: &BTreeMap<OsString, OsString>,
        body: impl FnOnce(&mut Value, &Path) -> Result<()>,
    ) -> Result<()> {
        let dir = Scratch::new(output, "pressure-transcript")?;
        proof["private_volume"] = json!({"fixture":"directory"});
        body(proof, dir.path())
    }

    pub(super) fn remount(
        proof: &mut Value,
        _: &Path,
        _: &BTreeMap<OsString, OsString>,
    ) -> Result<Value> {
        ensure!(proof["private_volume"]["fixture"] == "directory");
        Ok(json!({"fixture":"reopen"}))
    }

    pub(super) fn fill(data: &Path, path: &Path, new: bool) -> Result<(u64, u64)> {
        ensure!(path == data.join("ballast"));
        if ntfs(data) {
            if !new {
                ensure!(plain() && path.metadata()?.len() == 4096);
                return Ok((4096, space(data)?));
            }
            ensure!(!data.join("copy-reserve").try_exists()?);
            let mut file = fs::File::create_new(path)?;
            file.write_all(&[42; 4096])?;
            if !data.ends_with("ntfs-short") {
                file.set_len(HEADROOM + 4096)?;
            }
            return Ok((file.metadata()?.len(), 0));
        }
        if new {
            // Preserve a view of the reserve across unlink for the headroom test.
            RESERVE.set(fs::File::open(data.join("copy-reserve")).ok());
            OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(path)?
                .write_all(&[42; 4096])?;
        }
        ensure!(fs::read(path)? == [42; 4096]);
        Ok((4096, 0))
    }

    pub(super) fn space(data: &Path) -> Result<u64> {
        ensure!(data.is_dir());
        if ntfs(data) && !plain() {
            let size = data.join("ballast").metadata()?.len();
            return Ok(HEADROOM + 4096 - size - u64::from(data.ends_with("ntfs-drift")));
        }
        if !data.join("ballast").exists() {
            return Ok(96 * oracle::MIB);
        }
        let mut available = 8 * oracle::MIB;
        for entry in fs::read_dir(data)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("failed-") || name.starts_with(".wdb-compact-") {
                available = available.saturating_sub(entry.metadata()?.len());
            }
        }
        Ok(available)
    }
}
#[cfg(all(test, target_os = "macos"))]
use offline_disk::{feed, fill as fixture_fill, space as fixture_fs};

#[cfg(all(test, target_os = "macos"))]
fn ntfs(data: &Path) -> bool {
    plain()
        || ["ntfs-short", "ntfs-exact", "ntfs-drift"]
            .iter()
            .any(|case| data.ends_with(case))
}

#[cfg(all(test, target_os = "macos"))]
use tests_local::{Offer, free_bytes};

#[cfg(all(test, target_os = "macos"))]
mod tests_local {
    use super::*;
    use crate::support::Scratch;
    use std::{cell::RefCell, collections::VecDeque, io};

    #[test]
    fn offline_truncation_needs_an_exact_copy_allowance() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "copy-truncate")?;
        for (case, reason) in [
            ("ntfs-exact", None),
            ("ntfs-short", Some("insufficient ballast")),
            ("ntfs-drift", Some("exact 8 MiB of copy headroom required")),
        ] {
            let data = scratch.path().join(case);
            fs::create_dir(&data)?;
            let path = data.join("ballast");
            let result = headroom(&data, &path);
            if let Some(reason) = reason {
                assert_eq!(result.unwrap_err().to_string(), reason);
            } else {
                assert_eq!(result.unwrap(), (HEADROOM + 4096, 0, HEADROOM));
            }
            assert_eq!(path.metadata()?.len(), 4096);
            assert_eq!(fs::read(path)?, [42; 4096]);
            assert!(!data.join("copy-reserve").try_exists()?);
        }
        Ok(())
    }

    #[test]
    fn copy_reserve_is_fully_written_before_fill_and_released_afterwards() -> Result<()> {
        use std::io::Read;
        let scratch = Scratch::new(&std::env::temp_dir(), "copy-reserve")?;
        let data = scratch.path();
        let measured = headroom(data, &data.join("ballast"))?;
        assert_eq!(measured, (4096, 0, 8 * oracle::MIB));
        assert!(!data.join("copy-reserve").try_exists()?);
        let mut file = offline_disk::RESERVE
            .take()
            .context("reserve missing at fill")?;
        assert_eq!(file.metadata()?.len(), 8 * oracle::MIB);
        let mut block = [0; 64 * 1024];
        for _ in 0..128 {
            file.read_exact(&mut block)?;
            assert!(block.iter().all(|&byte| byte == 0x4b));
        }
        Ok(())
    }

    #[derive(Default)]
    struct Steps {
        sizes: Vec<usize>,
        replies: VecDeque<i32>,
        space: VecDeque<u64>,
    }
    thread_local! {
        static INPUT: RefCell<Option<Steps>>= const { RefCell::new(None) };
    }
    pub(super) fn free_bytes(path: &Path) -> Result<u64> {
        INPUT.with_borrow_mut(|active| match active {
            Some(s) => s.space.pop_front().context("unplanned measurement"),
            None => free_space(path),
        })
    }
    pub(super) trait Offer {
        fn offer(&mut self, block: &[u8]) -> io::Result<usize>;
    }
    impl Offer for fs::File {
        fn offer(&mut self, block: &[u8]) -> io::Result<usize> {
            INPUT.with_borrow_mut(|active| {
                let Some(s) = active else {
                    return self.write(block);
                };
                s.sizes.push(block.len());
                let reply = s
                    .replies
                    .pop_front()
                    .ok_or_else(|| io::Error::other("unplanned write"))?;
                if reply < 0 {
                    return Err(io::Error::from_raw_os_error(-reply));
                }
                self.write(&block[..reply as usize])
            })
        }
    }

    fn trial(replies: &[i32], errno: i32) -> (Result<(u64, u64)>, Vec<usize>, Vec<u8>) {
        struct Guard;
        impl Drop for Guard {
            fn drop(&mut self) {
                INPUT.take();
            }
        }
        let scratch = Scratch::new(&std::env::temp_dir(), "ballast-blocks").unwrap();
        let ballast = scratch.path().join("ballast");
        let _guard = Guard;
        INPUT.replace(Some(Steps {
            replies: replies.iter().copied().collect(),
            space: [12288, 4096].into(),
            ..Steps::default()
        }));
        let status = bounded_fill_with_sync(scratch.path(), &ballast, true, |_| {
            if errno == 0 {
                Ok(())
            } else {
                Err(io::Error::from_raw_os_error(errno))
            }
        });
        (
            status,
            INPUT.take().unwrap().sizes,
            fs::read(&ballast).unwrap(),
        )
    }

    #[test]
    fn offline_ballast_sync_refusal_requires_a_new_cluster_probe() {
        let full = libc::ENOSPC;
        for errno in [0, full] {
            let (result, sizes, bytes) = trial(&[4096, -full, 4096, -full, -full], errno);
            assert!(
                result.is_ok(),
                "confirmed ballast refusal failed: {result:?}"
            );
            assert_eq!(result.unwrap(), (8192, 4096));
            let mut expected = vec![65536, 65536, 4096, 4096];
            if errno == full {
                expected.push(4096);
            }
            assert_eq!(sizes, expected);
            assert_eq!(bytes, vec![0x5a; 8192]);
        }
    }

    #[test]
    fn offline_ballast_rejects_zero_progress_other_errors_and_successful_retry() {
        let full = libc::ENOSPC;
        for reply in [0, -libc::EIO] {
            let (out, sizes, bytes) = trial(&[reply], 0);
            assert!(out.is_err(), "unexpected ballast response accepted");
            assert!(
                out.unwrap_err()
                    .to_string()
                    .contains("unexpected ballast write")
            );
            assert_eq!(sizes, [65536]);
            assert!(bytes.is_empty());
        }
        let (out, sizes, bytes) = trial(&[-full, -full, 4096], full);
        assert!(
            out.unwrap_err()
                .to_string()
                .contains("did not confirm exhaustion")
        );
        assert_eq!(sizes, [65536, 4096, 4096]);
        assert_eq!(bytes.len(), 4096);
        let (out, sizes, bytes) = trial(&[-full, -full], libc::EIO);
        assert_eq!(out.unwrap_err().to_string(), "sync exhausted ballast");
        assert_eq!(sizes, [65536, 4096]);
        assert!(bytes.is_empty());
    }
}

// Only controller observations are scripted. No volume is mounted and
// the state is private to this test thread. All files remain below its root.
#[cfg(all(test, target_os = "macos"))]
use allowance::{QuotaInput, nt_mode, owner_mode, plain, style};
#[cfg(all(test, target_os = "macos"))]
mod allowance {
    use super::*;
    use std::cell::{Cell, RefCell};

    thread_local! {
        static PLAIN: Cell<bool> = const {Cell::new(false)};
        static SAMPLE: Cell<Option<bool>>=const{Cell::new(None)};
        static FILES: RefCell<Vec<String>>=const{RefCell::new(vec![])};
    }
    pub(super) fn replay(run: &Run, opts: Options, drift: bool) -> (Result<()>, Vec<String>) {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                SAMPLE.set(None);
            }
        }
        assert_eq!(SAMPLE.replace(Some(drift)), None);
        let _guard = Reset;
        let result = offline_disk::replay(run, opts);
        (result, FILES.take())
    }
    pub(super) fn plain() -> bool {
        PLAIN.get()
    }
    pub(super) fn nt_mode() -> bool {
        plain() || owner_mode()
    }
    pub(super) fn fixed(run: &Run, opts: Options) -> Result<()> {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                PLAIN.set(false);
            }
        }
        assert!(!PLAIN.replace(true));
        let _reset = Reset;
        offline_disk::replay(run, opts)
    }
    pub(super) fn owner_mode() -> bool {
        SAMPLE.get().is_some()
    }
    pub(super) fn style() -> Profile {
        if nt_mode() { Profile::Ntfs } else { PROFILE }
    }
    pub(super) struct Owner(PathBuf);
    impl Owner {
        pub(super) fn verify(&self, file: &Path) -> Result<()> {
            ensure!(file.parent() == Some(&self.0) && file.is_file());
            FILES.with_borrow_mut(|rows| {
                rows.push(file.file_name().unwrap().to_str().unwrap().to_owned())
            });
            Ok(())
        }
    }
    pub(super) struct QuotaInput {
        pub(super) owner: Owner,
    }
    impl QuotaInput {
        pub(super) fn setup(
            fixture: &mut Fixture<'_>,
            proof: &mut Value,
            data: &Path,
            source: &Path,
            backup: &Path,
        ) -> Result<Self> {
            ensure!(
                owner_mode()
                    && data.parent() == Some(fixture.output)
                    && source.is_file()
                    && backup.is_file()
            );
            fixture.profile = Profile::NtfsQuota(1295);
            proof["simulated_owner"] = json!(true);
            proof["allowance_steps"] = json!([]);
            Ok(Self {
                owner: Owner(data.to_owned()),
            })
        }
        pub(super) fn free(data: &Path) -> Result<u64> {
            let mut free = 96 * oracle::MIB;
            for op in ["backup", "restore", "compact"] {
                let path = data.join(format!("failed-{op}.wdb"));
                if path.exists() {
                    free -= path.metadata()?.len();
                }
            }
            // Change only the physical reading after the two fresh opens.
            if SAMPLE.get() == Some(true)
                && data
                    .parent()
                    .unwrap()
                    .join("runs/space-check-full-backup-backup.stdout")
                    .is_file()
            {
                free += 1;
            }
            Ok(free)
        }
        pub(super) fn limit(
            &self,
            _: &Fixture<'_>,
            proof: &mut Value,
            label: &str,
            bytes: u64,
        ) -> Result<()> {
            ensure!(bytes == 8388608);
            proof["allowance_steps"]
                .as_array_mut()
                .unwrap()
                .push(json!(label));
            Ok(())
        }
        pub(super) fn probe_full(
            &self,
            _: &Fixture<'_>,
            proof: &mut Value,
            data: &Path,
            op: &str,
        ) -> Result<()> {
            ensure!(Self::free(data)? == 88 * oracle::MIB);
            proof["allowance_steps"]
                .as_array_mut()
                .unwrap()
                .push(json!(format!("probe-{op}")));
            Ok(())
        }
        pub(super) fn raise(
            &self,
            _: &Fixture<'_>,
            proof: &mut Value,
            data: &Path,
            op: &str,
        ) -> Result<()> {
            ensure!(data == self.owner.0 && !data.join("ballast").exists());
            proof["allowance_steps"]
                .as_array_mut()
                .unwrap()
                .push(json!(format!("raise-{op}")));
            Ok(())
        }
    }
}

// Standalone inputs for the native owner's limit, space and reopen checks.
// The fixture can neither start account tools nor request a real volume.
#[cfg(all(test, target_os = "macos"))]
use crate::windows_volume::Capacity;
#[cfg(all(test, target_os = "macos"))]
mod ntfs_reply {
    use super::*;
    pub(super) struct Owner {
        pub(super) account: String,
    }
    impl OwnerQuota {
        pub(super) fn tool(
            _: &Fixture<'_>,
            proof: &mut Value,
            tool: &str,
            label: &str,
            args: &[OsString],
        ) -> Result<()> {
            let args = args.iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>();
            proof["commands"]
                .as_array_mut()
                .unwrap()
                .push(json!([label, tool, args]));
            ensure!(label != "refuse", "quota modification denied");
            Ok(())
        }

        pub(super) fn create_probe(
            &self,
            fixture: &mut Fixture<'_>,
            proof: &mut Value,
            data: &Path,
            label: &str,
        ) -> Result<PathBuf> {
            ensure!(data == fixture.output);
            proof["probe"] = json!(label);
            ensure!(label != "quota-full-missing", "quota probe unavailable");
            let path = data.join("quota-probe");
            fs::File::create_new(&path)?;
            Ok(path)
        }
    }
    pub(super) fn physical_space(data: &Path) -> Result<u64> {
        Ok(fs::metadata(data.join("free"))?.len())
    }
    pub(super) fn exhaust(path: &Path, limit: u64) -> Result<(i32, u64)> {
        ensure!(limit == oracle::MIB && path.is_file());
        if path.with_file_name("vanished").exists() {
            fs::remove_file(path)?;
        }
        Ok((1295, 0))
    }
    pub(super) fn host_volume(output: &Path) -> Result<Value> {
        ensure!(!output.ends_with("host-refused"), "host volume unavailable");
        Ok(json!({"fixture":"NTFS host"}))
    }
    pub(super) fn with_volume(
        proof: &mut Value,
        output: &Path,
        env: &BTreeMap<OsString, OsString>,
        cap: Capacity,
        body: impl FnOnce(&mut Value, &Path) -> Result<()>,
    ) -> Result<()> {
        ensure!(matches!(cap, Capacity::Maintenance));
        ensure!(
            !output.ends_with("volume-refused"),
            "private volume unavailable"
        );
        offline_disk::with_volume(proof, output, env, body)
    }
}

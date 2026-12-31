#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn relocation_rejects_nonregular_fixture_before_running_any_external_step() {
        let temp =
            crate::support::Scratch::new(&std::env::temp_dir(), "incomplete-fixtures").unwrap();
        let root = temp.path();
        let run = Run::new(root.into());
        let package = root.join("package");
        let inputs = root.join("fixtures");
        fs::create_dir(&package).unwrap();
        fs::create_dir(&inputs).unwrap();
        // The library is only a fingerprinted payload. A directory at the
        // mandatory source path prevents compilation and command dispatch.
        let library = package.join("libweekend_db.so");
        fs::write(&library, b"payload").unwrap();
        let source = "b".repeat(40);
        let manifest = json!({"verified":true,"source":source,"source_id":source,"features":"crdt,replication","sha256":crate::delivery::inventory(&package).unwrap()});
        fs::write(package.join("manifest.json"), manifest.to_string()).unwrap();
        let before = inventory(&package).unwrap();
        assert_eq!(before.len(), 2);
        fs::create_dir(inputs.join("faults.c")).unwrap();
        for name in ["consumer.c", "consumer.odin", "consumer_posix.odin"] {
            fs::write(inputs.join(name), name).unwrap();
        }
        for (name, odin) in [("c", None), ("odin", Some(root))] {
            let output = fresh(&root.join(name)).unwrap();
            let rejected =
                exercise_package(&run, output.clone(), &package, &inputs, false, false, odin)
                    .unwrap_err();
            assert!(
                rejected.to_string().contains("nonregular fault fixture"),
                "{rejected}"
            );
            assert_eq!(
                inventory(&output.join("relocated-package")).unwrap(),
                before
            );
            assert_eq!(inventory(&package).unwrap(), before);
            for f in fixture_sources(odin.is_some()) {
                if *f != "faults.c" {
                    assert_eq!(
                        fs::read_to_string(output.join("inputs").join(f)).unwrap(),
                        *f
                    );
                }
            }
            let record = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(record["verified"], false);
            assert_eq!(record["commands"], json!([]));
            assert_eq!(record["owned_resources_absent"], true);
        }
    }
    #[test]
    fn phase_log_requires_one_complete_observation() {
        let row = r#"{"reopened":4,"retained_revision":2}"#;
        assert_eq!(
            phase_observation(&format!("library ready\n{row}\nfinished")).unwrap(),
            json!({"reopened":4,"retained_revision":2})
        );
        for bad in [
            "library ready".to_string(),
            format!("{row}\n{row}"),
            "{".into(),
        ] {
            assert!(phase_observation(&bad).is_err());
        }
    }
    #[test]
    fn cleanup_transcripts_distinguish_exact_names_from_similar_leftovers() {
        let name = format!("weekend-delivered-faults-{}", "f".repeat(32));
        let volume = format!("{name}-data");
        for (vol, container_left, volume_left, clean) in [
            (None, false, false, true),
            (Some(volume.as_str()), false, false, true),
            (Some(volume.as_str()), true, false, false),
            (Some(volume.as_str()), false, true, false),
        ] {
            let mut commands = Vec::new();
            let status = cleanup_with(&name, vol, |args, label, allowed| {
                commands.push(label.to_string());
                assert_eq!(args[0], "docker");
                Ok(match label {
                    "remove-container" | "remove-volume" => {
                        assert_eq!(allowed, [0, 1]);
                        assert_eq!(
                            args.last().unwrap(),
                            if label == "remove-container" {
                                &name
                            } else {
                                &volume
                            }
                        );
                        String::new()
                    }
                    "container-absence" if container_left => name.clone(),
                    "volume-absence" if volume_left => volume.clone(),
                    "container-absence" | "volume-absence" => {
                        format!("{name}-other\n{volume}-other")
                    }
                    _ => panic!("unexpected cleanup step"),
                })
            });
            assert_eq!(status.unwrap(), clean);
            if vol.is_some() {
                assert_eq!(
                    commands,
                    [
                        "remove-container",
                        "remove-volume",
                        "container-absence",
                        "volume-absence"
                    ]
                );
            } else {
                assert_eq!(commands, ["remove-container", "container-absence"]);
            }
        }
        for (candidate, vol) in [("unowned", None), (&*name, Some("other"))] {
            assert!(cleanup_with(candidate, vol, |_, _, _| panic!("unexpected dispatch")).is_err());
        }
    }

    #[test]
    fn command_log_preserves_allowed_exit_pid_and_incomplete_retirement() {
        let temp = crate::support::Scratch::new(&env::temp_dir(), "fault-report").unwrap();
        let root = temp.path();
        let out = fresh(&root.join("trial")).unwrap();
        assert!(fresh(&out).is_err());
        let mut c = Campaign::new(root, out.clone()).unwrap();
        assert!(last_phase_pid(&c).is_err());
        assert_eq!(
            c.ok(v(&["/bin/sh", "-c", "printf first"]), "first", 5.)
                .unwrap(),
            "first"
        );
        let pid = last_phase_pid(&c).unwrap();
        assert!(pid > 0);
        assert_eq!(
            c.call(
                v(&["/bin/sh", "-c", "printf second; exit 2"]),
                "second",
                5.,
                None,
                &[2]
            )
            .unwrap(),
            "second"
        );
        assert_ne!(pid, last_phase_pid(&c).unwrap());
        assert!(c.ok(v(&["/bin/sh", "-c", "exit 2"]), "denied", 5.).is_err());
        let err = finish(c, Ok(()), Ok(false)).unwrap_err();
        assert!(err.to_string().contains("resources remain"));
        let report = crate::delivery::read_json(&out.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], false);
        assert_eq!(report["owned_resources_absent"], false);
        assert_eq!(report["commands"].as_array().unwrap().len(), 3);
        assert_eq!(report["commands"][0]["outcome"]["pid"], pid);
        assert_eq!(report["commands"][1]["outcome"]["returncode"], 2);
        assert_eq!(report["commands"][2]["label"], "denied");
        let valid = fresh(&root.join("valid")).unwrap();
        assert!(
            finish(
                Campaign::new(root, valid.clone()).unwrap(),
                Ok(()),
                Ok(true)
            )
            .is_ok()
        );
        let report = crate::delivery::read_json(&valid.join("evidence.json")).unwrap();
        assert_eq!(report["verified"], true);
        assert_eq!(report["owned_resources_absent"], true);
    }

    #[test]
    fn staged_runner_tracks_the_exact_lock_and_rejects_untracked_sources() {
        let temp = crate::support::Scratch::new(&env::temp_dir(), "runner-sources").unwrap();
        let root = temp.path();
        let (ctx, _) = crate::source_archive::tests_workloads::frozen(root);
        fs::create_dir_all(root.join("xtask/src")).unwrap();
        fs::write(root.join("xtask/src/main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("Cargo.lock"), "locked").unwrap();
        assert!(
            std::process::Command::new("git")
                .current_dir(root)
                .env_clear()
                .envs(&ctx.env)
                .args(["add", "xtask", "Cargo.lock"])
                .status()
                .unwrap()
                .success()
        );
        let output = root.join("copy");
        assert!(stage_runner(root, &output).is_ok());
        assert_eq!(fs::read(output.join("Cargo.lock")).unwrap(), b"locked");
        assert_eq!(
            fs::read(output.join("xtask/src/main.rs")).unwrap(),
            b"fn main() {}"
        );
        assert!(stage_runner(root, &output).is_err());
        fs::write(root.join("xtask/src/untracked.rs"), "untracked").unwrap();
        assert!(stage_runner(root, &root.join("rejected")).is_err());
        assert!(!root.join("rejected/xtask/src/untracked.rs").exists());
    }

    #[test]
    fn rejected_image_records_the_exact_input_without_starting_a_worker() {
        let temp = crate::support::Scratch::new(&env::temp_dir(), "fault-source").unwrap();
        let root = temp.path();
        let (ctx, revision) = crate::source_archive::tests_workloads::frozen(root);
        let package = root.join("package");
        fs::create_dir(&package).unwrap();
        fs::write(package.join("libweekend_db.so"), b"fixture").unwrap();
        let manifest = json!({"verified":true,"source":revision,"source_id":revision,"features":"crdt,replication","sha256":crate::delivery::inventory(&package).unwrap()});
        fs::write(package.join("manifest.json"), manifest.to_string()).unwrap();
        for label in ["native", "delivered"] {
            let output = root.join(label);
            // A tag is rejected locally. No image is inspected or launched.
            let image = "offline:tag".to_string();
            let task = if label == "native" {
                Task::Native(Native {
                    source: revision.clone(),
                    image,
                    output: Some(output.clone()),
                })
            } else {
                Task::Delivered(Delivered {
                    package: Some(package.clone()),
                    output: output.clone(),
                    image,
                    macos: false,
                    apfs_full: false,
                    odin: None,
                    worker: false,
                })
            };
            let err = run(&ctx, task).unwrap_err();
            assert!(err.to_string().contains("immutable already-local"), "{err}");
            let proof = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(proof["verified"], false);
            assert_eq!(proof["owned_resources_absent"], true);
            assert_eq!(
                proof["commands"].as_array().unwrap().len(),
                usize::from(label == "native")
            );
            assert!(proof.get("container").is_none());
        }
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn relocated_package_rejects_a_failed_build_before_running_a_consumer() {
        let temp = crate::support::Scratch::new(&env::temp_dir(), "relocated-source").unwrap();
        let root = temp.path();
        let (ctx, source) = crate::source_archive::tests_workloads::frozen(root);
        let package = root.join("package");
        let inputs = root.join("tools/delivered-faults");
        fs::create_dir(&package).unwrap();
        fs::create_dir_all(&inputs).unwrap();
        let library = package.join("libweekend_db.dylib");
        fs::write(&library, b"fixture").unwrap();
        let manifest = json!({"verified":true,"source":source,"source_id":source,"features":"crdt,replication","sha256":crate::delivery::inventory(&package).unwrap()});
        fs::write(package.join("manifest.json"), manifest.to_string()).unwrap();
        for name in ["consumer.c", "faults.c"] {
            fs::write(
                inputs.join(name),
                "#error intentionally incomplete fixture\n",
            )
            .unwrap();
        }
        let output = root.join("result");
        let opts = Delivered {
            package: Some(package.clone()),
            output: output.clone(),
            image: String::new(),
            macos: true,
            apfs_full: false,
            odin: None,
            worker: false,
        };
        let err = delivered(&ctx, opts).unwrap_err();
        assert!(err.to_string().contains("build-shim"), "{err}");
        let evidence = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(evidence["verified"], false);
        assert_eq!(evidence["source"], source);
        assert_eq!(evidence["runner_source"], source);
        assert_eq!(
            evidence["inputs_sha256"],
            json!(inventory(&inputs).unwrap())
        );
        assert_eq!(
            evidence["package_manifest_sha256"],
            sha(&package.join("manifest.json")).unwrap()
        );
        assert_eq!(evidence["library_sha256"], sha(&library).unwrap());
        assert_eq!(evidence["consumer_language"], "C");
        assert_eq!(evidence["filesystem"], "apfs");
        assert!(evidence.get("results").is_none());
        let labels = evidence["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["label"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(labels, ["runner-source", "kernel", "cc", "build-shim"]);
        assert_eq!(
            inventory(&package).unwrap(),
            inventory(&output.join("relocated-package")).unwrap()
        );
    }

    fn seed(root: &Path) -> Result<(PathBuf, PathBuf, PathBuf)> {
        let package = root.join("package");
        let inputs = root.join("tools/delivered-faults");
        fs::create_dir_all(&inputs)?;
        fs::create_dir(&package)?;
        fs::write(package.join("libweekend_db.so"), "library")?;
        let source = "a".repeat(40);
        let manifest = json!({"verified":true,"source":source,"source_id":source,
            "features":"crdt,replication","sha256":crate::delivery::inventory(&package)?});
        fs::write(package.join("manifest.json"), manifest.to_string())?;
        for name in [
            "consumer.odin",
            "consumer_posix.odin",
            "consumer.c",
            "faults.c",
        ] {
            fs::write(inputs.join(name), name)?;
        }
        let odin = root.join("fixture-compiler");
        fs::write(&odin, "compiler")?;
        Ok((package, inputs, odin))
    }

    #[test]
    fn native_archive_requires_both_marker_and_stable_overlay_before_retirement() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "native-transcript")?;
        let root = tmp.path();
        fs::create_dir(root.join("examples"))?;
        let overlay = root.join("examples/native_faults.rs");
        fs::write(&overlay, "current driver")?;
        let source = "a".repeat(40);
        for (case, reason) in [
            ("native", None),
            ("partial", Some("missing completion marker")),
            ("drift", Some("source changed")),
        ] {
            let output = root.join(case);
            let result = simulated::with(case, || {
                run(
                    &Run::new(root.into()),
                    Task::Native(Native {
                        source: source.clone(),
                        image: format!("sha256:{}", "d".repeat(64)),
                        output: Some(output.clone()),
                    }),
                )
            });
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), reason);
            let proof = crate::delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(proof["engine_source"], source);
            assert_eq!(
                proof["source_archive_sha256"],
                sha(&output.join("source.tar"))?
            );
            assert_eq!(
                proof["driver_overlay"]["examples/native_faults.rs"],
                sha(&overlay)?
            );
            assert_eq!(
                proof["source_files_sha256"]["examples/native_faults.rs"],
                sha(&overlay)?
            );
            assert_eq!(proof["owned_resources_absent"], true);
            assert_eq!(proof["verified"], reason.is_none());
            for flag in ["completion_marker", "source_stable"] {
                assert_eq!(proof[flag].as_bool(), reason.is_none().then_some(true));
            }
            let commands = proof["commands"].as_array().unwrap();
            assert_eq!(
                commands
                    .iter()
                    .map(|c| c["label"].as_str().unwrap())
                    .collect::<Vec<_>>(),
                [
                    "source",
                    "image",
                    "archive",
                    "extract",
                    "faults",
                    "remove-container",
                    "container-absence"
                ]
            );
            let command = commands[4]["command"].as_array().unwrap();
            assert_eq!(command[4], commands[5]["command"][3]);
            for flag in [
                "--pull=never",
                "--network=none",
                "--memory=2g",
                "--pids-limit=256",
                "/faults:rw,size=8m,mode=755",
            ] {
                assert!(command.contains(&json!(flag)));
            }
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn apple_seed(root: &Path) -> Result<(PathBuf, PathBuf)> {
        let (package, inputs, _) = seed(root)?;
        fs::rename(
            package.join("libweekend_db.so"),
            package.join("libweekend_db.dylib"),
        )?;
        let manifest = package.join("manifest.json");
        let mut info = crate::delivery::read_json(&manifest)?;
        fs::remove_file(&manifest)?;
        info["sha256"] = json!(crate::delivery::inventory(&package)?);
        fs::write(manifest, info.to_string())?;
        fs::write(root.join("Cargo.toml"), "source")?;
        Ok((package, inputs))
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn apple_worker_distinguishes_no_volume_from_unretired_volume() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "apple-retirement")?;
        let root = tmp.path();
        let (package, inputs) = apple_seed(root)?;
        for (case, failure, retired) in [
            ("full", None, true),
            ("failed-detach", Some("fixture detach refused"), false),
            ("refused-host", Some("fixture host refused"), true),
            ("apple-disabled-drift", Some("binary changed"), true),
            (
                "apple-shim-drift",
                Some("original fault fixture changed"),
                true,
            ),
        ] {
            let output = fresh(&root.join(case))?;
            let mode = if case.starts_with("apple-") {
                case
            } else {
                "apple"
            };
            let result = simulated::with(mode, || {
                exercise_package(
                    &Run::new(root.into()),
                    output.clone(),
                    &package,
                    &inputs,
                    true,
                    true,
                    None,
                )
            });
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), failure);
            let proof = crate::delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(proof["verified"], failure.is_none());
            assert_eq!(proof["owned_resources_absent"], retired);
            let volume = output.join("apfs-exhaustion/volume");
            assert_eq!(volume.exists(), case != "refused-host");
            assert_eq!(volume.join("attached").exists(), !retired);
            assert_eq!(volume.join("owned.dmg").exists(), !retired);
            let apfs = &proof["apfs_exhaustion"];
            if case != "refused-host" {
                assert_eq!(apfs["volume_cleanup"]["verified"], retired);
                assert_eq!(apfs["verified"], retired);
                assert_eq!(apfs["phases"]["full"]["retained_revision"], 2);
            }
            if failure.is_none() {
                assert_eq!(proof["results"].as_array().unwrap().len(), 6);
            }
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn apple_worker_records_five_modes_without_linux_loader_flags() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "apple-transcript")?;
        let root = tmp.path();
        let (package, inputs) = apple_seed(root)?;
        let output = fresh(&root.join("native"))?;
        let result = simulated::with("apple", || {
            exercise_package(
                &Run::new(root.into()),
                output.clone(),
                &package,
                &inputs,
                true,
                false,
                None,
            )
        });
        assert_eq!(result.err().map(|e| format!("{e:#}")), None);
        let proof = crate::delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], true);
        assert_eq!(proof["filesystem"], "apfs");
        assert_eq!(proof["runner_source"], "a".repeat(40));
        assert_eq!(
            proof["runner_sources_sha256"]["Cargo.toml"],
            sha(&root.join("Cargo.toml"))?
        );
        assert_eq!(proof["results"].as_array().unwrap().len(), 5);
        assert!(proof.get("tmpfs_exhaustion").is_none());
        assert!(!observes_library("tool[1] <id> /a", Path::new("/a"), true));

        let drift = fresh(&root.join("drift"))?;
        let result = simulated::with("apple-drift", || {
            exercise_package(
                &Run::new(root.into()),
                drift.clone(),
                &package,
                &inputs,
                true,
                false,
                None,
            )
        });
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("runner sources changed")
        );
        let proof = crate::delivery::read_json(&drift.join("evidence.json"))?;
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["failure"], "runner sources changed");
        Ok(())
    }

    #[test]
    fn delivered_worker_records_six_modes_and_separate_full_reopen() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "worker-transcript")?;
        let root = tmp.path();
        let (package, inputs, odin) = seed(root)?;
        for (language, compiler, code) in [("C", None, -6), ("Odin", Some(odin.as_path()), 65)] {
            let out = fresh(&root.join(language))?;
            let trial = simulated::with("valid", || {
                exercise_package(
                    &Run::new(root.into()),
                    out.clone(),
                    &package,
                    &inputs,
                    false,
                    false,
                    compiler,
                )
            });
            assert!(trial.is_ok(), "{trial:?}");
            let proof = crate::delivery::read_json(&out.join("evidence.json"))?;
            assert_eq!(proof["verified"], true);
            assert_eq!(proof["consumer_language"], language);
            assert_eq!(proof["disabled_injector"]["returncode"], code);
            assert_eq!(proof["binary_sha256"].as_object().unwrap().len(), 3);
            let rows = proof["results"].as_array().unwrap();
            assert_eq!(rows.len(), 6);
            assert_eq!(proof["odin"].is_object(), language == "Odin");
            if let Some(compiler) = compiler {
                assert_eq!(proof["odin"]["compiler_sha256"], sha(compiler)?);
            }
            for (i, r) in rows.iter().enumerate() {
                assert_eq!(r["mode"], i);
                assert_eq!(r["retained_revision"], 2);
                assert_eq!(r["reopened"], [4, 3, 4, 4, 3, 3][i]);
            }
            let full = &proof["tmpfs_exhaustion"];
            assert_eq!(full["verified"], true);
            assert_eq!(full["full_reopen"]["reopened"], 3);
            assert_eq!(full["available_kib_after_ballast"], 8192);
            assert_ne!(full["full_sha256"], full["retry_sha256"]);
            for (name, bytes) in [("tmpfs-full.wdb", "old"), ("tmpfs-retry.wdb", "new")] {
                assert_eq!(
                    fs::read_to_string(out.join(name)).as_deref().ok(),
                    Some(bytes)
                );
            }
        }
        Ok(())
    }

    #[test]
    fn delivered_worker_rejects_inconsistent_recovery_and_pressure() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "bad-worker")?;
        let root = tmp.path();
        let (package, inputs, _) = seed(root)?;
        for (case, reason) in [
            ("space", "tmpfs still has available space"),
            ("disabled-drift", "binary changed"),
            ("shim-drift", "original fault fixture changed"),
            ("binary-drift", "binary changed"),
            ("seed-drift", "original fault fixture changed"),
            ("same", "full-space reopen process or loader mismatch"),
            (
                "changed",
                "full-space reopen changed database bytes or free space",
            ),
            ("bound", "ballast removal did not restore headroom"),
            ("loader", "loader/injector mismatch"),
            ("retry", "retried or archived database bytes"),
            (
                "diagnostic",
                "disabled injector did not fail at ABI status assertion",
            ),
        ] {
            let out = fresh(&root.join(case))?;
            let result = simulated::with(case, || {
                exercise_package(
                    &Run::new(root.into()),
                    out.clone(),
                    &package,
                    &inputs,
                    false,
                    false,
                    None,
                )
            });
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), Some(reason));
            let proof = crate::delivery::read_json(&out.join("evidence.json"))?;
            assert_eq!(proof["verified"], false);
            assert_eq!(proof["failure"], reason);
        }
        Ok(())
    }

    #[test]
    fn offline_device_worker_runs_only_once_in_an_owned_directory() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "worker-private")?;
        let root = tmp.path();
        let (_, inputs, _) = seed(root)?;
        fs::rename(inputs, root.join("inputs"))?;
        let out = root.join("output");
        let trial = || {
            simulated::with("linux-worker", || {
                worker(&Run::new(root.into()), &out, None)
            })
        };
        let result = trial();
        assert!(result.is_ok(), "{result:?}");
        let before = fs::read(out.join("evidence.json"))?;
        let proof: Value = serde_json::from_slice(&before)?;
        assert_eq!(proof["verified"], true);
        assert_eq!(proof["consumer_language"], "C");
        assert_eq!(proof["results"].as_array().map(Vec::len), Some(6));
        let second = trial();
        assert_eq!(
            second.err().map(|e| e.to_string()).as_deref(),
            Some("output already exists")
        );
        assert_eq!(fs::read(out.join("evidence.json"))?, before);
        Ok(())
    }

    #[test]
    fn delivered_worker_dispatch_checks_platform_then_refuses_existing_output() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "worker-reuse")?;
        let root = tmp.path();
        let opts = Delivered {
            package: None,
            output: root.into(),
            image: format!("sha256:{}", "d".repeat(64)),
            macos: false,
            apfs_full: false,
            worker: true,
            odin: None,
        };
        let result = simulated::with("reuse", || {
            run(&Run::new(root.into()), Task::Delivered(opts))
        });
        let reason = if cfg!(target_os = "linux") {
            "output already exists"
        } else {
            "delivered Docker worker requires Linux"
        };
        assert_eq!(result.err().map(|e| e.to_string()).as_deref(), Some(reason));
        assert_eq!(fs::read_dir(root)?.count(), 0);
        Ok(())
    }

    #[test]
    fn delivered_host_checks_relocated_receipt_then_retires_both_resources() -> Result<()> {
        let tmp = crate::support::Scratch::new(&env::temp_dir(), "host-transcript")?;
        let root = tmp.path();
        let (package, _, odin) = seed(root)?;
        fs::create_dir(root.join("xtask"))?;
        fs::write(root.join("xtask/build.rs"), "source")?;
        fs::write(root.join("Cargo.lock"), "locked")?;
        for (case, reason) in [
            ("C", None),
            ("Odin", None),
            ("artifact", Some("copied proof mismatch")),
            ("short", Some("missing cases")),
            ("full", Some("missing tmpfs exhaustion reopen evidence")),
            ("compiler", Some("Odin compiler identity changed")),
        ] {
            let output = root.join(case);
            let opts = Delivered {
                package: Some(package.clone()),
                output: output.clone(),
                image: format!("sha256:{}", "d".repeat(64)),
                macos: false,
                apfs_full: false,
                worker: false,
                odin: matches!(case, "Odin" | "compiler").then(|| odin.clone()),
            };
            let result = simulated::with(case, || delivered(&Run::new(root.into()), opts));
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), reason);
            let proof = crate::delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(proof["verified"], reason.is_none());
            assert_eq!(proof["owned_resources_absent"], true);
            let expected = if matches!(case, "Odin" | "compiler") {
                vec!["consumer.odin", "consumer_posix.odin", "faults.c"]
            } else {
                vec!["consumer.c", "faults.c"]
            };
            let inputs = proof["inputs_sha256"].as_object().unwrap();
            assert_eq!(inputs.len(), expected.len());
            for name in expected {
                assert_eq!(
                    inputs[name],
                    sha(&root.join("tools/delivered-faults").join(name))?
                );
            }
            assert_eq!(
                proof["result_evidence_sha256"].is_string(),
                reason.is_none()
            );
            let commands = proof["commands"].as_array().unwrap();
            let labels = commands
                .iter()
                .map(|c| c["label"].as_str().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(
                labels,
                [
                    "image",
                    "create-volume",
                    "docker",
                    "copy-result",
                    "remove-container",
                    "remove-volume",
                    "container-absence",
                    "volume-absence"
                ]
            );
            let command = commands[2]["command"].as_array().unwrap();
            for flag in ["--network=none", "--pull=never", "--pids-limit=128"] {
                assert!(command.contains(&json!(flag)));
            }
        }
        Ok(())
    }
}

// A transcript is active only on the calling thread. Existing git, shell
// and compiler fixtures retain their supervised commands. No command from
// a scripted host or worker is ever passed to the real supervisor.
#[cfg(test)]
use simulated::vars;
#[cfg(test)]
mod simulated {
    use super::*;
    use std::cell::Cell;
    thread_local! { static CASE: Cell<Option<&'static str>> = const { Cell::new(None) }; }

    pub(super) fn linux() -> bool {
        CASE.get() == Some("linux-worker") || cfg!(target_os = "linux")
    }

    pub(super) fn with<T>(case: &'static str, run: impl FnOnce() -> T) -> T {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                CASE.set(None)
            }
        }
        assert!(CASE.replace(Some(case)).is_none());
        let _reset = Reset;
        run()
    }

    // Only the scripted worker sees synthetic labels. Keep process-wide
    // environment state untouched, including in parallel test runs.
    pub(super) fn vars() -> std::vec::IntoIter<(String, String)> {
        if CASE.get().is_none() {
            return std::env::vars().collect::<Vec<_>>().into_iter();
        }
        [
            "LD_LIBRARY_PATH",
            "DYLD_LIBRARY_PATH",
            "CARGO_PROFILE_TEST_OPT_LEVEL",
            "CARGO_TARGET_DEMO_RUSTFLAGS",
            "CARGO_TARGET_DEMO_RUNNER",
            "DEMO_RUSTFLAGS",
            "QUALIFICATION_PRIVATE_TMPFS",
            "RUSTC_WRAPPER",
            "CARGO_INCREMENTAL",
        ]
        .into_iter()
        .map(|name| (name.to_owned(), "fixture".to_owned()))
        .collect::<Vec<_>>()
        .into_iter()
    }

    fn copy_result(out: &Path, case: &str) -> Result<()> {
        let result = out.join("result");
        fs::create_dir(&result)?;
        let pkg = out.join("package");
        copy_tree(&pkg, &result.join("relocated-package"))?;
        let odin = matches!(case, "Odin" | "compiler");
        let compiler = out.parent().unwrap().join("fixture-compiler");
        let digest = sha(&compiler)?;
        fs::write(result.join("compiler"), "compiler")?;
        fs::write(
            result.join("receipt"),
            if case == "artifact" {
                "broken"
            } else {
                "compiler"
            },
        )?;
        let proof = json!({"verified":true,"consumer_language":if odin {"Odin"} else {"C"},
            "odin":{"compiler_sha256":if case=="compiler" {"bad"}else{&digest}},
            "package_manifest_sha256":sha(&pkg.join("manifest.json"))?,
            "artifact_sha256":{"compiler":digest,"receipt":digest},"inputs_sha256":inventory(&out.join("inputs"))?,
            "tmpfs_exhaustion":{"verified":case!="full"},"results":vec![0;if case=="short" {5}else{6}]});
        fs::write(result.join("evidence.json"), proof.to_string())?;
        Ok(())
    }

    pub(super) fn run(req: &Request) -> Result<supervise::Report> {
        let Some(case) = CASE.get() else {
            return supervise::run(req);
        };
        let out = req.stdout.parent().unwrap();
        let mut report = supervise::Report {
            cleanup_verified: true,
            returncode: Some(0),
            ..Default::default()
        };
        if req.argv == ["git", "ls-files", "-z"] {
            fs::write(&req.stdout, b"xtask/build.rs\0Cargo.lock\0")?;
            return Ok(report);
        }
        let log = req.stdout.file_stem().unwrap().to_str().unwrap();
        let (ordinal, label) = log.split_once('-').unwrap();
        let pid = ordinal.parse::<u32>()?;
        report.pid = Some(pid);
        let text = match label {
            "source" | "runner-source" => "a".repeat(40),
            "archive" => {
                ensure!(Path::new(&req.argv[3]) == out.join("source.tar"));
                fs::write(out.join("source.tar"), "frozen archive")?;
                String::new()
            }
            "extract" => {
                ensure!(Path::new(&req.argv[4]) == out.join("source"));
                fs::create_dir(out.join("source/examples"))?;
                fs::write(out.join("source/examples/native_faults.rs"), "old driver")?;
                String::new()
            }
            "faults" => {
                let overlay = out.join("source/examples/native_faults.rs");
                ensure!(fs::read(&overlay)? == b"current driver");
                if case == "drift" {
                    fs::write(overlay, "different driver")?;
                }
                if case == "partial" {
                    "NATIVE_FAULTS_COMPLETED extra"
                } else {
                    "NATIVE_FAULTS_COMPLETED\n"
                }
                .into()
            }
            "image" => format!("sha256:{}", "d".repeat(64)),
            "create-volume" | "docker" | "remove-container" | "remove-volume"
            | "container-absence" | "volume-absence" => String::new(),
            "copy-result" => {
                copy_result(out, case)?;
                String::new()
            }
            "kernel" | "cc" | "odin-version" => label.into(),
            "filesystem" => "ext4 private fixture".into(),
            "build-shim" | "build-consumer" => {
                let flag = |name: &str| req.argv.iter().any(|arg| arg == name);
                if label == "build-shim" {
                    ensure!(
                        flag("-DQUALIFICATION_BYPASS_INJECTION=1")
                            == req.argv.last().unwrap().contains("faults-disabled.")
                    );
                    ensure!(flag("-dynamiclib") == (case.starts_with("apple")));
                    ensure!(flag("-shared") == (!case.starts_with("apple")));
                } else {
                    let rpath = if case.starts_with("apple") {
                        "-Wl,-rpath,@loader_path/relocated-package"
                    } else if req.argv[0] == "cc" {
                        "-Wl,-rpath,$ORIGIN/relocated-package"
                    } else {
                        "-extra-linker-flags:-Wl,-rpath,$ORIGIN/relocated-package"
                    };
                    assert!(flag(rpath));
                }
                if req.argv[0] == "cc" {
                    ensure!(flag("-ldl") == (!case.starts_with("apple")));
                }
                let dest = req
                    .argv
                    .iter()
                    .find_map(|arg| arg.strip_prefix("-out:"))
                    .or_else(|| {
                        req.argv
                            .windows(2)
                            .find(|a| a[0] == "-o")
                            .map(|a| a[1].as_str())
                    })
                    .context("missing output")?;
                ensure!(Path::new(dest).parent() == Some(out), "fixture output");
                fs::write(dest, label)?;
                String::new()
            }
            "exercise" | "recover" | "verify-while-full" => {
                phase(req, out, label, case, &mut report)?
            }
            "space-after-enospc" if case == "space" => "avail\n1".into(),
            "space-after-enospc" | "space-after-full-reopen" => "avail\n0".into(),
            "space-after-ballast" => {
                assert!(!out.join("private-case/ballast").exists());
                if case == "bound" {
                    "avail\n4096"
                } else {
                    "avail\n8192"
                }
                .into()
            }
            "disabled-injector" => {
                match case {
                    "disabled-drift" => fs::write(out.join("faults-disabled.so"), "different")?,
                    "apple-disabled-drift" => {
                        fs::write(out.join("faults-disabled.dylib"), "different")?
                    }
                    "shim-drift" | "apple-shim-drift" => fs::write(
                        out.parent()
                            .unwrap()
                            .join("tools/delivered-faults/faults.c"),
                        "different",
                    )?,
                    "binary-drift" => fs::write(out.join("consumer"), "different")?,
                    "seed-drift" => fs::write(
                        out.parent()
                            .unwrap()
                            .join("tools/delivered-faults/consumer.c"),
                        "different",
                    )?,
                    "apple-drift" => {
                        fs::write(out.parent().unwrap().join("Cargo.toml"), "different")?
                    }
                    _ => {}
                }
                let odin = out.join("inputs/consumer.odin").exists();
                let code = if odin { 65 } else { -6 };
                report.returncode = Some(code);
                report.failure = Some(format!("child exit Some({code})"));
                if case == "diagnostic" {
                    "unrelated failure"
                } else if odin {
                    "unexpected ABI commit status"
                } else {
                    "status==expected"
                }
                .into()
            }
            other => anyhow::bail!("unexpected transcript step {other}"),
        };
        fs::write(&req.stdout, text)?;
        Ok(report)
    }

    fn phase(
        req: &Request,
        out: &Path,
        label: &str,
        case: &str,
        report: &mut supervise::Report,
    ) -> Result<String> {
        let mode = if label == "exercise" {
            &req.argv[1]
        } else {
            req.argv.last().unwrap()
        }
        .parse::<usize>()?;
        let (loader, suffix, var) = if case.starts_with("apple") {
            ("dyld[27] <id> ", "dylib", "DYLD_INSERT_LIBRARIES")
        } else {
            ("calling init: ", "so", "LD_PRELOAD")
        };
        let mut log = format!(
            "{loader}{}/relocated-package/libweekend_db.{suffix}\n",
            out.display()
        );
        let shim = out.join(format!("faults.{suffix}"));
        let env = req.env.as_ref().context("phase environment")?;
        let mut expected = BTreeMap::<String, String>::from([
            ("CARGO_TARGET_DEMO_RUNNER".into(), "fixture".into()),
            ("DEMO_RUSTFLAGS".into(), "fixture".into()),
            ("CARGO_INCREMENTAL".into(), "0".into()),
        ]);
        if case.starts_with("apple") {
            expected.insert("DYLD_PRINT_LIBRARIES".into(), "1".into());
        } else {
            expected.insert("LD_DEBUG".into(), "libs".into());
        }
        if label == "exercise" {
            expected.insert(var.into(), s(&shim));
            expected.insert(
                "QUALIFICATION_PRIVATE_TMPFS".into(),
                u8::from(mode == 5).to_string(),
            );
        }
        assert_eq!(env, &expected, "unexpected {label} environment");
        if label == "exercise" {
            ensure!(env.get(var) == Some(&s(&shim)), "exercise shim");
            log.push_str(&format!("{loader}{}\n", shim.display()));
        } else {
            ensure!(!env.contains_key(var), "unexpected replay shim");
            if case == "loader" && label == "recover" {
                log.push_str(&format!("calling init: {}\n", shim.display()));
            }
        }
        let dir = out.join("private-case");
        let db = dir.join("database.wdb");
        if mode == 5 {
            ensure!(Path::new(&req.argv[2]) == dir, "escaped private fixture");
            match label {
                "exercise" => {
                    fs::write(dir.join("ballast"), "full")?;
                    fs::write(&db, "old")?;
                }
                "verify-while-full" if case == "same" => report.pid = report.pid.map(|n| n - 2),
                "verify-while-full" if case == "changed" => fs::write(&db, "changed")?,
                "recover" if case != "retry" => fs::write(&db, "new")?,
                _ => {}
            }
        }
        let observation = match label {
            "exercise" => {
                json!({"mode":mode,"status":([0,14,15,15,15,14][mode]),"visible":([4,3,3,3,3,3][mode]),
                "hits":([0,1,1,1,1,0][mode]),"syncs":([3,1,2,3,1,0][mode]),"root_writes":([1,0,1,1,1,0][mode]),
                "witness_writes":([1,0,0,1,0,0][mode]),"native_errno":([0,0,0,0,0,28][mode]),"verified":true})
            }
            "recover" => {
                json!({"mode":mode,"reopened":([4,3,4,4,3,3][mode]),"final":4,"retained_revision":2,"verified":true})
            }
            _ => json!({"mode":5,"reopened":3,"retained_revision":2,"verified":true}),
        };
        Ok(format!("{log}{observation}\n"))
    }
}

#[cfg(target_os = "macos")]
#[test]
fn only_an_existing_local_apfs_path_is_admitted() {
    let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "fault-volume").unwrap();
    assert!(macos_filesystem(&tmp.path().join("absent")).is_err());
    assert_eq!(macos_filesystem(tmp.path()).ok().as_deref(), Some("apfs"));
}

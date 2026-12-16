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
}

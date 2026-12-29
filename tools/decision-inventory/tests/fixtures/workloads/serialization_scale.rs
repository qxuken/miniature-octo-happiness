#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn serialization_observer_rejects_a_skipped_phase_and_attests_the_original_log() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "scale-log").unwrap();
        let root = temp.path();
        let run = Run::new(root.to_owned());
        let mut c =
            Campaign::detached(&run, &root.join("output"), "observed serialization").unwrap();
        let input = root.join("unused");
        let shell = Path::new("/bin/sh");
        for case in [
            Case {
                width: 8,
                shared: true,
                roots: Some(1),
            },
            Case {
                width: 2048,
                shared: false,
                roots: None,
            },
        ] {
            let mut steps = vec!["create"];
            let epochs = if case.shared { 1 } else { 7 };
            for _ in 0..epochs {
                steps.extend(["commit", "retain", "verify"]);
            }
            if !case.shared {
                steps.extend(["commit", "verify-limit"]);
            }
            steps.extend([
                "reopen",
                "verify-reopen",
                "backup",
                "restore",
                "reopen-copy",
                "verify-copy",
                "reopen-copy",
                "verify-copy",
                "compact",
                "reopen-compact",
                "verify-compact",
            ]);
            let mut events = Vec::new();
            for phase in steps {
                events.push(json!({"event":"start","phase":phase}));
                events.push(json!({"event":"end","phase":phase,"ns":4}));
            }
            events.push(json!({"event":"complete","verified":true,"epochs":epochs,"shared":case.shared,"width":case.width,"limited_at":if case.shared{0}else{8},"limit_headroom":512}));
            let label = case.label();
            let script = root.join(case.shape());
            let write = |events: &[Value]| {
                let text = events
                    .iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>()
                    .join("\n");
                // Leave the synchronous child alive for at least one RSS sample.
                fs::write(
                    &script,
                    format!("printf '%s\\n' '{text}'\nexec /bin/sleep 0.2\n"),
                )
                .unwrap();
            };
            // Keep the event count fixed. An omitted check of any single
            // start/end pair must be visible independently of length checks.
            assert!(validate_events(&events, case).is_ok());
            for index in (1..events.len()).step_by(2) {
                let mut wrong = events.clone();
                wrong[index]["phase"] = json!("out of order");
                let phase = events[index]["phase"].as_str().unwrap();
                assert_eq!(
                    validate_events(&wrong, case).err().map(|e| e.to_string()),
                    Some(format!("invalid workload phase sequence: {phase}"))
                );
            }
            write(&events);
            let observed = observe(&mut c, shell, case, &input, &label).unwrap();
            assert!(!c.sample_rss);
            assert_eq!(observed["events"], json!(events));
            assert_eq!(observed["requested_roots"], json!(case.roots));
            let cmd = c.evidence["commands"].as_array().unwrap().last().unwrap();
            let expected = if case.shared {
                json!(["/bin/sh", "shared", "8", input, "1"])
            } else {
                json!(["/bin/sh", "distinct", "2048", input])
            };
            assert_eq!(cmd["argv"], expected);
            let file = c.output.join(format!("{label}.stdout.log"));
            assert_eq!(observed["log_sha256"], sha(&file).unwrap());
            assert_eq!(observed["exit"], 0);
            assert!(
                observed["rss_samples_kib"]
                    .as_array()
                    .is_some_and(|s| !s.is_empty())
            );
            write(&events[2..]);
            let result = observe(&mut c, shell, case, &input, &format!("truncated-{label}"));
            assert!(
                result
                    .unwrap_err()
                    .to_string()
                    .contains("missing or extra workload phases")
            );
            assert!(!c.sample_rss);
        }
    }
    #[test]
    fn paired_images_require_all_fields_and_both_positive_sizes() {
        let complete = json!({"width":128,"epochs":8,"limited_at":0,"shared":true,
            "before_bytes":4096,"after_bytes":2048,"verified":true});
        assert!(paired(&complete, &complete).is_ok());
        for key in [
            "width",
            "epochs",
            "limited_at",
            "shared",
            "before_bytes",
            "after_bytes",
            "verified",
        ] {
            let mut missing = complete.clone();
            missing.as_object_mut().unwrap().remove(key);
            let expected = format!("paired oracle differs: {key}");
            for left in [&complete, &missing] {
                assert_eq!(
                    paired(left, &missing).err().map(|e| e.to_string()).as_ref(),
                    Some(&expected)
                );
            }
        }
        for key in ["before_bytes", "after_bytes"] {
            for value in [json!(0), json!(3.5), json!(-1)] {
                let mut bad = complete.clone();
                bad[key] = value;
                assert_eq!(
                    paired(&bad, &bad).err().map(|e| e.to_string()).as_deref(),
                    Some("non-integral image size")
                );
            }
        }
    }
    #[test]
    fn axes_have_distinct_case_labels_and_only_breadth_can_exhaust() {
        let mut names = std::collections::BTreeSet::new();
        for (axis, label, count) in [(Axis::Breadth, "breadth", 6), (Axis::History, "history", 8)] {
            assert_eq!(axis.name(), label);
            let rows = cases(axis);
            assert_eq!(rows.len(), count);
            for case in rows {
                assert!(names.insert(case.label()));
                assert_eq!(case.roots.is_some(), axis == Axis::History);
                assert_eq!(case.limited(), case.label() == "distinct-2048");
            }
        }
    }
    #[cfg(unix)]
    use offline_tools::{script, setup};
    #[cfg(unix)]
    #[test]
    fn offline_worker_records_configuration_even_when_the_first_build_fails() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "scale-worker")?;
        let root = tmp.path();
        let checkout = root.join("checkout");
        fs::create_dir(&checkout)?;
        let mut context = setup(
            &checkout,
            "if test \"$1\" = -V;then echo fixture;else exit 1;fi",
        );
        let source = root.join("archive/src-copy");
        fs::create_dir_all(&source)?;
        fs::write(source.join("lib.rs"), "fn f(){}")?;
        context
            .env
            .insert("CARGO_HOME".into(), root.join("home").into());
        fs::create_dir_all(root.join("home"))?;
        let config = root.join("home/config.toml");
        fs::write(&config, "[net]\noffline=true\n")?;
        // Give each search root a distinct configuration. A parent of the
        // source must remain visible independently of the working checkout.
        let ancestor = root.join("archive/.cargo/config.toml");
        fs::create_dir_all(ancestor.parent().unwrap())?;
        fs::write(&ancestor, "[net]\nretry=1\n")?;
        let local = checkout.join(".cargo/config");
        fs::create_dir_all(local.parent().unwrap())?;
        fs::write(&local, "[net]\nretry=2\n")?;
        let output = root.join("worker-report");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                revision: "HEAD".into(),
                axis: Axis::History,
                worker: Some(source),
                docker_image: None,
            },
        );
        assert!(result.is_err());
        let proof = delivery::read_json(&output.join("evidence.json"))?;
        assert_eq!(proof["verified"], false);
        assert_eq!(
            proof["cargo_configuration_sha256"][ancestor.to_str().unwrap()],
            sha(&ancestor)?
        );
        assert_eq!(
            proof["cargo_configuration_sha256"][local.to_str().unwrap()],
            sha(&local)?
        );
        assert!(proof["workload"].is_null());
        assert_eq!(
            proof["cargo_configuration_sha256"][config.to_str().unwrap()],
            sha(&config)?
        );
        assert!(output.join("build-clean.stdout.log").is_file());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_archived_history_requires_exact_copyback_and_volume_retirement() -> Result<()> {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "scale-copy")?;
        let root = temp.path();
        let context = setup(root, "exit 1");
        let result = offline_tools::container(&context)?;
        let seed = root.join("expected");
        for name in [
            "Cargo.toml",
            "Cargo.lock",
            "src/lib.rs",
            "src/version.rs",
            "tools/README",
            "replicate/src/main.rs",
            "replicate/Cargo.toml",
        ] {
            fs::create_dir_all(seed.join(name).parent().unwrap())?;
            fs::copy(root.join(name), seed.join(name))?;
        }
        for name in OVERLAY {
            for dir in [root, seed.as_path()] {
                let f = dir.join(DRIVER).join(name);
                fs::create_dir_all(f.parent().unwrap())?;
                fs::write(f, name)?;
            }
        }
        fs::write(result.join("history.log"), "retained")?;
        let proof = json!({"passed":true,"verified":true,"artifact_sha256":inventory(&result,&[])?,
            "workload":{"axis":"history","source_hashes":inventory(&seed,&[])?}});
        fs::write(result.join("evidence.json"), serde_json::to_vec(&proof)?)?;
        for valid in [true, false] {
            let output = root.join(if valid { "copy" } else { "stale" });
            if !valid {
                fs::write(result.join("history.log"), "different")?;
            }
            let outcome = run(
                &context,
                Options {
                    output: output.clone(),
                    revision: "HEAD".into(),
                    axis: Axis::History,
                    worker: None,
                    docker_image: Some("fixture".into()),
                },
            );
            if valid {
                assert!(outcome.is_ok(), "{outcome:?}");
            } else {
                assert_eq!(
                    outcome.unwrap_err().to_string(),
                    "copied serialization evidence mismatch"
                );
            }
            let report = delivery::read_json(&output.join("evidence.json"))?;
            assert_eq!(report["verified"], valid);
            if valid {
                assert_eq!(report["workload"], proof["workload"]);
            }
            assert_eq!(report["docker"]["cleanup_verified"], true);
            offline_tools::assert_retired(root)?;
        }
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn paired_driver_replays_all_six_shapes_from_an_archived_revision() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "scale-pairs").unwrap();
        let root = tmp.path();
        let context = setup(
            root,
            r#"
if test "$1" = -V; then echo cargo-fixture; exit 0;fi
test "$1" = build
while test "$1" != --target-dir; do shift; done
mkdir -p "$2/release"
case $2 in
*/instrumented/cargo-target)
  # Pair only with an already archived clean build of this same workload.
  test -f "$2/../../clean/weekend-serialization-scale"
  test "$#" = 4 && test "$3" = --features && test "$4" = probe || exit 1 ;;
*/clean/cargo-target) test "$#" = 2 || exit 1 ;;
*) exit 1 ;;
esac
cp "$FIXTURES/emit" "$2/release/weekend-serialization-scale"
"#,
        );
        fs::create_dir_all(root.join("src/storage")).unwrap();
        fs::write(
            root.join("src/storage/codec.rs"),
            format!("{VALUE}\n{LINEAR}\n"),
        )
        .unwrap();
        fs::write(root.join("src/storage/mod.rs"), "mod codec;").unwrap();
        let git = |args: &[&str]| {
            assert!(
                std::process::Command::new("git")
                    .current_dir(root)
                    .env_clear()
                    .envs(&context.env)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        // A successful full run must report the archived Cargo input.
        // Its digest should not depend on the temporary checkout path.
        let config = root.join(".cargo/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "[net]\noffline=true\n").unwrap();
        git(&["add", "src/storage", ".cargo/config.toml"]);
        git(&[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-q",
            "-m",
            "codec",
        ]);
        for name in OVERLAY {
            let file = root.join(DRIVER).join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, name).unwrap();
        }
        let bin = root.join("transcripts");
        script(
            &bin.join("emit"),
            r#"
case $0 in
*/instrumented/*) variant=instrumented ;;
*/clean/*) variant=clean ;;
*) exit 1 ;;
esac
cat "$FIXTURES/$variant-$1-$2"
exec /bin/sleep 0.15
"#,
        );
        for (variant, count) in [("clean", 0), ("instrumented", 3)] {
            for width in [128, 512, 2048] {
                for (shape, shared) in [("shared", true), ("distinct", false)] {
                    let limited = width == 2048 && !shared;
                    let epochs = if limited { 7 } else { 8 };
                    let mut events = String::new();
                    let mut phase = |name: &str| {
                        events.push_str(&format!("{{\"event\":\"start\",\"phase\":\"{name}\"}}\n{{\"event\":\"end\",\"phase\":\"{name}\",\"ns\":9}}\n"));
                    };
                    phase("create");
                    for _ in 0..epochs {
                        phase("commit");
                        phase("retain");
                        phase("verify");
                    }
                    if limited {
                        phase("commit");
                        phase("verify-limit");
                    }
                    for name in [
                        "reopen",
                        "verify-reopen",
                        "backup",
                        "restore",
                        "reopen-copy",
                        "verify-copy",
                        "reopen-copy",
                        "verify-copy",
                        "compact",
                        "reopen-compact",
                        "verify-compact",
                    ] {
                        phase(name);
                    }
                    let summary = json!({"event":"complete","verified":true,"epochs":epochs,"shared":shared,"width":width,"limited_at":if limited{8}else{0},"limit_headroom":128,"before_bytes":4096,"after_bytes":2048,"value_comparisons":count,"data_comparisons":count});
                    events.push_str(&format!("{summary}\n"));
                    fs::write(bin.join(format!("{variant}-{shape}-{width}")), events).unwrap();
                }
            }
        }
        let output = root.join("result");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                revision: "HEAD".into(),
                axis: Axis::Breadth,
                worker: None,
                docker_image: None,
            },
        );
        assert!(
            result.is_ok(),
            "both clean and instrumented workloads must finish\n{result:?}"
        );
        let proof = delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(proof["verified"], true);
        assert_eq!(
            proof["run_evidence_sha256"],
            sha(&output.join("run/evidence.json")).unwrap()
        );
        let worker = delivery::read_json(&output.join("run/evidence.json")).unwrap();
        let archived = output.join("source/.cargo/config.toml");
        assert_eq!(
            worker["cargo_configuration_sha256"][archived.to_str().unwrap()],
            sha(&config).unwrap()
        );
        let runs = proof["workload"]["runs"].as_array().unwrap();
        assert_eq!(runs.len(), 12);
        for (index, row) in runs.iter().enumerate() {
            let clean = index < 6;
            assert_eq!(row["variant"], if clean { "clean" } else { "instrumented" });
            let end = row["events"].as_array().unwrap().last().unwrap();
            assert_eq!(end["value_comparisons"], if clean { 0 } else { 3 });
            assert_eq!(end["limited_at"], if index % 6 == 4 { 8 } else { 0 });
        }
    }
    #[cfg(unix)]
    #[test]
    fn offline_worker_selects_the_filesystem_command() -> Result<()> {
        for linux in [true, false] {
            crate::LINUX_ARGS.set(linux);
            let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "scale-command")?;
            let root = tmp.path();
            let checkout = root.join("checkout");
            fs::create_dir(&checkout)?;
            let context = setup(
                &checkout,
                r#"if test "$1" = -V; then echo fixture;else exit 1;fi"#,
            );
            let source = root.join("archive");
            fs::create_dir(&source)?;
            fs::write(source.join("lib.rs"), "fn f(){}")?;
            let output = root.join("report");
            assert!(worker(&context, &source, &output, Axis::History).is_err());
            let proof = delivery::read_json(&output.join("evidence.json"))?;
            crate::expect_filesystem_receipt(&proof, &output);
        }
        Ok(())
    }
}

// The worker under test really archives files and supervises commands. Replace
// only expensive producer tools with deterministic, local transcripts.
#[cfg(all(test, unix))]
pub(crate) mod offline_tools {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    pub(crate) fn script(file: &Path, body: &str) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
        fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
    }

    // Materialize only the tiny Git fixture. The controller stages the tracked
    // files itself and supervises all commands against this private transcript.
    pub(crate) fn container(run: &Run) -> Result<PathBuf> {
        let root = &run.root;
        let bin = root.join("transcripts");
        fs::create_dir(root.join("xtask"))?;
        fs::write(root.join("xtask/build.rs"), "fn main(){}")?;
        for args in [
            ["read-tree", "HEAD"],
            ["checkout-index", "--all"],
            ["add", "xtask/build.rs"],
        ] {
            ensure!(
                std::process::Command::new("/usr/bin/git")
                    .current_dir(root)
                    .env_clear()
                    .envs(&run.env)
                    .args(args)
                    .status()?
                    .success()
            );
        }
        script(
            &bin.join("docker"),
            r#"
case "$1" in
    image) test "$4" = fixture; printf 'sha256:%064d\n' 1 ;;
    volume)
        case "$2" in
          create) echo "$3" > "$FIXTURES/volume" ;;
          rm) test "$3" = "$(cat "$FIXTURES/volume")"; echo volume-retired >> "$FIXTURES/steps" ;;
          ls) echo unrelated-volume ;;
          *) exit 2 ;;
        esac ;;
    run)
        test "$2" = --pull=never
        test "$3" = --network=none
        while test "$1" != --name; do shift; done
        echo "$2" > "$FIXTURES/name"
        test "$2-data" = "$(cat "$FIXTURES/volume")"
        echo run > "$FIXTURES/steps" ;;
    cp)
        case "$2" in
          "$(cat "$FIXTURES/name")":/data/results|"$(cat "$FIXTURES/name")":/data/work/result) ;;
          *) exit 3 ;;
        esac
        cp -R "$FIXTURES/result" "$3"
        echo copied >> "$FIXTURES/steps" ;;
    rm) test "$3" = "$(cat "$FIXTURES/name")";echo container-retired >> "$FIXTURES/steps" ;;
    ps) echo unrelated-container ;;
    *) exit 1 ;;
esac
"#,
        );
        let result = bin.join("result");
        fs::create_dir(&result)?;
        Ok(result)
    }

    pub(crate) fn assert_retired(root: &Path) -> Result<()> {
        assert_eq!(
            fs::read_to_string(root.join("transcripts/steps"))?,
            "run\ncopied\ncontainer-retired\nvolume-retired\n"
        );
        Ok(())
    }

    pub(crate) fn setup(root: &Path, cargo: &str) -> Run {
        let (mut runner, _) = crate::source_archive::tests_workloads::frozen(root);
        let bin = root.join("transcripts");
        script(&bin.join("cargo"), cargo);
        script(&bin.join("rustc"), "echo 'rustc 1.100.0 (fixture)'");
        for name in ["df", "findmnt"] {
            script(&bin.join(name), "echo 'fixture filesystem'");
        }
        runner.env.insert(
            "PATH".into(),
            std::env::join_paths([bin.as_path(), Path::new("/bin"), Path::new("/usr/bin")])
                .unwrap(),
        );
        runner
            .env
            .insert("CARGO_HOME".into(), path(root.join("home")));
        runner.env.insert("FIXTURES".into(), path(&bin));
        runner
    }
}

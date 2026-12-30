#[cfg(test)]
mod tests_artifacts {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn windows_controller_selects_the_same_locked_rng_registry() {
        let result = crate::support::windows_controller(windows_cases);
        assert!(result.is_ok());
        let data = result.unwrap();
        let expected = windows_cases().unwrap();
        assert_eq!(data.source_commit, expected.source_commit);
        assert_eq!(data.source_sha256, expected.source_sha256);
        assert_eq!(
            data.cases.iter().map(|c| &c.name).collect::<Vec<_>>(),
            expected.cases.iter().map(|c| &c.name).collect::<Vec<_>>()
        );
    }

    #[test]
    fn assertion_contracts_select_the_exact_rng_bytes_and_publication_status() -> Result<()> {
        // Read the raw registry to keep the very first assertion lookup
        // visible here. windows_cases() already validates each case.
        let mut case = parse_inventory(include_str!("../tests/mutations-windows.json"))?
            .cases
            .remove(0);
        let mut bytes = [0u8; 16];
        bytes[15] = 7;
        let rng = format!("called `Result::unwrap_err()` on an `Ok` value: {bytes:?}");
        for (name, expected) in [
            ("windows-rng-status-negative", rng.as_str()),
            (
                "windows-rng-diagnostic-omission",
                "called `Option::unwrap()` on a `None` value",
            ),
            ("windows-logical-canonical-source", "  left: Err(Invalid)"),
            ("windows-logical-staging-parent", "  left: Err(Io)"),
        ] {
            case.name = name.to_owned();
            assert_eq!(assertion(&case).ok().as_deref(), Some(expected), "{name}");
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn matching_output_and_exit_cannot_mask_a_stopped_or_limited_worker() -> Result<()> {
        let case = windows_cases()?.cases.remove(0);
        let stdout = format!(
            "running 1 test\ntest {} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
            case.test
        );
        for (stopped, timed_out, output_exceeded, pass) in [
            (false, false, false, true),
            (true, false, false, false),
            (false, true, false, false),
            (false, false, true, false),
        ] {
            let report = Report {
                exit: Some(0),
                cleanup_verified: true,
                stopped,
                timed_out,
                output_exceeded,
                ..Default::default()
            };
            assert_eq!(qualifies(&report, &stdout, "", &case, false), pass);
        }
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn both_rng_cases_require_the_first_source_occurrence() -> Result<()> {
        let data = windows_cases()?;
        assert_eq!(data.cases.len(), 2);
        assert_eq!(data.cases[1].name, "windows-rng-diagnostic-omission");
        assert_eq!(data.cases[1].occurrence, 1);
        // A positive occurrence passes general registry validation. Only
        // the RNG controller requires the first match for both cases.
        SECOND_FIELD.set(Some(("occurrence", json!(2))));
        assert_eq!(
            windows_cases().err().map(|e| e.to_string()).as_deref(),
            Some("Windows RNG mutation scope changed")
        );
        Ok(())
    }

    #[test]
    fn cargo_diagnostics_after_first_line_still_veto_the_result() -> Result<()> {
        let case = windows_cases()?.cases.remove(0);
        let ok = format!(
            "running 1 test\ntest {} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
            case.test
        );
        assert!(verdict(&ok, "", &case, false));
        for line in [
            "error[E0001]: failed",
            r#"{"reason":"build-finished","success":false}"#,
            r#"{"reason":"compiler-message","message":{"level":"error"}}"#,
        ] {
            assert!(!verdict(
                &format!("running 1 test\n{line}\n{}", ok.split_once('\n').unwrap().1),
                "",
                &case,
                false
            ));
        }
        // Only the corresponding Cargo event gives either field meaning.
        for line in [
            r#"{"reason":"compiler-artifact","success":false,"message":{"level":"error"}}"#,
            r#"{"reason":"build-finished","success":true,"message":{"level":"error"}}"#,
            r#"{"reason":"compiler-message","success":false,"message":{"level":"warning"}}"#,
        ] {
            assert!(verdict(&ok, line, &case, false), "{line}");
        }
        Ok(())
    }

    #[test]
    fn compiler_messages_and_libtest_must_agree_on_the_selected_binary() -> Result<()> {
        let case = windows_cases()?.cases.remove(0);
        let test = &case.test;
        let ok = format!(
            "running 1 test\ntest {test} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 135 filtered out; finished in 0.00s"
        );
        let fail = format!(
            "running 1 test\ntest {test} ... FAILED\n{}\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 135 filtered out; finished in 0.00s",
            assertion(&case)?
        );
        let pass = Report {
            exit: Some(0),
            cleanup_verified: true,
            ..Default::default()
        };
        let rejected = Report {
            exit: Some(101),
            cleanup_verified: true,
            ..Default::default()
        };
        for (stdout, report, changed) in [(&ok, &pass, false), (&fail, &rejected, true)] {
            let clean = r#"{"reason":"compiler-message","message":{"level":"warning"}}
{"reason":"build-finished","success":true}"#;
            assert!(qualifies(report, stdout, clean, &case, changed));
            for diagnostic in [
                "running 0 tests",
                "error: failed to compile",
                "error[E0425]: missing item",
                r#"{"reason":"compiler-message","message":{"level":"error"}}"#,
                r#"{"reason":"build-finished","success":false}"#,
            ] {
                assert!(
                    !qualifies(report, stdout, diagnostic, &case, changed),
                    "{diagnostic}"
                );
                assert!(!verdict(
                    &format!("{diagnostic}\n{stdout}"),
                    "",
                    &case,
                    changed
                ));
            }
            assert!(!qualifies(report, stdout, clean, &case, !changed));
        }
        assert!(verdict(
            &fail,
            "error: test failed, to rerun pass --lib",
            &case,
            true
        ));
        assert!(!verdict(
            &format!("{}\n{fail}", assertion(&case)?),
            "",
            &case,
            true
        ));
        Ok(())
    }

    #[test]
    fn cargo_selection_needs_one_test_executable_with_the_right_target_kind() -> Result<()> {
        let lib = windows_cases()?.cases.remove(0);
        let bin = coordinator_cases()?.cases.remove(0);
        for (case, name, kind) in [
            (&lib, "weekend_db", json!(["rlib", "cdylib"])),
            (&bin, bin.test.as_str(), json!(["bin"])),
        ] {
            let selected = json!({"reason":"compiler-artifact","profile":{"test":true},
                "target":{"name":name,"kind":kind},"executable":"selected.exe"});
            let mut candidates = vec!["not JSON".to_owned()];
            for (key, value) in [
                ("profile", json!({"test":false})),
                ("reason", json!("build-finished")),
                ("target", json!({"name":name,"kind":["example"]})),
                ("target", json!({"name":"another","kind":kind})),
                ("executable", Value::Null),
            ] {
                let mut other = selected.clone();
                other["executable"] = json!("ignored.exe");
                other[key] = value;
                candidates.push(other.to_string());
            }
            assert!(artifact_path(&candidates.join("\n"), case).is_err());
            candidates.push(selected.to_string());
            let picked = artifact_path(&candidates.join("\n"), case);
            assert_eq!(picked.as_deref().ok(), Some(Path::new("selected.exe")));
            let mut duplicate = selected.clone();
            duplicate["executable"] = json!("duplicate.exe");
            candidates.push(duplicate.to_string());
            assert!(artifact_path(&candidates.join("\n"), case).is_err());
        }
        Ok(())
    }
}

// The test copy enables just invoke and run. Use the fields consumed by
// the Windows controller without changing the Unix CLI or launching Cargo.
#[cfg(unix)]
use offline::{Options, Profile};

#[cfg(unix)]
thread_local! {
    static LISTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    static SECOND_FIELD: std::cell::Cell<Option<(&'static str, Value)>> = const { std::cell::Cell::new(None) };
}

#[cfg(unix)]
fn list_case(name: &str) {
    LISTED.with_borrow_mut(|names| names.push(name.to_owned()));
}

#[cfg(unix)]
fn parse_local_set(text: &str) -> Result<Inventory> {
    let Some((field, value)) = SECOND_FIELD.take() else {
        return parse_inventory(text);
    };
    // The shared parser accepts either variation. Only the registry-specific
    // scope check can reject it for the second qualifying case.
    let mut data: Value = serde_json::from_str(text)?;
    let case = data["cases"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .filter(|row| {
            row["name"]
                .as_str()
                .unwrap()
                .starts_with(if text == COORDINATOR_CASES {
                    "r1-coordinator-"
                } else {
                    "windows-rng-"
                })
        })
        .nth(1)
        .unwrap();
    case[field] = value;
    parse_inventory(&data.to_string())
}

#[cfg(unix)]
mod offline {
    use super::*;
    use crate::trace_process::Request;
    use std::ffi::OsStr;

    pub(in crate::mutations) enum Profile {
        Debug,
        Release,
    }
    pub(in crate::mutations) struct Options {
        pub prefixes: Vec<String>,
        pub cases_file: Option<PathBuf>,
        pub profile: Option<Profile>,
        pub list: bool,
        pub release: bool,
        pub output: Option<PathBuf>,
        pub toolchain: Option<String>,
    }

    pub(super) fn write_proof(root: &Path, proof: &Value) -> Result<()> {
        // Never emit a native qualification receipt from the transcript.
        fs::write(
            root.join("simulation.json"),
            serde_json::to_vec(&json!({"simulated":proof}))?,
        )?;
        Ok(())
    }

    pub(super) fn reply(request: &Request<'_>) -> Result<Report> {
        let output = request.stdout.parent().context("output")?;
        let root = output.parent().context("root")?;
        let label = request.stdout.file_stem().unwrap().to_str().unwrap();
        let change = fs::read_to_string(root.join("change"))?;
        let source = fs::read_to_string(root.join("input"))?;
        let mut report = Report {
            exit: Some(0),
            cleanup_verified: true,
            ..Default::default()
        };

        if change == "unavailable" && label == "git-tree" {
            anyhow::bail!("fixture metadata unavailable");
        }
        if change == "default" && (matches!(label, "cargo" | "rustc") || label.ends_with("-clean"))
        {
            ensure!(
                !request
                    .argv
                    .iter()
                    .any(|arg| arg.to_string_lossy().starts_with('+')),
                "unexpected toolchain"
            );
        }
        if change == "drift" && label.ends_with("-mutant") {
            fs::write(request.cwd.join("validation"), "changed")?;
        }
        let response = match label {
            "git-files" | "git-files-after" if change == "drift" => {
                format!("{source}\0validation\0")
            }
            "git-files" | "git-files-after" if change == "batch" => {
                format!("{source}\0input\0")
            }
            "git-head-after" if change == "head" => "other".to_owned(),
            "git-head" | "git-head-after" => "a".repeat(40),
            "git-tree" => "b".repeat(40),
            "git-parents" => "c".repeat(40),
            "git-dirty" | "cargo" => String::new(),
            "git-files-after" if change == "files" => format!("{source}\0added\0"),
            "git-files" | "git-files-after" => format!("{source}\0"),
            "rustc" if change == "host" => "host: aarch64-apple-darwin".into(),
            "rustc" => "host: x86_64-pc-windows-msvc".into(),
            _ if label.ends_with("-clean") => {
                ensure!(
                    request.argv.iter().any(|arg| arg == "clean"),
                    "cleanup argv"
                );
                if change == "clean" {
                    report.cleanup_verified = false;
                }
                String::new()
            }
            _ => {
                ensure!(
                    request.cwd == output.join("source"),
                    "test working directory"
                );
                let target = PathBuf::from(&request.env[OsStr::new("CARGO_TARGET_DIR")]);
                ensure!(target.starts_with(output), "test build path");
                let original = fs::read(root.join(&source))?;
                let changed = fs::read(request.cwd.join(&source))? != original;
                let coordinator = source.starts_with("apps/");
                let (name, kind, test, needle) = if coordinator {
                    (
                        "write-coordinator",
                        json!(["bin"]),
                        "native::protocol::decisions::authentication_and_line_bounds",
                        "assertion `left == right` failed",
                    )
                } else if label.starts_with("windows-rng-status-negative-") {
                    (
                        "weekend_db",
                        json!(["rlib", "cdylib"]),
                        TEST,
                        "called `Result::unwrap_err()` on an `Ok` value: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7]",
                    )
                } else if source.ends_with("stream.rs") {
                    (
                        "weekend_db",
                        json!(["rlib", "cdylib"]),
                        "storage::logical::stream::boundary_tests::windows_publication_requires_an_existing_source_and_a_new_destination",
                        "  left: Err(Invalid)",
                    )
                } else {
                    (
                        "weekend_db",
                        json!(["rlib", "cdylib"]),
                        TEST,
                        "called `Option::unwrap()` on a `None` value",
                    )
                };
                ensure!(request.argv.iter().any(|a| a == test), "selected test");
                ensure!(
                    request.argv.iter().any(|a| a == "--release") == label.contains("-release-"),
                    "build profile"
                );
                let binary = target.join("fixture.exe");
                fs::write(&binary, if changed { "mutant" } else { "baseline" })?;
                let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},
                    "target":{"name":name,"kind":kind},"executable":binary});
                let summary = if changed {
                    report.exit = Some(101);
                    if change == "retirement" {
                        report.cleanup_verified = false;
                    }
                    let message = if change == "unrelated" {
                        "other failure"
                    } else {
                        needle
                    };
                    format!(
                        "test {test} ... FAILED\n{message}\ntest result: FAILED. 0 passed; 1 failed; "
                    )
                } else {
                    format!("test {test} ... ok\ntest result: ok. 1 passed; 0 failed; ")
                };
                format!(
                    "{artifact}\nrunning 1 test\n{summary}0 ignored; 0 measured; 1 filtered out; finished in 0.01s\n"
                )
            }
        };
        fs::write(request.stdout, response)?;
        fs::write(request.stderr, "")?;
        Ok(report)
    }
}

#[cfg(unix)]
mod tests_local {
    use super::*;
    use crate::support::Scratch;
    const RNG: &str = "windows-rng-diagnostic-omission";
    const LOGICAL: &str = "windows-logical-canonical-source";
    const COORD: &str = "r1-coordinator-auth-length";

    fn options(name: &str) -> Options {
        Options {
            prefixes: vec![name.into()],
            cases_file: None,
            profile: None,
            list: false,
            release: false,
            output: Some("private".into()),
            toolchain: Some("1.100.0".into()),
        }
    }

    fn replay(name: &str, profile: Option<Profile>, change: &str) -> Result<(Result<()>, Value)> {
        let scratch = Scratch::new(&std::env::temp_dir(), "windows-controller")?;
        let root = dunce::canonicalize(scratch.path())?;
        let source = match name {
            RNG => "src/storage/windows_rng.rs",
            LOGICAL => "src/storage/logical/stream.rs",
            COORD => "apps/write-coordinator/src/native/protocol.rs",
            _ => unreachable!(),
        };
        let file = root.join(source);
        fs::create_dir_all(file.parent().unwrap())?;
        let bytes = fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(source),
        )?;
        fs::write(&file, &bytes)?;
        fs::write(root.join("change"), change)?;
        fs::write(root.join("input"), source)?;
        if change == "drift" {
            fs::write(root.join("validation"), "original")?;
        }
        let mut opts = options(name);
        opts.profile = profile;
        if change == "default" {
            opts.toolchain = None;
        }
        if change == "batch" {
            opts.prefixes.clear();
        }
        let result = run(&Run::new(root.clone()), opts);
        assert_eq!(fs::read(&file)?, bytes);
        let output = root.join("private");
        assert!(!output.join("evidence.json").exists());
        if output.join("source").exists() {
            assert_eq!(fs::read(output.join("source").join(source))?, bytes);
        }
        let doc = crate::delivery::read_json(&output.join("simulation.json"))?;
        Ok((result, doc["simulated"].clone()))
    }

    #[test]
    fn offline_windows_audit_pins_registry_compiler_and_build_isolation() -> Result<()> {
        for (name, fixture) in [
            (COORD, COORDINATOR_CASES),
            (LOGICAL, PUBLICATION_CASES),
            (RNG, include_str!("../tests/mutations-windows.json")),
        ] {
            let (result, proof) = replay(name, Some(Profile::Debug), "pinned")?;
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(
                proof["fixture_sha256"],
                format!("{:x}", sha2::Sha256::digest(fixture.as_bytes()))
            );
            assert_eq!(
                proof["coordinator_oracle_sha256"].is_string(),
                name == COORD
            );
            assert_eq!(proof["oracle_source_commit"].is_string(), name == COORD);
            let commands = proof["commands"].as_array().unwrap();
            for (i, command) in [(4, "rustc"), (5, "cargo")] {
                assert_eq!(
                    commands[i]["argv"],
                    json!(crate::support::cmd([command, "+1.100.0", "-vV"]))
                );
            }
            if name == COORD {
                for i in [7, 9] {
                    assert_eq!(
                        commands[i]["argv"],
                        json!(crate::support::cmd([
                            "cargo",
                            "+1.100.0",
                            "clean",
                            "--offline",
                            "--locked",
                            "-p",
                            "write-coordinator"
                        ]))
                    );
                }
            }
            for (i, suffix) in ["baseline", "mutant"].into_iter().enumerate() {
                let target = Path::new(proof["results"][i]["target"].as_str().unwrap());
                let expected = if name == COORD {
                    PathBuf::from("private/build/debug")
                } else {
                    PathBuf::from(format!("private/build-{name}-debug-{suffix}"))
                };
                assert!(target.ends_with(expected));
            }
        }
        Ok(())
    }

    #[test]
    fn offline_windows_audit_rechecks_auxiliary_files_after_restoration() -> Result<()> {
        let (result, proof) = replay(RNG, Some(Profile::Debug), "drift")?;
        let reason = "source inventory changed: validation";
        assert!(result.is_err_and(|e| e.to_string() == reason));
        assert_eq!(proof["failure"], reason);
        assert_eq!(proof["restored"], true);
        assert_eq!(proof["passed"], false);
        assert!(proof["source_unchanged"].is_null());
        Ok(())
    }

    #[test]
    fn offline_windows_batch_checks_every_selection_and_invocation() -> Result<()> {
        let (result, proof) = replay(RNG, Some(Profile::Debug), "batch")?;
        assert!(result.is_ok(), "{result:?}");
        let first = &proof["commands"][0];
        assert_eq!(
            first["argv"],
            json!(crate::support::cmd(["git", "rev-parse", "HEAD"]))
        );
        assert_eq!(
            first["report"],
            json!(Report {
                exit: Some(0),
                cleanup_verified: true,
                ..Default::default()
            })
        );
        assert_eq!(
            first["stdout_sha256"],
            format!("{:x}", sha2::Sha256::digest([b'a'; 40]))
        );
        assert_eq!(
            first["stderr_sha256"],
            format!("{:x}", sha2::Sha256::digest(b""))
        );
        assert_eq!(
            proof["selected"],
            json!(["windows-rng-status-negative", RNG])
        );
        assert_eq!(
            proof["copied_source_sha256"].as_object().map(|m| m.len()),
            Some(2)
        );
        assert_eq!(proof["source_unchanged"], true);
        assert_eq!(proof["results"].as_array().map(|r| r.len()), Some(4));
        for (i, name) in ["windows-rng-status-negative", RNG].into_iter().enumerate() {
            for n in 0..2 {
                let row = &proof["results"][2 * i + n];
                assert_eq!(row["case"]["name"], name);
                assert_eq!(row["mutant"], n == 1);
                assert_eq!(row["passed"], true);
            }
        }
        let (result, proof) = replay(COORD, Some(Profile::Release), "default")?;
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(proof["passed"], true);
        assert_eq!(proof["commands"].as_array().map(|r| r.len()), Some(13));
        let (result, proof) = replay(RNG, None, "unavailable")?;
        assert!(result.is_err_and(|e| e.to_string() == "fixture metadata unavailable"));
        assert_eq!(proof["passed"], false);
        assert_eq!(
            proof["commands"][1]["error"],
            "fixture metadata unavailable"
        );
        let (result, proof) = replay(RNG, Some(Profile::Debug), "drift")?;
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("source inventory changed: validation")
        );
        assert_eq!(proof["passed"], false);

        // The second selected case lives in a different source file.
        let tmp = Scratch::new(&std::env::temp_dir(), "coordinator-preflight")?;
        let root = tmp.path();
        let native = root.join("apps/write-coordinator/src/native");
        fs::create_dir_all(&native)?;
        fs::write(
            native.join("protocol.rs"),
            include_str!("../../apps/write-coordinator/src/native/protocol.rs"),
        )?;
        fs::write(native.join("service.rs"), "changed")?;
        let mut opts = options(COORD);
        opts.prefixes.push("r1-coordinator-queue-deadline".into());
        let rejected = run(&Run::new(root.to_owned()), opts);
        assert_eq!(
            rejected.err().map(|e| e.to_string()).as_deref(),
            Some("Windows source changed from the reviewed fixture")
        );
        assert!(!root.join("private").exists());
        Ok(())
    }

    #[test]
    fn offline_windows_replays_original_and_mutated_bytes_in_each_selected_profile() -> Result<()> {
        for (name, selection, profiles) in [
            (RNG, None, vec!["debug", "release"]),
            (LOGICAL, Some(Profile::Debug), vec!["debug"]),
            (COORD, Some(Profile::Release), vec!["release"]),
        ] {
            let (result, proof) = replay(name, selection, "ok")?;
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(proof["passed"], true);
            assert_eq!(proof["restored"], true);
            assert_eq!(proof["source_unchanged"], true);
            assert_eq!(proof["selected"], json!([name]));
            assert_eq!(proof["profiles"], json!(profiles));
            let rows = proof["results"].as_array().unwrap();
            assert_eq!(rows.len(), 2 * profiles.len());
            for (i, row) in rows.iter().enumerate() {
                assert_eq!(row["profile"], profiles[i / 2]);
                assert_eq!(row["mutant"], i % 2 == 1);
                assert_eq!(row["passed"], true);
                assert_eq!(row["expected_assertion"].is_string(), i % 2 == 1);
            }
            assert_ne!(rows[0]["source_sha256"], rows[1]["source_sha256"]);
            assert_ne!(rows[0]["binary_sha256"], rows[1]["binary_sha256"]);
        }
        Ok(())
    }

    #[test]
    fn offline_windows_rejects_drift_false_detections_and_incomplete_cleanup() -> Result<()> {
        for (name, change, reason) in [
            (RNG, "host", "native Windows MSVC toolchain required"),
            (LOGICAL, "files", "source file list changed"),
            (RNG, "head", "source HEAD changed"),
            (RNG, "unrelated", "baseline or mutant contract failed"),
            (RNG, "retirement", "baseline or mutant contract failed"),
            (COORD, "clean", "coordinator cleanup failed"),
        ] {
            let (result, proof) = replay(name, Some(Profile::Debug), change)?;
            assert!(
                result.is_err_and(|e| e.to_string().starts_with(reason)),
                "{change}"
            );
            assert_eq!(proof["passed"], false);
            assert!(proof["failure"].as_str().unwrap().starts_with(reason));
            if change != "host" {
                assert_eq!(proof["restored"], true);
            }
        }
        Ok(())
    }

    #[test]
    fn offline_windows_selection_lists_all_and_rejects_unknown_contracts() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "select")?;
        let driver = Run::new(tmp.path().into());
        let mut all = options(RNG);
        all.list = true;
        all.prefixes.clear();
        assert!(run(&driver, all).is_ok());
        assert_eq!(LISTED.take(), ["windows-rng-status-negative", RNG]);
        let mut case = windows_cases()?.cases.remove(0);
        case.name = "unregistered".into();
        assert!(
            assertion(&case).is_err_and(|e| e.to_string() == "unknown Windows mutation contract")
        );
        case.target = "--test".into();
        assert!(
            artifact_path("", &case)
                .is_err_and(|e| e.to_string() == "unsupported Windows test target")
        );
        Ok(())
    }

    #[test]
    fn offline_second_case_must_belong_to_the_same_package() -> Result<()> {
        let rng = windows_cases()?;
        assert_eq!(rng.cases.len(), 2);
        SECOND_FIELD.set(Some(("package", json!("weekend-db-typed"))));
        assert_eq!(
            windows_cases().err().map(|e| e.to_string()).as_deref(),
            Some("Windows RNG mutation scope changed")
        );
        let coordinator = coordinator_cases()?;
        let expected = format!(
            "coordinator mutation scope changed: {}",
            coordinator.cases[1].name
        );
        SECOND_FIELD.set(Some(("package", json!("weekend-db-typed"))));
        assert_eq!(
            coordinator_cases().err().map(|e| e.to_string()),
            Some(expected)
        );
        Ok(())
    }

    #[test]
    fn offline_windows_selection_rejects_mixed_registries_and_empty_sets() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "select")?;
        let driver = Run::new(tmp.path().into());
        for name in [COORD, LOGICAL, RNG] {
            let mut opts = options(name);
            opts.list = true;
            assert!(run(&driver, opts).is_ok());
        }
        for name in [COORD, LOGICAL] {
            let mut opts = options(name);
            opts.prefixes.push(RNG.into());
            assert_eq!(
                run(&driver, opts).unwrap_err().to_string(),
                "select a single Windows mutation registry"
            );
        }
        assert_eq!(
            run(&driver, options("absent")).unwrap_err().to_string(),
            "no mutation cases selected"
        );
        let mut opts = options(RNG);
        opts.release = true;
        assert!(run(&driver, opts).is_err());
        assert!(!tmp.path().join("private").exists());
        Ok(())
    }
}

#[cfg(all(test, unix))]
use crate::support::win;

// In the Windows build super::inventory loads this registry.
#[cfg(all(test, unix))]
fn inventory() -> Result<Inventory> {
    parse_inventory(include_str!("../tests/mutations-windows.json"))
}

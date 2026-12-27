#[cfg(test)]
mod tests_workloads {
    use super::*;
    use crate::support::{Scratch, sha};
    const HOST: &str = "aarch64-unknown-linux-gnu";
    fn record(dir: &Path, label: &str, cwd: &str, argv: Value, stdout: &str) -> Value {
        let out = format!("{label}.stdout.log");
        let err = format!("{label}.stderr.log");
        fs::write(dir.join(&out), stdout).unwrap();
        fs::write(dir.join(&err), "").unwrap();
        let report = json!({"stopped":false,"timed_out":false,"cancelled":false,
            "cleanup_verified":true,"cleanup_failure":null,"failure":null,
            "returncode":0,"stdout_bytes":stdout.len(),"stderr_bytes":0});
        fs::write(
            dir.join(format!("{label}.process.json")),
            report.to_string(),
        )
        .unwrap();
        json!({"name":label,"argv":argv,"cwd":cwd,"exit_code":0,"passed":true,
            "stdout":out,"stderr":err,"supervision":report,"expected_exit":null,"invocation_error":null})
    }
    fn write_evidence(dir: &Path, e: &Value) -> String {
        let file = dir.join("evidence.json");
        fs::write(&file, e.to_string()).unwrap();
        sha(&file).unwrap()
    }
    // This is a transcript. Neither the recorded paths nor the payloads execute.
    fn transcript(dir: &Path, source: &str, pin: &str, roundtrip: bool) -> String {
        fs::create_dir_all(dir).unwrap();
        let workspace = "/recorded";
        let package = if roundtrip {
            "/recorded/target/coordinator-delivered/coordinator-private-package"
        } else {
            "/recorded/target/coordinator-private-package"
        };
        let stage = if roundtrip { "roundtrip" } else { "recovery" };
        let output = format!("{workspace}/target/coordinator-package-{stage}");
        let compiler = format!("host: {HOST}");
        let mut commands = vec![
            record(
                dir,
                "source",
                workspace,
                json!(["git", "rev-parse", "HEAD"]),
                source,
            ),
            record(
                dir,
                "dirty",
                workspace,
                json!(["git", "status", "--porcelain"]),
                "",
            ),
            record(dir, "rustc", workspace, json!(["rustc", "-Vv"]), &compiler),
            record(
                dir,
                "cargo",
                workspace,
                json!(["cargo", "-V"]),
                "cargo 1.100.0",
            ),
        ];
        let mut profiles = json!({});
        let mut transcript = String::from("running 1 test\n");
        for (prefix, revision, value, sequence) in [(0, 5, 42, 1), (1, 6, 99, 2)] {
            for forwarded in [0, 1] {
                transcript.push_str(&format!("pending-restore prefix={prefix} forwarded={forwarded} revision={revision} value={value} receipt_sequence={sequence} second_reply_lost=true local_replay_stable=true retained_roots=2 originals_preserved=true\n"));
            }
        }
        transcript.push_str(&format!("test {TEST} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.2s\n"));
        for mode in ["debug", "release"] {
            let bin = format!("binaries/{mode}");
            fs::create_dir_all(dir.join(&bin)).unwrap();
            let driver = format!("{output}/{bin}/writers");
            let runtime = format!("{output}/runtime-{mode}");
            let source = format!("{package}/rust-source");
            let mut argv = json!([
                "cargo",
                "test",
                "--offline",
                "--locked",
                "--no-run",
                "--message-format=json",
                "--manifest-path",
                format!("{source}/apps/write-coordinator/Cargo.toml"),
                "--target-dir",
                format!("{output}/cargo-target"),
                "--test",
                "writers"
            ]);
            if mode == "release" {
                argv.as_array_mut().unwrap().push(json!("--release"));
            }
            commands.push(record(dir, &format!("{mode}-build"), &source, argv, ""));
            commands.push(record(
                dir,
                &format!("{mode}-list"),
                &runtime,
                json!([driver, "--list", "--format=terse", "--exact", TEST]),
                &format!("{TEST}: test"),
            ));
            commands.push(record(
                dir,
                &format!("{mode}-recover"),
                &runtime,
                json!([driver, "--exact", TEST, "--nocapture"]),
                &transcript,
            ));
            profiles[mode] = json!({"verified":true,"build_paths_retired":true});
            for (role, name) in [("driver", "writers"), ("cli", "write-coordinator")] {
                let file = dir.join(&bin).join(name);
                fs::write(&file, format!("{mode} {name}")).unwrap();
                profiles[mode][role] = json!(format!("{output}/{bin}/{name}"));
                profiles[mode][format!("{role}_sha256")] = json!(sha(&file).unwrap());
            }
        }
        write_evidence(
            dir,
            &json!({"source":source,"rustc":compiler,"dirty":false,"passed":true,
            "package_unchanged":true,"package":{"path":package,"source":source,"manifest_sha256":pin},
            "profiles":profiles,"commands":commands,"cargo":"cargo 1.100.0",
            "artifact_sha256":delivery::inventory(dir).unwrap()}),
        )
    }
    #[test]
    fn offline_windows_replay_checks_backslashes_stream_names_and_executable_suffixes() -> Result<()>
    {
        let root = Scratch::new(&std::env::temp_dir(), "coordinator-layout")?;
        let dir = root.path().join("copy");
        let source = "d".repeat(40);
        let compiler = "host: x86_64-pc-windows-msvc";
        let manifest = json!({"source":source,"toolchain":compiler});
        transcript(&dir, &source, "pin", false);
        let (mut e, _) = read_json_hashed(&dir.join("evidence.json"))?;
        fs::remove_file(dir.join("evidence.json"))?;
        // Construct the recorded paths separately from the host filesystem.
        let win = |v: &Value| format!("C:{}", v.as_str().unwrap().replace('/', "\\"));
        e["rustc"] = json!(compiler);
        e["package"]["path"] = json!(win(&e["package"]["path"]));
        fs::write(dir.join("rustc.stdout.log"), compiler)?;
        for mode in ["debug", "release"] {
            let profile = &mut e["profiles"][mode];
            for (key, name) in [("driver", "writers"), ("cli", "write-coordinator")] {
                let file = dir.join("binaries").join(mode).join(name);
                fs::rename(&file, file.with_extension("exe"))?;
                profile[key] = json!(format!("{}.exe", win(&profile[key])));
            }
        }
        for row in e["commands"].as_array_mut().unwrap() {
            let name = row["name"].as_str().unwrap();
            let mut args = row["argv"].clone();
            let cwd = win(&row["cwd"]);
            if name.ends_with("-build") {
                args[7] = json!(format!("{cwd}\\apps/write-coordinator/Cargo.toml"));
                args[9] = json!(win(&args[9]));
            } else if name.ends_with("-list") || name.ends_with("-recover") {
                args[0] = json!(format!("{}.exe", win(&args[0])));
            }
            let mut cmd = json!({"label":name,"passed":true,"argv":args,"cwd":cwd,
                "cleanup_verified":true,"exit_code":0,"expected_exit_code":0,
                "report":{"exit":0,"stopped":false,"cleanup_verified":true,"timed_out":false,
                          "output_exceeded":false,"failure":null}});
            for stream in ["stdout", "stderr"] {
                let saved = dir.join(format!("{name}.{stream}"));
                fs::rename(dir.join(format!("{name}.{stream}.log")), &saved)?;
                cmd[format!("{stream}_sha256")] = json!(sha(&saved)?);
            }
            fs::remove_file(dir.join(format!("{name}.process.json")))?;
            *row = cmd;
        }
        e["artifact_sha256"] = json!(delivery::inventory(&dir)?);
        let verify = |report: &Value| {
            replay(
                &dir,
                &write_evidence(&dir, report),
                "recovery",
                &manifest,
                "pin",
                true,
            )
        };
        let result = verify(&e);
        assert!(result.is_ok(), "{result:?}");
        e["profiles"]["release"]["cli"] = json!("write-coordinator");
        assert_eq!(
            verify(&e).err().map(|e| e.to_string()).as_deref(),
            Some("wrong release cli")
        );
        Ok(())
    }
    #[test]
    fn both_receipts_bind_source_profiles_and_the_last_recovery_command() {
        let root = Scratch::new(&std::env::temp_dir(), "offline-coordinator").unwrap();
        let original = root.path().to_owned();
        let package = original.join("coordinator-private-package");
        let source = "a".repeat(40);
        for (path, bytes) in FIXTURES {
            let target = package.join("rust-source").join(path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, *bytes).unwrap();
        }
        let manifest = package.join("manifest.json");
        fs::write(&manifest,json!({"source":source,"source_id":source,"toolchain":format!("host: {HOST}"),
             "verified":true,"candidate_eligible":true,"relocation_verified":true,"rust_source":{"native_compile_verified":true},
             "cargo_feature_mask":3,"runtime_feature_mask":3,"sha256":delivery::inventory(&package).unwrap()}).to_string()).unwrap();
        let pin = sha(&manifest).unwrap();
        let roundtrip = original.join("roundtrip");
        let first = transcript(
            &original.join("coordinator-package-recovery"),
            &source,
            &pin,
            false,
        );
        let second = transcript(&roundtrip, &source, &pin, true);
        let replay = |second: &str| {
            run(Options {
                original: original.clone(),
                roundtrip: roundtrip.clone(),
                original_sha256: first.clone(),
                roundtrip_sha256: second.to_owned(),
                revision: source.clone(),
                host: HOST.into(),
            })
        };
        assert!(replay(&second).is_ok());
        // Submit changed metadata under a fresh pin, rather than
        // invalidating the outer digest and missing the inner checks.
        let (clean, _) = read_json_hashed(&roundtrip.join("evidence.json")).unwrap();
        let (m, _) = read_json_hashed(&manifest).unwrap();
        for (field, value, reason) in [
            (
                "/commands/1/argv/1",
                json!("other"),
                "wrong invocation at dirty",
            ),
            (
                "/profiles/debug/cli_sha256",
                json!("other"),
                "wrong debug cli",
            ),
            (
                "/profiles/release/verified",
                json!(false),
                "incomplete release",
            ),
        ] {
            let mut bad = clean.clone();
            *bad.pointer_mut(field).unwrap() = value;
            let fresh = write_evidence(&roundtrip, &bad);
            let result = super::replay(&roundtrip, &fresh, "roundtrip", &m, &pin, false);
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), Some(reason));
        }
        assert_eq!(write_evidence(&roundtrip, &clean), second);
        // A consistent manifest cannot authorize a changed test fixture.
        let changed = FIXTURES[1].0;
        let path = package.join("rust-source").join(changed);
        fs::write(&path, b"changed").unwrap();
        let mut modified = m.clone();
        modified["sha256"][format!("rust-source/{changed}")] = json!(sha(&path).unwrap());
        fs::write(&manifest, modified.to_string()).unwrap();
        let error = replay(&second).err().map(|e| e.to_string());
        assert_eq!(error, Some(format!("fixture mismatch at {changed}")));
        fs::write(path, FIXTURES[1].1).unwrap();
        fs::write(&manifest, m.to_string()).unwrap();
        assert!(
            replay(&first)
                .unwrap_err()
                .to_string()
                .contains("incorrect roundtrip pin")
        );
        let (e, _) = read_json_hashed(&roundtrip.join("evidence.json")).unwrap();
        for (ptr, wrong, reason) in [
            ("/commands/9/argv/1", json!("--list"), "wrong invocation"),
            (
                "/profiles/release/build_paths_retired",
                json!(false),
                "incomplete release",
            ),
            (
                "/profiles/debug/driver_sha256",
                json!("bad"),
                "wrong debug driver",
            ),
            ("/commands/9/supervision/stopped", json!(true), "wrong step"),
            (
                "/package/manifest_sha256",
                json!("other"),
                "wrong coordinator",
            ),
        ] {
            let mut bad = e.clone();
            *bad.pointer_mut(ptr).unwrap() = wrong;
            let error = replay(&write_evidence(&roundtrip, &bad)).unwrap_err();
            assert!(error.to_string().contains(reason), "{ptr}: {error}");
        }
        assert_eq!(write_evidence(&roundtrip, &e), second);
        fs::write(roundtrip.join("release-recover.stdout.log"), "truncated").unwrap();
        assert!(
            replay(&second)
                .unwrap_err()
                .to_string()
                .contains("payload inventory mismatch")
        );
    }
}

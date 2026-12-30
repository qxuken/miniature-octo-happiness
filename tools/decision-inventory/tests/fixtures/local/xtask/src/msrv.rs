// The disposable controller replaces current_exe and the APFS admission
// query. Neither its scripted package receipts nor this synthetic volume
// are evidence of an installed compiler, package or physical filesystem.
#[cfg(unix)]
fn fixture_task(root: &Path) -> std::io::Result<PathBuf> {
    let task = root.join("bin/xtask");
    if fs::read_to_string(&task)?.starts_with("#!/bin/sh\nset -eu\n# offline minimum\n") {
        Ok(task)
    } else {
        Err(std::io::Error::other("fixture task required"))
    }
}

#[cfg(target_os = "macos")]
fn offline_volume(path: &Path) -> Result<Value> {
    ensure!(
        path.is_dir() && path.starts_with(dunce::canonicalize(std::env::temp_dir())?),
        "private volume transcript only"
    );
    Ok(json!({"fixture":true}))
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};

    fn replay(root: &Path, isolated: bool, changed: bool, odin: bool) -> Result<Value> {
        let mut driver = fixture(root)?;
        let bin = root.join("bin");
        let out = root.join("evidence");
        let renamed = "crates/weekend-db-typed/tests/renamed/Cargo.lock";
        let (machine, host) = if cfg!(target_os = "macos") {
            ("arm64", "aarch64-apple-darwin".to_owned())
        } else {
            (
                std::env::consts::ARCH,
                format!("{}-unknown-linux-gnu", std::env::consts::ARCH),
            )
        };
        let rustc = format!("release: 1.100.0\nhost: {host}");
        let library = Platform::host()?.library();
        driver.env.insert(path("CARGO_NET_OFFLINE"), path("false"));
        driver
            .env
            .insert(path("WEEKEND_DB_SOURCE_ID"), path("stale"));
        driver.env.insert(path("LIBRARY"), path(library));
        driver.env.insert(path("MACHINE"), path(machine));
        driver.env.insert(path("COMPILER"), path(&rustc));
        fs::create_dir_all(root.join(renamed).parent().unwrap())?;
        fs::write(root.join(renamed), "renamed")?;
        fs::write(root.join("Cargo.lock"), "workspace")?;
        fs::write(root.join("Cargo.toml"), "[package]\nrust-version='1.100'")?;
        if changed {
            fs::write(root.join("dirty-after"), "yes")?;
        }
        script(
            &bin.join("git"),
            r#"case "$1" in
rev-parse) printf demo ;;
status) if [ -f dirty-after ] && [ -f tested ]; then printf changed; fi ;;
ls-files) printf '100644 aaa 0\tCargo.lock\n100644 bbb 0\tcrates/weekend-db-typed/tests/renamed/Cargo.lock\n' ;;
hash-object) printf 'aaa\nbbb\n' ;;
*) exit 1 ;;
esac"#,
        )?;
        script(
            &bin.join("uname"),
            r#"case "$1" in
-a) printf kernel ;;
-m) test -d "$TMPDIR"; printf '%s' "$MACHINE" ;;
*) exit 1 ;;
esac"#,
        )?;
        script(
            &bin.join("findmnt"),
            r#"printf '{"filesystems":[{"fstype":"ext4","fixture":true}]}'"#,
        )?;
        script(
            &bin.join("rustc"),
            r#"test "$1" = -Vv
printf '%s' "$COMPILER""#,
        )?;
        script(
            &bin.join("cargo"),
            r#"test "$CARGO_NET_OFFLINE" = true
test -z "${WEEKEND_DB_SOURCE_ID+x}"
case "$1" in
-V) printf 'cargo 1.100.0' ;;
fmt) test "$2" = --all ;;
test|run|build|clippy) test "$2" = --locked ;;
*) exit 1 ;;
esac"#,
        )?;
        script(
            &bin.join("cc"),
            r#"while [ "$#" -gt 2 ]; do shift; done
test "$1" = -o
case "$2" in "$CARGO_TARGET_DIR"/*) ;; *) exit 1 ;; esac
/bin/mkdir -p "${2%/*}"
/bin/cp "$FIXTURE/bin/client" "$2""#,
        )?;
        script(
            &bin.join("client"),
            r#"case "$0" in
*/release/c-file) test "$#" = 1; : > "$FIXTURE/tested" ;;
*/debug/c-file) test "$#" = 1 ;;
*/c-memory|*/c-threads) test "$#" = 0 ;;
*) exit 1 ;;
esac"#,
        )?;
        script(
            &bin.join("xtask"),
            r#"# offline minimum
case "$1" in
package)
    test "$2" = --output
    case "$3" in "$FIXTURE/evidence"/*) ;; *) exit 1 ;; esac
    /bin/mkdir -p "$3"
    /bin/cp "$FIXTURE/${3##*/}.json" "$3/manifest.json"
    /bin/cp "$FIXTURE/inert" "$3/$LIBRARY" ;;
artifact-trace)
    test "$4" = --output
    test "$5" = "$FIXTURE/evidence/trace"
    /bin/mkdir "$5"
    /bin/cp "$FIXTURE/proof" "$5/evidence.json" ;;
 windows-consumers) test "$2" = --library ;;
abi-smoke) test "$#" = 2 ;;
*) exit 1 ;;
esac"#,
        )?;

        fs::write(root.join("inert"), "fixture library")?;
        let lock = sha(&root.join("Cargo.lock"))?;
        let mut base = json!({"source":"demo","source_id":"demo","dirty_status":"","verified":true,
          "candidate_eligible":true,"toolchain":rustc,"cargo":"cargo 1.100.0","lockfile_sha256":lock,
          "source_files_sha256":{"Cargo.lock":lock},"attribution_inputs_complete":true,
          "relocation_verified":true,"panic_strategy":"unwind","runtime_feature_mask":3,
          "cargo_feature_mask":3,"rust_source":{"native_compile_verified":true},
          "requested_profiles":{"odin":false}});
        if odin {
            script(&bin.join("odin"), "exit 91")?;
            base["requested_profiles"]["odin"] = json!(true);
            base["odin"] = json!({"verified": true, "compiler_sha256":sha(&bin.join("odin"))?});
        }
        fs::write(root.join("package.json"), base.to_string())?;
        let pin = sha(&root.join("package.json"))?;
        let expected = crate::trace_model::EXPECTED_SHA256;
        let mut proof = json!({"passed":true,"verified":true,"engine_source_id":"demo",
          "package_manifest_sha256":pin,"source_manifest_sha256":pin,"trace_cells":134,
          "native":{"library_sha256":sha(&root.join("inert"))?,"languages":["rust","c"],
          "transcript_sha256":{"rust":expected,"c":expected}}});
        if odin {
            let native = &mut proof["native"];
            native["tool_binary_sha256"][bin.join("odin").to_str().unwrap()] =
                base["odin"]["compiler_sha256"].clone();
            native["languages"] = json!(["rust", "c", "odin"]);
            native["transcript_sha256"]["odin"] = json!(expected);
        }
        fs::write(root.join("proof"), proof.to_string())?;
        for (name, mask) in [("base", 0), ("replication", 1), ("crdt", 2)] {
            let mut receipt = base.clone();
            receipt["runtime_feature_mask"] = json!(mask);
            receipt["cargo_feature_mask"] = json!(mask);
            receipt["features"] = json!(if mask == 0 { "" } else { name });
            fs::write(root.join(format!("{name}.json")), receipt.to_string())?;
        }
        let result = run(
            &driver,
            Options {
                output: out.clone(),
                odin,
                isolated,
            },
        );
        if changed {
            assert_eq!(
                result.unwrap_err().to_string(),
                "qualification modified checkout"
            );
        } else {
            assert_eq!(result.err().map(|e| format!("{e:#}")), None);
        }
        let receipt = delivery::read_json(&out.join("evidence.json"))?;
        for (label, tail) in [
            (
                "native-package",
                &["--features", "crdt,replication", "--rust-source"][..],
            ),
            ("package-base", &[]),
            ("package-replication", &["--features", "replication"]),
            ("package-crdt", &["--features", "crdt"]),
        ] {
            if !isolated && label != "native-package" {
                continue;
            }
            let command = receipt["commands"]
                .as_array()
                .unwrap()
                .iter()
                .find(|cmd| cmd["name"] == label);
            assert!(command.is_some());
            let mut expected = tail.to_vec();
            if odin {
                expected.push("--odin");
            }
            assert_eq!(
                command.unwrap()["argv"].as_array().unwrap()[4..],
                json!(expected).as_array().unwrap()[..]
            );
        }
        Ok(receipt)
    }

    #[test]
    fn windows_controller_checks_native_consumers_for_each_profile() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "minimum-consumers")?;
        let root = dunce::canonicalize(tmp.path())?;
        let receipt = crate::support::windows_controller(|| replay(&root, false, false, false))?;
        let rows = receipt["commands"].as_array().unwrap();
        for profile in ["debug", "release"] {
            let row = rows
                .iter()
                .find(|r| r["name"] == format!("{profile}-native-consumers"));
            assert!(row.is_some(), "{profile}");
            let lib = root
                .join("evidence/build")
                .join(profile)
                .join("weekend_db.dll");
            assert_eq!(
                row.unwrap()["argv"],
                json!([
                    root.join("bin/xtask"),
                    "windows-consumers",
                    "--library",
                    lib
                ])
            );
        }
        Ok(())
    }

    #[test]
    fn minimum_uses_both_profiles_and_binds_the_last_lock_check() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "minimum-offline")?;
        let receipt = replay(&dunce::canonicalize(tmp.path())?, true, false, false)?;
        assert_eq!(receipt["passed"], true);
        assert_eq!(receipt["minimum_version"], "1.100.0");
        assert_eq!(receipt["volume"]["fixture"], true);
        assert_eq!(receipt["isolated"].as_object().unwrap().len(), 3);
        assert_eq!(receipt["delivery"]["languages"], json!(["rust", "c"]));
        assert_eq!(receipt["delivery"]["odin_verified"], false);
        let names: Vec<_> = receipt["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["name"].as_str().unwrap())
            .collect();
        for profile in ["debug", "release"] {
            assert!(names.contains(&format!("{profile}-compile").as_str()));
            assert!(names.contains(&format!("{profile}-17").as_str()));
        }
        assert!(names.ends_with(&["after-lock-index", "after-lock-bytes", "final-status"]));
        assert!(
            receipt["artifact_sha256"]
                .get("package/manifest.json")
                .is_some()
        );
        Ok(())
    }

    #[test]
    fn minimum_binds_the_odin_compiler_and_isolated_features() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "minimum-with-odin")?;
        let receipt = replay(&dunce::canonicalize(tmp.path())?, true, false, true)?;
        assert_eq!(receipt["passed"], true);
        assert_eq!(
            receipt["delivery"]["languages"],
            json!(["rust", "c", "odin"])
        );
        assert_eq!(receipt["delivery"]["odin_verified"], true);
        assert_eq!(receipt["isolated"].as_object().unwrap().len(), 3);
        Ok(())
    }
    #[test]
    fn changed_checkout_after_release_rejects_a_valid_trace() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "minimum-drift")?;
        let receipt = replay(&dunce::canonicalize(tmp.path())?, false, true, false)?;
        assert_eq!(receipt["passed"], false);
        assert!(receipt.get("isolated").is_none());
        assert!(receipt.get("artifact_sha256").is_none());
        assert_eq!(receipt["delivery"]["trace_cells"], 134);
        Ok(())
    }
}

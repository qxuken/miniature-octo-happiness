#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn attestation_distinguishes_path_aliases_from_every_other_field() -> Result<()> {
        let dll = r"C:\app\weekend_db.dll";
        let digest = "a".repeat(64);
        let source = "e".repeat(40);
        let row = json!({"schema":1,"phase":"after","pid":27,"loaded_dll":r"\\?\C:\APP\bin\..\weekend_db.dll","sha256":digest,"source_id":source,"abi":1,"format":2,"features":3});
        let check = |record: &Value| attestation(record, "after", dll, &digest, &source, 3, 27);
        assert!(check(&row).is_ok());
        for (key, value) in [
            ("abi", json!(2)),
            ("features", json!(1)),
            ("format", json!(3)),
            ("phase", json!("before")),
            ("pid", json!("27")),
            ("schema", json!(true)),
            ("sha256", json!("e".repeat(64))),
            ("source_id", json!("a".repeat(40))),
            ("loaded_dll", json!("D:/app/weekend_db.dll")),
        ] {
            let mut changed = row.clone();
            changed[key] = value;
            let expected = if key == "loaded_dll" {
                "wrong DLL actually loaded".into()
            } else {
                format!("loader proof type/value mismatch: {key}")
            };
            assert_eq!(check(&changed).err().map(|e| e.to_string()), Some(expected));
        }
        Ok(())
    }

    #[test]
    fn changed_hand_computed_oracle_rejects_the_trace() -> Result<()> {
        let bad = case("changed", trace_model::fixed(2)?, Some("unrelated"));
        assert!(bad.is_err_and(|e| e.to_string() == "hand-computed trace control changed"));
        let inferred = case("derived", trace_model::fixed(2)?, None);
        assert!(inferred.is_ok_and(|data| data.expected.is_some()));
        Ok(())
    }

    #[test]
    fn a_current_directory_segment_keeps_the_loader_parent() {
        assert_eq!(
            canonical_windows(r"D:\lib\.\A.DLL").as_deref().ok(),
            Some(r"d:\lib\a.dll")
        );
        assert_eq!(
            canonical_windows(r"D:\lib\..\A.DLL").as_deref().ok(),
            Some(r"d:\a.dll")
        );
    }

    #[test]
    fn loader_aliases_stay_within_the_selected_drive_or_unc_share() {
        for (raw, expected) in [
            (
                r"\\?\UNC\host\share\folder\.\..\..\A.DLL",
                r"\\host\share\a.dll",
            ),
            (r"D:\keep\.\one\..\two", r"d:\keep\two"),
            (r"\\host\share\..\..\B.DLL", r"\\host\share\b.dll"),
            (r"\\?\D:\folder\..\a.dll", r"d:\a.dll"),
            ("D:/./../A.dll", r"d:\a.dll"),
            ("X:/", r"x:\"),
        ] {
            let normalized = canonical_windows(raw);
            assert_eq!(normalized.as_deref().ok(), Some(expected), "{raw}");
        }
        for bad in [r"\\host", "relative.dll", "X:", "1:/root", "X:/a\0b"] {
            assert!(canonical_windows(bad).is_err(), "{bad}");
        }
        assert!(hash("0a9f", 4));
        assert!(!hash("0a9f", 3));
        assert!(!hash("0G9f", 4));
        assert!(!hash("A", 1));
        assert!(!hash("g", 1));
    }

    #[test]
    fn only_declared_features_and_all_three_payloads_can_pass() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-feature-matrix")?;
        let root = tmp.path();
        let payloads = ["weekend_db.dll", "weekend_db.dll.lib", "weekend_db.h"];
        for name in payloads {
            fs::write(root.join(name), name)?;
        }
        let pin = root.join("manifest.json");
        let authority = delivery::inventory(root)?;
        let mut manifest = json!({"verified":true,"candidate_eligible":true,"dirty_status":"",
            "source":"e".repeat(40),"source_id":"e".repeat(40),"sha256":authority,
            "toolchain":"host: x86_64-pc-windows-msvc"});
        let check = |data: &Value| -> Result<u32> {
            fs::write(&pin, serde_json::to_vec(data)?)?;
            Ok(verified(root, &sha(&pin)?)?.1)
        };
        for (features, mask) in [
            ("", 0),
            ("replication", 1),
            ("crdt", 2),
            ("crdt,replication", 3),
        ] {
            manifest["features"] = json!(features);
            assert_eq!(check(&manifest).ok(), Some(mask));
        }
        // The declared set and the actual set agree, but the import
        // library is still mandatory even when both siblings are intact.
        let mut no_import = manifest.clone();
        no_import["sha256"]
            .as_object_mut()
            .unwrap()
            .remove(payloads[1]);
        fs::remove_file(root.join(payloads[1]))?;
        let result = check(&no_import);
        assert!(
            result
                .err()
                .is_some_and(|e| e.to_string().contains("missing DLL/import library/header"))
        );
        fs::write(root.join(payloads[1]), payloads[1])?;
        for count in 0..3 {
            let mut missing = manifest.clone();
            for name in &payloads[count..] {
                missing["sha256"].as_object_mut().unwrap().remove(*name);
                fs::remove_file(root.join(name))?;
            }
            let err = check(&missing).unwrap_err();
            assert!(
                err.to_string().contains(if count == 0 {
                    "empty package inventory"
                } else {
                    "missing DLL/import library/header"
                }),
                "{err}"
            );
            for name in &payloads[count..] {
                fs::write(root.join(name), name)?;
            }
        }
        assert_eq!(check(&manifest)?, 3);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn admission_checks_both_package_paths_before_the_native_boundary() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-admission")?;
        let root = dunce::canonicalize(tmp.path())?;
        let pkg = root.join("package");
        fs::create_dir(&pkg)?;
        for name in ["weekend_db.dll", "weekend_db.dll.lib", "weekend_db.h"] {
            fs::write(pkg.join(name), name)?;
        }
        let info = json!({"verified":true,"candidate_eligible":true,"dirty_status":"","features":"",
            "source":"e".repeat(40),"source_id":"e".repeat(40),"sha256":delivery::inventory(&pkg)?,
            "toolchain":"host: x86_64-pc-windows-msvc"});
        let manifest = pkg.join("manifest.json");
        fs::write(&manifest, serde_json::to_vec(&info)?)?;
        let pin = sha(&manifest)?;
        assert_eq!(verified(&pkg, &pin)?.1, 0);
        // The on-disk names are checked before comparing the inventories.
        // This extra entry sorts after the manifest but before the DLL.
        let extra = pkg.join("scratch.");
        fs::write(&extra, [])?;
        assert_eq!(
            verified(&pkg, &pin).err().map(|e| e.to_string()).as_deref(),
            Some("absolute/escaping/ambiguous Windows payload")
        );
        fs::remove_file(extra)?;
        let import = "weekend_db.dll.lib";
        let mut missing = info.clone();
        missing["sha256"].as_object_mut().unwrap().remove(import);
        fs::remove_file(pkg.join(import))?;
        fs::write(&manifest, serde_json::to_vec(&missing)?)?;
        assert_eq!(
            verified(&pkg, &sha(&manifest)?)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("missing DLL/import library/header")
        );
        fs::write(pkg.join(import), import)?;
        fs::write(&manifest, serde_json::to_vec(&info)?)?;
        let attempt = |package, output, manifest_sha256| {
            qualify(
                &mut crate::support::Run::new(root.clone()),
                Options {
                    package,
                    output,
                    manifest_sha256,
                },
                Campaign::State,
            )
        };
        for package in [pkg.clone(), "package".into()] {
            for (output, hash, error) in [
                ("package", pin.clone(), "output already exists"),
                (
                    "outside",
                    "0".repeat(64),
                    "pinned manifest SHA-256 mismatch",
                ),
                ("package/output", pin.clone(), "output overlaps package"),
                (
                    "outside",
                    pin.clone(),
                    "run on native x64 Windows with MSVC",
                ),
            ] {
                let result = attempt(package.clone(), output.into(), hash);
                assert!(
                    matches!(&result,Err(e) if e.to_string()==error),
                    "{result:?}"
                );
            }
        }
        assert!(!pkg.join("output").exists() && !root.join("outside").exists());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_account_for_staged_sources_and_build_profiles() -> Result<()> {
        let state = replay(Campaign::State, true, "staged", None)?;
        let fault = replay(
            Campaign::InjectedFaults { odin: true },
            true,
            "staged",
            None,
        )?;
        for (proof, dir, files) in [
            (
                &state,
                "tools/artifact-trace",
                &[
                    "consumer.c",
                    "windows_consumer.c",
                    "odin/main.odin",
                    "odin/attest_windows.odin",
                ][..],
            ),
            (
                &fault,
                "tools/delivered-faults",
                &["consumer.odin", "consumer_windows.odin"][..],
            ),
        ] {
            for file in files {
                let subdir = if dir.ends_with("faults") { "odin/" } else { "" };
                let staged = &proof["artifact_sha256"][format!("inputs/{subdir}{file}")];
                assert!(staged.is_string());
                assert_eq!(staged, &proof["source_before"][format!("{dir}/{file}")]);
            }
        }
        for (language, profile) in [
            ("c", "/O2 /UNDEBUG /MD /TC /std:c11"),
            ("cpp", "/O2 /UNDEBUG /MD /TP /std:c++17"),
            ("odin", "-o:speed; ODIN_DISABLE_ASSERT=false"),
        ] {
            assert_eq!(state[language]["profile"], profile);
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_after_phase_and_rejection_before_phase_are_independent() -> Result<()> {
        for bad in ["after-pid", "rejection-pid", "legacy-after-pid"] {
            let proof = replay(
                Campaign::State,
                false,
                bad,
                Some("loader proof type/value mismatch: pid"),
            )?;
            assert!(proof["outcomes"].is_null());
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn state_rejects_zero_prefixed_identity_changes_and_uninventoryable_output() -> Result<()> {
        let proof = replay(Campaign::State, false, "zero-prefix", None)?;
        assert!(
            proof["c"]["dll_sha256"]
                .as_str()
                .is_some_and(|s| s.starts_with('0'))
        );
        assert_eq!(proof["outcomes"].as_array().map(|v| v.len()), Some(20));
        let rejected = replay(
            Campaign::State,
            false,
            "unsafe-output",
            Some("package symlink/reparse input"),
        )?;
        assert!(rejected["artifact_sha256"].is_null());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_state_trace_requires_complete_per_language_results() -> Result<()> {
        for odin in [false, true] {
            let proof = replay(Campaign::State, odin, "state", None)?;
            assert_eq!(proof["trace_cells"], 134);
            assert_eq!(proof["trace_sha256"], trace_model::TRACE_SHA256);
            assert_eq!(proof["expected_sha256"], trace_model::EXPECTED_SHA256);
            let rows = proof["outcomes"].as_array().unwrap();
            assert_eq!(rows.len(), if odin { 30 } else { 20 });
            for (language, group) in ["c", "cpp", "odin"].into_iter().zip(rows.chunks_exact(10)) {
                assert_eq!(
                    proof[language]["dll_sha256"],
                    proof["artifact_sha256"][format!("{language}/weekend_db.dll")]
                );
                for (idx, row) in group.iter().enumerate() {
                    assert_eq!(row["language"], language);
                    assert_eq!(row["verified"], true);
                    assert_eq!(row["exit"], u32::from(idx >= 5));
                }
            }
            assert_eq!(proof["odin"]["compiler_sha256"].is_string(), odin);
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_injection_requires_distinct_recovery_and_disabled_control() -> Result<()> {
        for odin in [false, true] {
            let proof = replay(Campaign::InjectedFaults { odin }, odin, "injected", None)?;
            assert_eq!(proof["consumer_language"], if odin { "Odin" } else { "C" });
            assert_eq!(
                proof["disabled_injection"]["exit"],
                if odin { 65 } else { 1 }
            );
            assert_eq!(proof["shim_sha256"].is_string(), odin);
            assert_eq!(proof["disabled_shim_sha256"].is_string(), odin);
            assert_eq!(proof["disabled_consumer_sha256"].is_string(), !odin);
            let cases = proof["outcomes"].as_array().unwrap();
            assert_eq!(cases.len(), 6);
            for (case, rev) in cases.iter().zip([4, 3, 4, 4, 3, 3]) {
                assert_ne!(case["exercise"]["pid"], case["recovery"]["pid"]);
                let row = &case["recovery"]["observation"];
                assert_eq!(row["retained_revision"], 2);
                assert_eq!(row["reopened"], rev);
                assert_eq!(row["final"], 4);
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_exhaustion_preserves_database_until_retry() -> Result<()> {
        for odin in [false, true] {
            let proof = replay(Campaign::DiskFull { odin }, odin, "full", None)?;
            assert_eq!(proof["volume_cleanup"]["offline_fixture"], true);
            assert!(proof["disabled_injection"].is_null());
            assert_eq!(proof["shim_sha256"].is_string(), odin);
            let inventory = &proof["artifact_sha256"];
            assert!(inventory.get("faults/fault-disabled.dll").is_none());
            assert!(inventory.get("faults/disabled.exe").is_none());
            let disk = &proof["disk_full"];
            assert_eq!(disk["reopen_while_full"]["observation"]["reopened"], 3);
            assert_eq!(disk["retry"]["observation"]["final"], 4);
            assert_eq!(disk["free_before_read_only_reopen"], 0);
            assert_eq!(disk["free_after_read_only_reopen"], 0);
            assert_eq!(disk["free_after_removal"], (32 << 20) + 1);
            assert_ne!(disk["full_database_sha256"], disk["retry_database_sha256"]);
            assert_eq!(
                disk["retry_database_sha256"],
                proof["artifact_sha256"]["faults/disk-full/database.wdb"]
            );
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_admission_and_state_reject_partial_transcripts() -> Result<()> {
        for (case, error) in [
            ("wrong-arch", "identified x64 VS"),
            ("empty-tools", "identified x64 VS"),
            ("empty-sdk", "identified x64 VS"),
            ("wrong-compiler", "Odin compiler differs"),
            ("wrong-pid", "loader proof type/value mismatch: pid"),
            ("bad-stdout", "oracle transcript mismatch"),
            ("no-db", "successful trace did not create database"),
            (
                "bad-rejection",
                "rejection control accepted/created database",
            ),
            ("identity-started", "identity control reached trace"),
            ("drift", "runtime DLL changed"),
        ] {
            replay(Campaign::State, true, case, Some(error))?;
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_rejects_invalid_disabled_controls_and_stale_recovery() -> Result<()> {
        for odin in [false, true] {
            for (case, error) in [
                ("repeat-pid", "recovery process identity repeated"),
                ("missing-db", "fault case database missing"),
                ("lost-root", "delivered fault outcome mismatch"),
                ("wrong-exit", "disabled fault control missed"),
                ("wrong-stderr", "disabled fault control missed"),
                ("after-disabled", "disabled fault control missed"),
            ] {
                replay(Campaign::InjectedFaults { odin }, odin, case, Some(error))?;
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn offline_disk_rejections_still_release_the_volume() -> Result<()> {
        for (case, error) in [
            ("wrong-errno", "expected physical disk exhaustion"),
            ("not-full", "private NTFS volume still has"),
            ("modified", "fresh open under exhaustion"),
            ("reclaimed", "fresh open under exhaustion"),
            ("threshold", "ballast removal did not restore headroom"),
            ("repeat-pid", "fresh reopen process identity"),
            ("no-retry", "retry and archived database bytes"),
        ] {
            let proof = replay(Campaign::DiskFull { odin: false }, false, case, Some(error))?;
            assert_eq!(proof["volume_cleanup"]["offline_fixture"], true);
            assert!(proof["disk_full"].is_null());
        }
        Ok(())
    }
}

// This module is appended only in the disposable observation build. The
// controller still performs its own copies, hashing and receipt validation.
// All inputs live under Scratch. Nothing launches a process or mounts a disk.
#[cfg(all(test, unix))]
use offline::{Capacity, call, drive, exhaust, full, replay, space, with_volume, write_proof};
#[cfg(all(test, unix))]
mod offline {
    use super::*;
    use crate::{
        support::{Run, Scratch},
        trace_process::Report,
    };
    use std::{os::unix::fs::PermissionsExt, path::PathBuf};
    type Env = BTreeMap<OsString, OsString>;

    thread_local! {
        static SUMMARY: std::cell::Cell<Option<Value>> = const {std::cell::Cell::new(None)};
    }

    // Observe the final summary without printing a simulated qualification.
    pub(super) fn end(value: Value) {
        assert!(SUMMARY.replace(Some(value)).is_none());
    }

    pub(super) fn replay(
        campaign: Campaign,
        odin: bool,
        case: &str,
        error: Option<&str>,
    ) -> Result<Value> {
        let temp = Scratch::new(&std::env::temp_dir(), "offline-windows-controller")?;
        let root = temp.path();
        let output = root.join(case);
        for name in [
            "Cargo.lock",
            "xtask/Cargo.toml",
            "xtask/src/main.rs",
            "xtask/src/windows_trace.rs",
            "xtask/src/windows_faults.rs",
            "xtask/src/windows_volume.rs",
            "xtask/src/windows_process.rs",
            "xtask/src/trace_process.rs",
            "xtask/src/trace_model.rs",
            "xtask/src/delivery.rs",
            "xtask/src/toolchain.rs",
            "xtask/src/support.rs",
            "xtask/tests/trace-model.json",
            "xtask/tests/trace-v1.expected",
            "xtask/tests/trace-v2.expected",
            "tools/artifact-trace/consumer.c",
            "tools/artifact-trace/windows_consumer.c",
            "tools/artifact-trace/odin/main.odin",
            "tools/artifact-trace/odin/attest_windows.odin",
            "tools/delivered-faults/consumer.c",
            "tools/delivered-faults/consumer.odin",
            "tools/delivered-faults/consumer_windows.odin",
            "tools/delivered-faults/windows_injector.h",
            "tools/delivered-faults/windows_shim.c",
        ] {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, name)?;
        }
        // Satisfy which() with inert private bytes. There is no execution.
        for name in ["cl.exe", "odin.exe"] {
            let p = root.join(name);
            fs::write(&p, name)?;
            fs::set_permissions(p, fs::Permissions::from_mode(0o700))?;
        }
        let pkg = root.join("package");
        fs::create_dir(&pkg)?;
        for name in ["weekend_db.dll", "weekend_db.dll.lib", "weekend_db.h"] {
            fs::write(pkg.join(name), name)?;
        }
        // SHA-256 of the inert bytes "39" begins with zero.
        let source = if case == "zero-prefix" {
            fs::write(pkg.join("weekend_db.dll"), b"39")?;
            "0".repeat(40)
        } else {
            "e".repeat(40)
        };
        let info = json!({"offline_fixture":true,"verified":true,"candidate_eligible":true,"dirty_status":"",
            "source":source,"source_id":source,"sha256":delivery::inventory(&pkg)?,
            "toolchain":"host: x86_64-pc-windows-msvc","features":"crdt,replication",
            "odin":{"verified":odin,"compiler_sha256":sha(&root.join(if case=="wrong-compiler" {"cl.exe"} else {"odin.exe"}))?,"version":"offline"}});
        let manifest = pkg.join("manifest.json");
        fs::write(&manifest, serde_json::to_vec(&info)?)?;
        let pin = sha(&manifest)?;
        let (info, features) = verified(&pkg, &pin)?;
        let result = native(
            &mut Run::new(root.into()),
            &pkg,
            &output,
            &pin,
            info,
            features,
            campaign,
        );
        let record = delivery::read_json(&output.join("evidence.json"));
        assert!(
            matches!(&record, Ok(row) if row["offline_fixture"] == true),
            "{case}: {record:?}"
        );
        let proof = record?;
        let summary = SUMMARY.take();
        let (scope, cases) = match campaign {
            Campaign::State => (
                "Delivered Windows x64 finite state trace for packaged consumers",
                if odin { 30 } else { 20 },
            ),
            Campaign::InjectedFaults { .. } => (
                "Delivered Windows x64 publication errors and fresh-process recovery",
                6,
            ),
            Campaign::DiskFull { .. } => (
                "Delivered Windows x64 publication and recovery on a full private fixed NTFS virtual disk",
                1,
            ),
        };
        assert_eq!(proof["scope"], scope);
        assert_eq!(proof["verified"], false);
        assert_eq!(proof["native_windows_verified"], false);
        assert!(!output.join("volume").exists());
        if let Some(message) = error {
            assert!(summary.is_none());
            assert!(result.is_err());
            let reason = format!("{:#}", result.unwrap_err());
            assert!(reason.contains(message), "{case}: {reason}");
            if case == "unsafe-output" {
                assert_eq!(proof["inventory_failure"], reason);
            } else {
                assert_eq!(proof["failure"], reason);
            }
        } else {
            assert_eq!(result.err().map(|e| format!("{e:#}")), None, "{case}");
            assert!(proof["failure"].is_null());
            assert_eq!(summary.as_ref().map(|s| &s["cases"]), Some(&json!(cases)));
            let summary = summary.as_ref().unwrap();
            assert_eq!(
                summary.get("cells").is_some(),
                matches!(campaign, Campaign::State)
            );
            assert_eq!(
                summary.get("disabled_injection_control").is_some(),
                matches!(campaign, Campaign::InjectedFaults { .. })
            );
            assert_eq!(
                summary.get("volume_cleanup").is_some(),
                matches!(campaign, Campaign::DiskFull { .. })
            );
        }
        assert_eq!(proof["controller_result"], error.is_none());
        Ok(proof)
    }

    pub(super) fn write_proof(output: &Path, proof: &Value) -> Result<()> {
        let mut record = proof.clone();
        assert_eq!(record["verified"], record["native_windows_verified"]);
        record["controller_result"] = record["verified"].take();
        record["offline_fixture"] = json!(true);
        record["verified"] = json!(false);
        record["native_windows_verified"] = json!(false);
        fs::write(output.join("evidence.json"), serde_json::to_vec(&record)?)?;
        Ok(())
    }

    pub(super) fn drive(path: &Path) -> Result<String> {
        Ok(format!("C:{}", path.to_str().context("UTF-8 DLL path")?))
    }

    pub(super) fn runner(run: &Run) -> Result<PathBuf> {
        Ok(run.root.join("xtask/src/main.rs"))
    }

    pub(super) fn compiler_environment(run: &mut Run, output: &Path) -> Result<Env> {
        let arch = if output.ends_with("wrong-arch") {
            "arm64"
        } else if output.ends_with("full") {
            "amd64"
        } else {
            "x64"
        };
        let tools = if output.ends_with("empty-tools") {
            ""
        } else {
            "14"
        };
        let sdk = if output.ends_with("empty-sdk") {
            ""
        } else {
            "10"
        };
        Ok(BTreeMap::from([
            ("VSCMD_ARG_TGT_ARCH".into(), arch.into()),
            ("VCTOOLSVERSION".into(), tools.into()),
            ("WINDOWSSDKVERSION".into(), sdk.into()),
            ("PATH".into(), path(&run.root)),
            ("SYSTEMROOT".into(), path(&run.root)),
            ("CL".into(), "/DNDEBUG".into()),
            ("OTHER".into(), "unused".into()),
        ]))
    }

    pub(super) fn volume(_: &Path) -> Result<Value> {
        Ok(json!({"offline_fixture":true}))
    }
    #[derive(Clone, Copy)]
    pub(super) enum Capacity {
        Append,
    }
    impl Capacity {
        pub(super) fn bytes(self) -> u64 {
            64 << 20
        }
    }
    pub(super) fn with_volume(
        proof: &mut Value,
        output: &Path,
        _: &Env,
        _: Capacity,
        test: impl FnOnce(&mut Value, &Path) -> Result<()>,
    ) -> Result<()> {
        let data = output.join("volume");
        fs::create_dir(&data)?;
        let result = test(proof, &data);
        fs::remove_dir_all(&data)?;
        proof["volume_cleanup"] = json!({"offline_fixture":true});
        result
    }
    pub(super) fn exhaust(ballast: &Path, bytes: u64) -> Result<(i32, u64)> {
        assert_eq!(bytes, 64 << 20);
        fs::write(ballast, "offline")?;
        Ok((
            if ballast.ends_with("wrong-errno/volume/ballast") {
                1117
            } else {
                112
            },
            (32 << 20) + 1,
        ))
    }
    pub(super) fn space(data: &Path, _: Capacity) -> Result<u64> {
        Ok(if data.join("ballast").exists() {
            if data.ends_with("not-full/volume") || data.join("reclaimed").exists() {
                4096
            } else {
                0
            }
        } else if data.ends_with("threshold/volume") {
            32 << 20
        } else {
            (32 << 20) + 1
        })
    }
    pub(super) fn full(bytes: u64) -> bool {
        bytes < 4096
    }

    fn transcript(case: &str) -> Option<&'static [u8]> {
        Some(match case {
            "full-v2"=>include_bytes!("../tests/trace-v2.expected"),
            "legacy-v1"=>include_bytes!("../tests/trace-v1.expected"),
            "legacy-begin"=>b"0 1 0 1 [] H=- R=- X=-\n1 1 0 1 [] H=- R=- X=-\n2 5 0 2 [] H=- R=- X=2\n3 5 0 3 [] H=- R=- X=3\n4 7 0 3 [] H=- R=- X=-\n5 7 0 3 [] H=- R=- X=-\n",
            "whole-conflict"=>b"0 1 0 1 [] H=- R=- X=-\n1 1 0 1 [] H=- R=- X=-\n2 5 0 2 [] H=- R=- X=2\n3 5 10 2 [] H=- R=- X=-\n4 3 11 2 [] H=- R=- X=-\n5 5 11 2 [] H=- R=- X=-\n6 7 0 2 [] H=- R=- X=-\n7 7 0 2 [] H=- R=- X=-\n",
            "whole-success"=>b"0 1 0 1 [] H=- R=- X=-\n1 5 0 2 [] H=- R=- X=2\n2 7 0 2 [] H=- R=- X=-\n",
            "invalid-mode"|"unknown-version"|"wrong-hash"|"wrong-path"|"wrong-source"=>return None,
            _=>panic!("unknown trace {case}"),
        })
    }

    // An independent transcript table. Never ask faults::expected for a row.
    fn observation(output: &Path, label: &str, arg: &str, data: &Path) -> Result<Value> {
        let db = data.join("database.wdb");
        let i = match label {
            "exercise" => arg.parse::<usize>()?,
            "recover" => arg.strip_prefix("recover-").unwrap().parse::<usize>()?,
            "verify-full" => {
                assert_eq!(arg, label);
                6
            }
            _ => panic!("unexpected phase {label}"),
        };
        Ok(match label {
            "exercise" => {
                if !output.ends_with("missing-db") {
                    fs::write(&db, "original")?;
                }
                json!({"mode":i,"status":([0,14,15,15,15,14,14][i]),"visible":if i==0 {4}else{3},
                  "hits":([0,1,1,1,1,1,0][i]),"syncs":([3,1,2,3,1,0,0][i]),
                  "root_writes":([1,0,1,1,1,0,0][i]),"witness_writes":([1,0,0,1,0,0,0][i]),
                  "native_errno":([0,1117,1117,1117,1117,112,112][i]),"verified":true})
            }
            "verify-full" => {
                assert!(data.join("ballast").is_file());
                if output.ends_with("modified") {
                    fs::write(&db, "changed")?;
                }
                if output.ends_with("reclaimed") {
                    fs::write(data.join("reclaimed"), "")?;
                }
                json!({"mode":6,"reopened":3,"retained_revision":2,"verified":true})
            }
            _ => {
                assert!(!data.join("ballast").exists());
                if !output.ends_with("no-retry") {
                    fs::write(&db, "retried")?;
                }
                json!({"mode":i,"reopened":([4,3,4,4,3,3,3][i]),
                    "retained_revision":if output.ends_with("lost-root"){1}else{2},"final":4,"verified":true})
            }
        })
    }

    pub(super) fn call(
        proof: &mut Value,
        output: &Path,
        argv: Vec<OsString>,
        cwd: &Path,
        label: &str,
        env: &Env,
        any_exit: bool,
    ) -> Result<Report> {
        assert!(!env.contains_key(OsStr::new("OTHER")) && !env.contains_key(OsStr::new("CL")));
        let commands = proof["commands"].as_array_mut().unwrap();
        let pid = if output.ends_with("repeat-pid") {
            1
        } else {
            commands.len() as u32 + 1
        };
        commands.push(json!({"offline_fixture":true,"phase":label,"pid":pid}));
        let mut report = Report {
            pid: Some(pid),
            exit: Some(0),
            cleanup_verified: true,
            ..Report::default()
        };
        if label.starts_with("compile") {
            let target = argv
                .iter()
                .find_map(|arg| {
                    let s = arg.to_str()?;
                    s.strip_prefix("/Fe").or_else(|| s.strip_prefix("-out:"))
                })
                .context("missing compiler output")?;
            assert_eq!(Path::new(target).parent(), Some(cwd));
            assert!(!any_exit);
            assert_eq!(
                argv.contains(&"/DWDB_DISABLE_FAULTS".into()),
                label.starts_with("compile-disabled")
            );
            fs::write(target, label)?;
            return Ok(report);
        }
        assert!(!env.contains_key(OsStr::new("VCTOOLSVERSION")));
        assert!(Path::new(&argv[0]).is_file());
        let dll = Path::new(&argv[0]).with_file_name("weekend_db.dll");
        let source = if output.ends_with("zero-prefix") {
            "0".repeat(40)
        } else {
            "e".repeat(40)
        };
        let digest = sha(&dll)?;
        let case = cwd.file_name().unwrap().to_str().unwrap();
        assert_eq!(argv[3] != OsStr::new(&source), case == "wrong-source");
        assert_eq!(argv[4] != dll, case == "wrong-path");
        assert_eq!(argv[5] != OsStr::new(&digest), case == "wrong-hash");
        let stdout = cwd.join(format!("{label}.stdout"));
        let mut before = true;
        let mut after = true;
        if label == "run" {
            assert_eq!(Path::new(&argv[1]), cwd.join("trace.bin"));
            assert_eq!(Path::new(&argv[2]), cwd.join("database.wdb"));
            if output.ends_with("unsafe-output") && !output.join("alias").exists() {
                std::os::unix::fs::symlink(&dll, output.join("alias"))?;
            }
            let expected = transcript(case);
            assert_eq!(any_exit, expected.is_none());
            fs::write(
                &stdout,
                if output.ends_with("bad-stdout") {
                    b"".as_slice()
                } else {
                    expected.unwrap_or_default()
                },
            )?;
            if expected.is_some() {
                if !output.ends_with("no-db") {
                    fs::write(&argv[2], "offline")?;
                }
                if output.ends_with("drift") {
                    fs::write(&dll, "changed")?;
                }
            } else {
                report.exit = Some(if output.ends_with("bad-rejection") {
                    0
                } else {
                    1
                });
                before = !case.starts_with("wrong-") || output.ends_with("identity-started");
                after = false;
            }
        } else if case == "disabled" {
            assert!(any_exit);
            assert_eq!(label, "exercise");
            let (exit, stderr) = if argv.len() == 9 {
                assert!(Path::new(&argv[8]).ends_with("fault-disabled.dll"));
                (65, "unexpected ABI commit status")
            } else {
                assert!(Path::new(&argv[0]).ends_with("disabled.exe"));
                (1, "status==expected")
            };
            fs::write(
                cwd.join("exercise.stderr"),
                if output.ends_with("wrong-stderr") {
                    "other"
                } else {
                    stderr
                },
            )?;
            report.exit = Some(if output.ends_with("wrong-exit") {
                0
            } else {
                exit
            });
            after = output.ends_with("after-disabled");
        } else {
            assert!(!any_exit);
            assert_eq!(
                argv.len() == 9,
                label == "exercise" && proof["consumer_language"] == "Odin"
            );
            let data = Path::new(&argv[2]);
            assert!(data.starts_with(output));
            let row = observation(output, label, argv[1].to_str().unwrap(), data)?;
            fs::write(&stdout, serde_json::to_vec(&row)?)?;
        }
        for (emit, phase, p) in [(before, "before", &argv[6]), (after, "after", &argv[7])] {
            if emit {
                assert_eq!(Path::new(p).parent(), Some(cwd));
                // Damage just one after record. A later language or case
                // cannot make up for a missed check on the first trace.
                let drift = output.ends_with("wrong-pid")
                    || (output.ends_with("after-pid")
                        && phase == "after"
                        && cwd.ends_with("c/full-v2"))
                    || (output.ends_with("legacy-after-pid")
                        && phase == "after"
                        && cwd.ends_with("c/legacy-v1"))
                    || (output.ends_with("rejection-pid") && case == "invalid-mode");
                let record = json!({"schema":1,"phase":phase,
                    "pid":if drift {pid+1}else{pid},
                    "loaded_dll":drive(&dll)?,"sha256":digest,"source_id":source,"abi":1,"format":2,"features":3});
                fs::write(p, serde_json::to_vec(&record)?)?;
            }
        }
        Ok(report)
    }
}

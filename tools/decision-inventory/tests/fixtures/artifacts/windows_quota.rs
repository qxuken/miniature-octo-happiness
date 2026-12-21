#[cfg(unix)]
use offline::{Owner, alias, call, feed, runner, write_proof};
#[cfg(unix)]
mod offline {
    use super::*;
    use crate::windows_process::Report;
    use std::cell::Cell;
    thread_local! {
        static MODE:Cell<&'static str>=const{Cell::new("quota")};
    }
    pub(super) fn mode(phase: &'static str) {
        MODE.set(phase);
    }
    pub(super) fn runner(run: &Run) -> Result<PathBuf> {
        Ok(run.root.join("driver"))
    }
    pub(super) fn alias(root: &Path) -> Option<&'static str> {
        root.ends_with("drive")
            .then_some(if MODE.get() == "wrong-drive" {
                "R:\\"
            } else {
                "Z:\\"
            })
    }
    pub(super) struct Owner {
        pub account: String,
    }
    impl Owner {
        pub(super) fn local_service() -> Result<Self> {
            Ok(Self {
                account: "fixture".into(),
            })
        }
        pub(super) fn verify(&self, file: &Path) -> Result<()> {
            ensure!(
                file.is_file() && file.with_extension("owner").is_file(),
                "owner receipt missing"
            );
            Ok(())
        }
    }
    // Bound the entire stream at one synthetic block. Return a native error
    // without depending on the space available on the runner.
    pub(super) fn feed(file: &mut fs::File, count: usize) -> io::Result<usize> {
        let mode = MODE.get();
        if mode == "zero" {
            return Ok(0);
        }
        if mode == "denied" {
            return Err(io::Error::from_raw_os_error(5));
        }
        if file.stream_position()? < 4096 {
            return file.write(&[0x5a; 4096][..count.min(4096)]);
        }
        Err(io::Error::from_raw_os_error(if mode == "disk" {
            112
        } else {
            1295
        }))
    }
    pub(super) fn write_proof(root: &Path, proof: &Value) -> Result<()> {
        fs::write(
            root.join("simulation.json"),
            serde_json::to_vec(&json!({"simulated":proof}))?,
        )?;
        Ok(())
    }
    pub(super) fn call(
        proof: &mut Value,
        output: &Path,
        argv: Vec<OsString>,
        cwd: &Path,
        label: &str,
        env: &BTreeMap<OsString, OsString>,
        any: bool,
    ) -> Result<Report> {
        ensure!(cwd == output && !any, "unexpected command");
        let rows = proof["commands"].as_array_mut().unwrap();
        rows.push(json!(label));
        let phase = MODE.get();
        let pid = if phase == "reuse" {
            42
        } else {
            rows.len() as u32
        };
        let report = Report {
            pid: (phase != "pid").then_some(pid),
            creation_time_100ns: (phase != "time").then_some(42),
            ..Default::default()
        };
        let data = output.join("drive/weekend-test");
        match label {
            "own-database" | "own-ballast" => {
                ensure!(
                    argv[0] == "icacls.exe" && argv[2] == "/setowner" && argv[3] == "fixture",
                    "unknown owner"
                );
                let path = Path::new(&argv[1]);
                ensure!(
                    path.parent() == Some(data.as_path()),
                    "file outside scratch"
                );
                if phase != "unowned" {
                    fs::write(path.with_extension("owner"), [])?;
                }
            }
            "track" | "limit" | "enforce" | "query-limit" | "raise-limit" | "query-raised" => {
                ensure!(
                    argv[0] == "fsutil.exe" && argv[1] == "quota" && argv[3] == "Z:",
                    "unexpected drive"
                );
                if label == "limit" || label == "raise-limit" {
                    let bytes = if label == "limit" { 1 << 20 } else { 4 << 20 };
                    ensure!(argv[5] == bytes.to_string().as_str(), "bad quota");
                }
                if label == "query-raised" && phase == "loss" {
                    fs::write(data.join("ballast"), [])?;
                }
            }
            _ => {
                let (stage, rev) = match label {
                    "seed" => ("seed", 3),
                    "append-fail" => ("fail", 3),
                    "reopen-at-limit" => ("inspect", 3),
                    "quota-retry" => ("retry", 4),
                    "reopen-after-retry" => ("inspect", 4),
                    _ => anyhow::bail!("unknown phase"),
                };
                let db = data.join("database.wdb");
                ensure!(
                    argv[0] == output.join("fixture.exe") && argv[1] == stage && argv[2] == db,
                    "stage argument mismatch"
                );
                if stage == "inspect" {
                    ensure!(argv[3] == rev.to_string().as_str(), "bad revision");
                }
                if stage == "seed"
                    || stage == "retry" && phase != "stale"
                    || stage == "inspect" && phase == "changed"
                {
                    fs::write(&db, label)?;
                }
                if phase == "tamper" {
                    fs::write(&argv[0], "changed")?;
                }
                let key = |name: &str| env[std::ffi::OsStr::new(name)].to_str().unwrap();
                let code = key("WEEKEND_PRIVATE_QUOTA_ERRNO").parse()?;
                let mut row =
                    quota_append::expected(key("WEEKEND_DB_SOURCE_ID"), stage, rev, pid, code);
                if phase == "corrupt" {
                    row["retained_revision"] = json!(0);
                }
                fs::write(
                    output.join(format!("{label}.stdout")),
                    serde_json::to_vec(&row)?,
                )?;
            }
        }
        Ok(report)
    }
}
#[cfg(unix)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;
    fn trial(phase: &'static str) -> Result<Value> {
        let temp = Scratch::new(&std::env::temp_dir(), "quota")?;
        let root = temp.path();
        fs::create_dir_all(root.join("tools/quota"))?;
        for name in ["driver", "fixture", "tools/quota/fixture.rs"] {
            fs::write(root.join(name), name)?;
        }
        let output = root.join("output");
        offline::mode(phase);
        let opts = Options {
            source: "a".repeat(40),
            fixture: "fixture".into(),
            output: output.clone(),
        };
        let result = run(&Run::new(root.into()), opts);
        let ok = matches!(phase, "disk" | "quota");
        assert_eq!(result.is_ok(), ok, "{phase}: {result:?}");
        let saved = delivery::read_json(&output.join("simulation.json"))?;
        let row = &saved["simulated"];
        assert_eq!(row["verified"], ok);
        assert_eq!(row["volume_cleanup"]["verified"], true);
        assert!(!output.join("evidence.json").try_exists()?);
        assert!(!output.join("volume/owned.vhd").try_exists()?);
        if ok {
            assert_eq!(fs::read(output.join("database.wdb"))?, b"quota-retry");
            assert_eq!(
                fs::metadata(output.join("drive/weekend-test/ballast"))?.len(),
                8192
            );
        }
        Ok(row.clone())
    }
    #[test]
    fn offline_quota_reopens_then_raises_bound_before_retry() -> Result<()> {
        for (phase, code) in [("quota", 1295), ("disk", 112)] {
            let row = trial(phase)?;
            assert_eq!(
                row["commands"],
                json!([
                    "seed",
                    "own-database",
                    "own-ballast",
                    "track",
                    "limit",
                    "enforce",
                    "query-limit",
                    "append-fail",
                    "reopen-at-limit",
                    "raise-limit",
                    "query-raised",
                    "quota-retry",
                    "reopen-after-retry"
                ])
            );
            assert_eq!(row["calibration"]["native_errno"], code);
            assert_eq!(row["calibration"]["ballast_bytes"], 4096);
            assert_eq!(row["retry"]["raised_limit"], 4 * 1024 * 1024);
            let results = row["results"].as_array().unwrap();
            assert_eq!(results.len(), 5);
            for (i, rev) in [3, 3, 3, 4, 4].into_iter().enumerate() {
                assert_eq!(results[i]["observation"]["current_revision"], rev);
                assert_eq!(results[i]["observation"]["retained_revision"], 2);
            }
        }
        Ok(())
    }
    #[test]
    fn offline_quota_rejects_invalid_identity_and_observations() -> Result<()> {
        for (phase, why) in [
            ("wrong-drive", "drive letter"),
            ("unowned", "owner receipt"),
            ("pid", "process ID"),
            ("time", "creation time"),
            ("reuse", "distinct processes"),
            ("corrupt", "retained_revision"),
        ] {
            assert!(
                trial(phase)?["failure"]
                    .as_str()
                    .is_some_and(|e| e.contains(why))
            );
        }
        Ok(())
    }
    #[test]
    fn offline_quota_preserves_failed_image_and_ballast() -> Result<()> {
        for (phase, why) in [
            ("changed", "open changed"),
            ("loss", "ballast changed"),
            ("stale", "retry image"),
            ("tamper", "fixture changed"),
            ("zero", "ballast result"),
            ("denied", "ballast result"),
        ] {
            assert!(
                trial(phase)?["failure"]
                    .as_str()
                    .is_some_and(|e| e.contains(why))
            );
        }
        Ok(())
    }
}

#[cfg(unix)]
use offline::{TOKEN_QUERY, alias, call, feed, runner, write_proof};
#[cfg(unix)]
mod offline {
    use super::*;
    use crate::windows_process::Report;
    use std::cell::Cell;
    thread_local! {
        static MODE:Cell<&'static str>=const{Cell::new("quota")};
        static OFFERS:std::cell::RefCell<Vec<usize>> = const{std::cell::RefCell::new(Vec::new())};
    }
    pub(super) fn mode(phase: &'static str) {
        MODE.set(phase);
        identity::script(match phase {
            "token" => identity::Reply::OpenDenied,
            "user" => identity::Reply::QueryDenied,
            _ => identity::Reply::Length(68),
        });
        OFFERS.take();
    }
    pub(super) fn offers() -> Vec<usize> {
        OFFERS.take()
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
    pub(super) const TOKEN_QUERY: u32 = 8;
    impl Owner {
        pub(super) fn local_service() -> Result<Self> {
            Self::resolve([4; 17])
        }
        pub(super) fn resolve(sid: [u32; 17]) -> Result<Self> {
            Ok(Self {
                sid,
                account: "fixture".into(),
            })
        }
    }
    pub(super) struct Receipt(Option<[u32; 17]>);
    impl Receipt {
        pub(super) fn is_null(&self) -> bool {
            self.0.is_none()
        }
        pub(super) fn compare(&self, expected: &[u32; 17]) -> i32 {
            i32::from(self.0 == Some(*expected))
        }
    }
    pub(super) fn query(file: &Path) -> (u32, Receipt) {
        let missing = !file.is_file() || !file.with_extension("owner").is_file();
        let sid = match MODE.get() {
            "null-owner" => None,
            "wrong-owner" => Some([3; 17]),
            _ => Some([4; 17]),
        };
        (if missing { 2 } else { 0 }, Receipt(sid))
    }
    // Bound the entire stream at one synthetic block. Return a native error
    // without depending on the space available on the runner.
    pub(super) fn feed(file: &mut fs::File, count: usize) -> io::Result<usize> {
        let mode = MODE.get();
        OFFERS.with_borrow_mut(|steps| steps.push(count));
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
                ensure!(
                    argv.len() == if stage == "inspect" { 4 } else { 3 },
                    "stage argument count"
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
                if phase == "alias" && label == "reopen-after-retry" {
                    std::os::unix::fs::symlink("fixture.exe", output.join("extra"))?;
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
    fn offline_ballast_counts_only_successful_bytes_and_rejects_zero_progress() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "quota-ballast")?;
        let file = tmp.path().join("ballast");
        fs::write(&file, [])?;
        offline::mode("quota");
        let result = exhaust(&file, MIB);
        assert!(matches!(result, Ok((1295, 4096))), "{result:?}");
        assert_eq!(offline::offers(), [65536, 65536, CLUSTER]);
        assert_eq!(fs::read(&file)?, vec![0x5a; CLUSTER]);
        offline::mode("zero");
        assert_eq!(
            exhaust(&file, MIB).err().map(|e| e.to_string()).as_deref(),
            Some("unexpected native ballast result Ok(0)")
        );
        assert_eq!(offline::offers(), [65536]);
        assert_eq!(fs::read(&file)?, vec![0x5a; CLUSTER]);
        Ok(())
    }

    #[test]
    fn offline_query_propagates_missing_tokens_and_users() {
        offline::mode("quota");
        assert!(Owner::current_user().is_ok_and(|u| u.sid == [3; 17]));
        for (phase, reason) in [("token", "token unavailable"), ("user", "user unavailable")] {
            offline::mode(phase);
            assert_eq!(
                Owner::current_user()
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some(reason)
            );
        }
    }

    #[test]
    fn offline_quota_reopens_then_raises_bound_before_retry() -> Result<()> {
        for (phase, code) in [("quota", 1295), ("disk", 112)] {
            let row = trial(phase)?;
            // Fill one cluster, refuse both write sizes, then refuse both
            // again without any progress after reopening at the limit.
            assert_eq!(offline::offers(), [65536, 65536, 4096, 65536, 4096]);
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
            ("unowned", "query quota file ownership"),
            ("null-owner", "quota file owner differs"),
            ("wrong-owner", "quota file owner differs"),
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
            ("alias", "package symlink/reparse input"),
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

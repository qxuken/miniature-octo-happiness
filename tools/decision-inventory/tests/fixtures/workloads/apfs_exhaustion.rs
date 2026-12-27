// Supply phase results and small private files. The controller still owns
// the reserve, digest comparisons, archive and phase ordering.
use crate::trace_process::Report;
fn bounded_fill(data: &Path, ballast: &Path, initial: bool) -> Result<(u64, u64)> {
    ensure!(data.ends_with("mount/data") && ballast == data.join("ballast"));
    if initial {
        fs::write(ballast, [0; 4096])?;
    }
    Ok((ballast.metadata()?.len(), 0))
}
fn write_proof(logs: &Path, proof: &Value) -> Result<()> {
    fs::write(
        logs.join("simulation.json"),
        serde_json::to_vec(&json!({"offline_fixture":proof}))?,
    )?;
    Ok(())
}
fn call(
    proof: &mut Value,
    logs: &Path,
    args: Vec<OsString>,
    cwd: &Path,
    label: &str,
    env: &BTreeMap<OsString, OsString>,
    _: bool,
) -> Result<Report> {
    let output = logs.parent().unwrap();
    let (phase, source, library) = if let Some(phase) = proof["failure_case"].as_str() {
        (phase, "source".to_owned(), output.join("db.dylib"))
    } else {
        ensure!(proof["commands"].is_array());
        (
            "valid",
            "a".repeat(40),
            output.join("relocated-package/libweekend_db.dylib"),
        )
    };
    let dir = logs.join("volume/mount/data");
    ensure!(logs == cwd && args[2] == dir.as_os_str() && args[3] == source.as_str());
    let (action, mode) = match label {
        "seed" => ("seed", None),
        "exercise" => ("5", None),
        "full" => ("full", Some("5")),
        "retry" => ("recover", Some("5")),
        _ => anyhow::bail!("unknown phase"),
    };
    assert_eq!(args[1], action);
    assert_eq!(args.len(), 4 + usize::from(mode.is_some()));
    assert_eq!(args.get(4).and_then(|s| s.to_str()), mode);
    ensure!(phase != "launch", "fixture launch refused");
    let db = dir.join("database.wdb");
    let mut loader = format!("dyld[2] > {}\n", library.display());
    let (pid, row) = match label {
        "seed" => {
            fs::write(&db, b"old")?;
            (
                1,
                json!({"mode":5,"seeded":3,"retained_revision":2,"verified":true}),
            )
        }
        "exercise" => {
            ensure!(
                env.contains_key(std::ffi::OsStr::new("DYLD_INSERT_LIBRARIES"))
                    && !dir.join("precommit-reserve").exists()
            );
            if phase != "loader" {
                loader.push_str(&format!(
                    "dyld[3] > {}\n",
                    output.join("faults.dylib").display()
                ));
            }
            fs::write(dir.join("ballast"), [1; 8192])?;
            (
                if phase == "pid" { 1 } else { 2 },
                json!({"mode":5,"status":14,"visible":3,"hits":0,"syncs":0,"root_writes":0,"witness_writes":0,"native_errno":28,"verified":true}),
            )
        }
        "full" => {
            ensure!(
                args[4] == "5" && !env.contains_key(std::ffi::OsStr::new("DYLD_INSERT_LIBRARIES"))
            );
            if phase == "altered" {
                fs::write(&db, b"changed")?;
            }
            if phase == "growth" {
                fs::write(dir.join("ballast"), [2; 12288])?;
            }
            if phase == "headroom" {
                fs::write(dir.join("full"), [])?;
            }
            (
                3,
                json!({"mode":5,"reopened":3,"retained_revision":2,"verified":true}),
            )
        }
        "retry" => {
            ensure!(args[4] == "5" && !dir.join("ballast").exists());
            if phase != "stale" {
                fs::write(&db, b"new")?;
            }
            (
                4,
                json!({"mode":5,"reopened":3,"final":4,"retained_revision":2,"verified":true}),
            )
        }
        _ => anyhow::bail!("unexpected phase"),
    };
    fs::write(
        logs.join(format!("{label}.stdout")),
        serde_json::to_vec(&row)?,
    )?;
    if phase == "bad-stderr" {
        fs::write(logs.join(format!("{label}.stderr")), [0xff])?;
    } else {
        fs::write(logs.join(format!("{label}.stderr")), loader)?;
    }
    Ok(Report {
        pid: Some(pid),
        exit: Some(0),
        cleanup_verified: true,
        ..Default::default()
    })
}
#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::support::Scratch;
    fn replay(case: &str) -> Result<(Result<Value>, Value)> {
        let tmp = Scratch::new(&std::env::temp_dir(), "apfs-replay")?;
        let root = tmp.path();
        let logs = root.join("apfs-exhaustion");
        if case == "geometry" {
            fs::write(root.join("geometry"), [])?;
        }
        let mut proof = json!({"simulation":[],"failure_case":case});
        let outcome = run(
            root,
            &root.join("db.dylib"),
            "source",
            &BTreeMap::new(),
            &mut proof,
        );
        assert_eq!(proof["volume_cleanup"]["verified"], true);
        assert!(!logs.join("volume/owned.dmg").exists());
        assert!(!logs.join("volume/attached").exists());
        assert!(!logs.join("evidence.json").exists());
        assert_eq!(
            delivery::read_json(&logs.join("simulation.json"))?["offline_fixture"],
            proof
        );
        if case == "ok" {
            assert_eq!(
                fs::read(logs.join("database.wdb")).ok().as_deref(),
                Some(b"new".as_slice())
            );
        }
        Ok((outcome, proof))
    }
    #[test]
    fn offline_archive_captures_the_retry_after_releasing_ballast() -> Result<()> {
        let (result, p) = replay("ok")?;
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(p["released_before_exercise"], 16 * 1024 * 1024);
        assert_eq!(p["consumer_refill_bytes"], 4096);
        assert_eq!(p["consumer_pids"], json!([1, 2, 3, 4]));
        assert_eq!(p["phases"]["retry"]["final"], 4);
        assert_eq!(p["phases"]["full"]["retained_revision"], 2);
        assert_eq!(p["verified"], true);
        Ok(())
    }
    #[test]
    fn offline_device_failure_before_the_seed_receipt_never_archives_a_result() -> Result<()> {
        for case in ["launch", "bad-stderr"] {
            let (result, p) = replay(case)?;
            assert_eq!(p["verified"], false);
            assert!(p.get("phases").is_none());
            assert!(p.get("database_sha256").is_none());
            assert_eq!(
                p["simulation"],
                json!(["create", "attach", "detach-attempt-1"])
            );
            if case == "launch" {
                assert_eq!(
                    result.err().map(|e| e.to_string()).as_deref(),
                    Some("fixture launch refused")
                );
                assert_eq!(p["failure"], "fixture launch refused");
            } else {
                let error = result
                    .err()
                    .and_then(|e| e.downcast::<std::io::Error>().ok());
                assert_eq!(
                    error.as_ref().map(|e| e.kind()),
                    Some(std::io::ErrorKind::InvalidData)
                );
                assert_eq!(p["failure"], error.unwrap().to_string());
            }
        }
        Ok(())
    }
    #[test]
    fn offline_drift_or_failed_ownership_rejects_before_qualification() -> Result<()> {
        for (case, reason) in [
            ("pid", "distinct processes"),
            ("loader", "loader/injector"),
            ("geometry", "geometry"),
            ("growth", "fresh process"),
            ("altered", "fresh process"),
            ("headroom", "headroom"),
            ("stale", "archived retry"),
        ] {
            let (result, p) = replay(case)?;
            assert!(result.is_err(), "{case}");
            assert!(
                p["failure"].as_str().is_some_and(|e| e.contains(reason)),
                "{case}: {p:?}"
            );
            assert_eq!(p["verified"], false);
        }
        Ok(())
    }
}

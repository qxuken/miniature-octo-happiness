//! Reviewed alternatives for matches with bound or equivalent arm bodies.
//! Keep the scrutinee, guards and patterns. On the selected arm only, omit
//! a unit effect or supply a typed wrong result. No cross-arm name capture.
//! The compiler still checks the replacement in that arm's scope.
use serde_json::Value;

pub fn replacements(d: &Value) -> Option<&'static [&'static str]> {
    let file = d["location"]["file"].as_str()?;
    let owner = d["owner"].as_str()?;
    let input = d["conditions"].as_array()?.first()?["source"].as_str()?;
    const OMIT: &[&str] = &["()", "()"];
    const REJECT: &str = r#"Err(anyhow::anyhow!("unexpected rejection"))"#;
    const STOP: &str = r#"return Err(anyhow::anyhow!("unexpected rejection"))"#;
    const MISSING: &str = r#"Some(String::from("missing-module.rs"))"#;
    // Verbatim has no attribute storage. The isolated mutant child owns
    // this synthetic marker until exit. No production AST is changed.
    const ATTR: &str = "Box::leak(Box::new([syn::parse_quote!(#[cfg(test)])])) as &[Attribute]";
    const fn attrs<const N: usize>() -> [&'static str; N] {
        let mut arms = ["&[]"; N];
        arms[N - 1] = ATTR;
        arms
    }
    const ITEMS: [&str; 16] = attrs();
    const EXPRS: [&str; 40] = attrs();
    let values: &[&str] = match (file, owner, input) {
        (
            "fuzz/src/crash.rs",
            "interrupt_recovery",
            "Database::open_on(calibration.clone(), limits)",
        ) => &[
            "break (Limits::default(), 0)",
            "break (Limits::default(), 0)",
            "break (Limits::default(), usize::MAX)",
        ],
        ("fuzz/src/foreign.rs", "ffi_ops", "op % 5") => &["()", "()", "()", "()", "()", "continue"],
        ("tools/replica-progress-fixture/src/main.rs", "main", "args[1].as_str()") => &["()"; 5],
        ("xtask/src/maintenance_space.rs", "errno", "self") => &["0"; 3],
        ("xtask/src/windows_volume.rs", "bytes", "self") => &["0"; 2],
        // Stop before starting an ownership model, or leave the private
        // socket pair to close. The monthly caller still joins the peer.
        ("tools/atomic-model/src/main.rs", "main", "mode.as_deref()") => &["return"; 5],
        ("tools/monthly_workload.rs", "main", "listener.accept()") => &["return"; 3],
        ("tools/serialization-scale/src/main.rs", "main", "committed") => {
            &["break", "break", "return"]
        }
        ("tests/support/mod.rs", "read", "v.kind()")
            if d["target"] == "weekend-db-fuzz::weekend_db_fuzz" =>
        {
            &[
                "Self::Bool(false)",
                "Self::None",
                "Self::None",
                "Self::None",
                "Self::None",
                "Self::None",
                "Self::None",
                "Self::None",
            ]
        }
        // The fuzz fixtures count the original successful checks. Omit
        // validation without changing how the input is generated.
        (
            "fuzz/src/crdt.rs",
            "crdt_frames",
            "replica.push_authenticated(&mut reply)" | "replica.serve_authenticated(&mut channel)",
        )
        | ("fuzz/src/schedule.rs", "check_snapshot", "&model[i]")
        | (
            "fuzz/src/history.rs",
            "retention_compact_crash",
            "Database::open_on(target, Limits::default())",
        ) => OMIT,
        (
            "fuzz/src/image.rs",
            "checked_open",
            "Database::open_on(disk.clone(), Limits::default())",
        ) => &["return Err(Error::Io)"; 2],
        ("fuzz/src/schedule.rs", "commit", "view[c].as_ref().unwrap().get(&key)") => {
            &["current.insert(key, !value);", "current.insert(key, 0);"]
        }
        ("tools/quota/fixture.rs", "rows_json", "value.kind()") => &["()"; 3],
        ("tools/quota/fixture.rs", "await_writeback_fault", "std::fs::symlink_metadata(gate)") => {
            &["return"; 3]
        }
        ("xtask/src/supervise.rs", "journal", "File::open(path)") => {
            &["return Ok(())", STOP, "return Ok(())"]
        }
        ("xtask/src/supervise.rs", "journal", "serde_json::from_slice::<Identity>(line)")
        | ("xtask/src/supervise.rs", "retire", "child.wait()") => OMIT,
        (
            "xtask/src/supervise.rs",
            "rss",
            r#"fs::read_to_string(format!("/proc/{pid}/status"))"#,
        ) => &[REJECT, REJECT, "Ok(None)"],
        ("xtask/src/supervise.rs", "retire", "inspect.table()") if d["location"]["line"] == 806 => {
            OMIT
        }
        ("xtask/src/supervise.rs", "retire", "inspect.table()") if d["location"]["line"] == 896 => {
            &["BTreeMap::new()", "break"]
        }
        (
            "xtask/src/maintenance_space.rs",
            "bounded_fill_with_sync",
            "file.write(&block[..request])",
        ) => &[STOP, STOP, "break"],
        ("xtask/src/maintenance_space.rs", "bounded_fill_with_sync", "sync_result") => &[STOP; 2],
        // Retire the child with the original outcome before changing the
        // controller's return. The error branch still requires a failure.
        ("xtask/src/maintenance_space.rs", "namespace_pressure", "result") => &[
            r#"child.finish(Ok(()))?; return Err(anyhow::anyhow!("unexpected rejection"))"#,
            r#"let _ = child.finish(Err(error)).unwrap_err(); return Err(anyhow::anyhow!("unexpected rejection"))"#,
        ],
        ("xtask/src/maintenance_space.rs", "replaces_source", "self") => &["true", "false"],
        ("xtask/src/maintenance_space.rs", "verify_phase", "mode") => {
            &[STOP, STOP, STOP, STOP, STOP, STOP, "return Ok(())"]
        }
        ("tools/decision-inventory/src/main.rs", "item_attrs", "item") => &ITEMS,
        ("tools/decision-inventory/src/main.rs", "expr_attrs", "expr") => &EXPRS,
        ("tools/decision-inventory/src/main.rs", "visit_expr", "node") => &[
            "()",
            "()",
            "()",
            "()",
            "()",
            "()",
            "()",
            "()",
            r#"self.blind("verbatim_expression", node.span(), "unparsed token expression")"#,
        ],
        ("tools/decision-inventory/src/review.rs", "reconcile", "tests_by_file.entry(file)") => {
            &[r#"return Err("missing cached tests".into())"#; 2]
        }
        ("tools/resource-envelope/src/main.rs", "large_case", "tx.commit()")
        | ("tools/resource-envelope/src/main.rs", "nested_case", "result" | "db.bytes(&input)") => {
            &["return"; 2]
        }
        (
            "tools/resource-envelope/src/space.rs",
            "compact_at_capacity",
            "fs::symlink_metadata(&gate)",
        ) => &["break"; 3],
        ("tools/resource-envelope/src/space.rs", "compact_at_capacity", "result") => &["return"; 3],
        ("xtask/src/windows_compatibility.rs", "capture", "stop") => &[REJECT; 2],
        ("xtask/src/windows_process.rs", "owned", "job.retire()") => OMIT,
        ("xtask/src/windows_process.rs", "owned", "child.try_wait()") => &["break"; 3],
        ("xtask/src/windows_quota.rs", "exhaust", "file.write(&block[..count])") => &[STOP; 3],
        (
            "tools/incident-recovery/src/main.rs"
            | "tools/serialization-scale/examples/cache-forks.rs",
            "main",
            "args.as_slice()",
        ) => &["()"; 4],
        ("apps/write-coordinator/src/native/protocol.rs", "handle", "words.as_slice()") => &[
            "Err(Error::Invalid)",
            "Err(Error::Invalid)",
            "Err(Error::Invalid)",
            "Ok(String::new())",
        ],
        ("apps/weekend-replicate/examples/live_month/native.rs", "run", "args.as_slice()") => &[
            r#"Err("rejected seed".into())"#,
            r#"Err("rejected transfer".into())"#,
            r#"Err("rejected verification".into())"#,
            "Ok(())",
        ],
        ("crates/weekend-db-macros/src/model.rs", "expand", "input.data" | "s.fields")
        | (
            "crates/weekend-db-macros/src/record.rs" | "crates/weekend-db-macros/src/resolution.rs",
            "expand",
            "&input.data" | "&data.fields",
        ) => &[
            r#"return Err(syn::Error::new(proc_macro2::Span::call_site(), "invalid declaration"))"#,
            "return Ok(Default::default())",
        ],
        (
            "tools/decision-inventory/src/main.rs",
            "visit_item_mod",
            "&attr.meta" | "&value.value" | "&lit.lit",
        ) => &["None", MISSING],
        (
            "tools/decision-inventory/src/main.rs",
            "file",
            "path.canonicalize()" | "fs::read_to_string(&path)" | "syn::parse_file(&source)",
        ) => &["return", "return"],
        (
            "tools/resource-envelope/src/breadth_sustained.rs",
            "expected",
            "sequences.get(writer)",
        ) => &["0", "0"],
        ("tools/sqlite-baseline/src/arrivals.rs", "begin", "due.checked_sub(elapsed)") => {
            &["return nanos(elapsed)", "return 0"]
        }
        ("tools/sqlite-baseline/src/sqlite.rs", "sizes", "fs::metadata(entry)") => {
            &["0", "1", "return Ok(json!(null))"]
        }

        // These controllers record reports or combine outcomes after work and
        // retirement. Never replace the cleanup calls that produce the inputs.
        ("xtask/src/artifact_trace.rs", "docker_retire", "result")
        | ("xtask/src/mutations_windows.rs", "invoke", "&result") => {
            &["json!(null)", "json!(null)"]
        }
        ("xtask/src/assurance.rs", "ready_process", "(outcome, observed)")
        | ("xtask/src/windows_compatibility.rs", "loopback", "(outcome, observed)") => &[REJECT; 3],
        ("xtask/src/assurance.rs", "record", "report") => {
            &["(None, Some(String::new()))", "(None, None)"]
        }
        ("xtask/src/clean.rs", "no_symlinks", "fs::symlink_metadata(&p)") => {
            &["return Ok(false)", "()", "return Ok(false)"]
        }
        ("xtask/src/coverage.rs", "calibrate", "old")
        | ("xtask/src/coverage_executables.rs", "execute", "old" | "profiles(&raw)")
        | ("xtask/src/maintenance_space.rs", "run", "&inventory")
        | (
            "xtask/src/quota_host.rs",
            "finish_qualification",
            r#"inventory(&campaign.output, &["evidence.json", "frozen-source"])"#,
        )
        | (
            "xtask/src/r1_plan/qualify/bundle.rs",
            "check",
            "verify(supplied.each_ref().map(|s| s.as_deref().unwrap()))",
        )
        | ("xtask/src/r1_plan/qualify/dispatch/unix.rs", "collect", "result")
        | ("xtask/src/resource_campaign.rs", "worker", r#"label.strip_prefix("recovery-")"#)
        | ("xtask/src/windows_compatibility.rs", "capture", "&result")
        | ("xtask/src/windows_trace.rs", "native", "inventory") => OMIT,
        ("xtask/src/faults.rs", "cleanup_with", "(volume, volumes)") => &["false", "false"],
        ("xtask/src/faults.rs", "run", "task") => &[REJECT; 2],
        ("xtask/src/mutations.rs", "copy_source", "fs::symlink_metadata(&file)") => {
            &["continue", STOP, "continue"]
        }
        ("xtask/src/mutations/windows_receipt.rs", "receipt", "&coordinator_profile") => {
            &["&PROFILES[..]", "&PROFILES[..1]"]
        }
        ("xtask/src/proof_set.rs", "run", "options.action") => &[STOP; 2],
        ("xtask/src/qualification_net.rs", "ready_line", "fs::File::open(output)") => {
            &["return Ok(None)", STOP, "return Ok(None)"]
        }
        ("xtask/src/r1_plan/qualify.rs", "plan_for", "ancestor.as_deref()") => &["false", "true"],
        ("xtask/src/r1_plan/qualify/worker.rs", "dispatch", "std::env::consts::OS") => &[
            r#""unexpected-os""#,
            r#""unexpected-os""#,
            r#""ubuntu-latest""#,
        ],
        // Change the diagnostic without admitting any extra worker after
        // the first failed execution. Audits still visit every job.
        ("xtask/src/r1_plan/qualify/worker.rs", "dispatch", "session.job(&job)") => &[
            "()",
            r#"rejected.insert(job.name, String::from("unexpected rejection"));
               if !audit { break; }"#,
        ],
        (
            "xtask/src/r1_plan/qualify/worker.rs",
            "job",
            "checked(&dir, &identity(previous), job, &self.source)",
        ) => &[STOP, "return Ok(json!(null))"],
        ("xtask/src/replica_progress.rs", "check", "prior_record(path)") => &["None", "None"],
        ("xtask/src/snapshot_month.rs", "run", "(work, cleanup)")
        | ("xtask/src/snapshot_upgrade.rs", "run", "(qualification, cleanup)") => {
            &[STOP, "()", "()"]
        }
        ("xtask/src/snapshot_proof.rs", "finish_with_key_cleanup", "(result, scrubbed)") => {
            &[REJECT, "Ok(())", "Ok(())"]
        }
        ("xtask/src/soak.rs", "workload", r#"evidence.get("nested")"#) => &["true", "false"],
        ("xtask/src/study_upgrade.rs", "worker", "(result, cleanup)") => {
            &[REJECT, "Ok(())", "Ok(())", "Ok(())"]
        }
        ("xtask/src/study_upgrade.rs", "run", "options.docker_image") => &[STOP; 2],
        ("xtask/src/toolchain.rs", "cargo_home", r#"cargo_env(values, "CARGO_HOME")"#) => {
            &["std::path::PathBuf::new()"; 2]
        }
        ("xtask/src/windows_compatibility.rs", "capture", "expected") => &["false"; 3],
        ("xtask/src/windows_volume.rs", "with_volume", "fs::remove_file(&image)") => {
            &["Err(std::io::Error::other(\"missing image\"))", "Ok(())"]
        }
        ("xtask/src/quota_host.rs", "run", "cleanup_result") => &["false", "false", "true"],
        // The two exclusive-create controls preserve both closing the
        // unexpected file and deleting its original name before rejection.
        ("xtask/src/quota_guest.rs", "run", "output(&candidate)") => &[
            r#"std::io::Error::other("unexpected denial")"#,
            r#"drop(extra); fs::remove_file(candidate)?; return Err(anyhow::anyhow!("unexpected rejection"))"#,
        ],
        ("xtask/src/quota_guest.rs", "run", "output(&denied)") => &[
            r#"std::io::Error::other("unexpected denial")"#,
            r#"drop(extra); fs::remove_file(denied)?; return Err(anyhow::anyhow!("unexpected rejection"))"#,
        ],
        ("xtask/src/quota_guest.rs", "run", r#"output(&dir.join("calibration-inode"))"#) => {
            &["None", STOP]
        }
        // Only change the error list. The original absence observations
        // still decide whether scratch ownership can be released.
        ("xtask/src/quota_host.rs", "cleanup_with", "(mount, loop_devices)") => &[
            r#"errors.push(String::from("unexpected query failure"));
               mount_absent = mount.is_none();
               loops_absent = devs.is_empty();
               if mount_absent && loops_absent { verified = true; break; }"#,
            "break",
        ],
        // Reject dispatch inside the work closure, before fault setup.
        // The outer controller retains its mapped-device retirement path.
        ("xtask/src/quota_host.rs", "run", "(&mut mapping, space)") => &[STOP; 2],
        // Several destinations would execute the exact same continue,
        // empty body or absence report. Distinguish them by a wrong outcome
        // after the filesystem operation or the scripted process observation.
        ("xtask/src/macos_volume.rs", "with_volume", "fs::remove_file(&image)")
        | ("xtask/src/mutations.rs", "finish_output", "fs::remove_dir_all(&dir)") => {
            &[STOP, STOP, "()"]
        }
        (
            "xtask/src/mutations/preview.rs",
            "fresh_build",
            r#"(&mut built, row["fresh"].as_bool())"#,
        ) => &[
            "return false",
            "return false",
            "return false",
            "return false",
            "return true",
        ],
        ("xtask/src/supervise.rs", "proc_stats", "read") => &[STOP, STOP, "continue"],
        ("xtask/src/supervise.rs", "rss", r#"probe(&["-o", "rss=", "-p", &pid.to_string()])"#) => {
            &["Ok(None)", "Ok(Some(0))", "Ok(Some(0))", "Ok(None)"]
        }
        _ => return None,
    };
    assert_eq!(
        values.len(),
        d["alternatives"].as_array()?.len(),
        "{file}::{owner}"
    );
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn pair(file: &str, owner: &str, input: &str) -> &'static [&'static str] {
        let d = json!({"owner":owner,"location":{"file":file},
            "conditions":[{"source":input}],"alternatives":[0,1]});
        let arms = replacements(&d).unwrap();
        for arm in arms {
            syn::parse_str::<syn::Block>(&format!("{{{arm}}}")).unwrap();
        }
        arms
    }

    #[test]
    fn rejection_preserves_candidate_removal_and_child_retirement() {
        for name in ["candidate", "denied"] {
            let arms = pair(
                "xtask/src/quota_guest.rs",
                "run",
                &format!("output(&{name})"),
            );
            assert!(arms[1].starts_with(&format!(
                "drop(extra); fs::remove_file({name})?; return Err("
            )));
        }
        let arms = pair(
            "xtask/src/maintenance_space.rs",
            "namespace_pressure",
            "result",
        );
        assert!(arms[0].starts_with("child.finish(Ok(()))?; return Err("));
        assert!(arms[1].starts_with("let _ = child.finish(Err(error)).unwrap_err(); return Err("));
    }

    #[test]
    fn query_diagnostic_changes_preserve_the_retirement_predicate() {
        let arms = pair(
            "xtask/src/quota_host.rs",
            "cleanup_with",
            "(mount, loop_devices)",
        );
        let (_, decision) = arms[0].split_once(';').unwrap();
        let source = include_str!("../../../../xtask/src/quota_host.rs");
        let compact = |s: &str| s.split_whitespace().collect::<String>();
        let original = format!("(Ok(mount), Ok(devs)) => {{{decision}}}");
        assert!(compact(source).contains(&compact(&original)));
        assert_eq!(arms[1], "break");
    }
}

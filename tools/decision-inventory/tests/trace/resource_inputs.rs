//! Substitute the worker's tool responses and the schedule's peer commands in
//! disposable copies. Every original argument, branch and try site stays put.
pub(super) fn adapt(file: &str, src: &str) -> String {
    let (start, end, calls): (&str, &str, &[(&str, &str, usize)]) = match file {
        "xtask/src/monthly_workload.rs" => (
            "impl Schedule {",
            "fn write_csv(",
            &[
                ("c.command(", "c.respond(", 1),
                ("c.command_exit(", "c.reply_status(", 1),
                ("c.ready_process(", "c.reply_started(", 1),
            ],
        ),
        "xtask/src/resource_campaign.rs" => (
            "fn observe(",
            "fn archive(",
            &[
                ("c.command(", "c.capture(", 2),
                ("c.command_at(", "c.capture_at(", 2),
                ("supervise::run", "reply::collect", 3),
                (
                    "supervise::process_table()",
                    "reply::process_table()    ",
                    1,
                ),
            ],
        ),
        _ => panic!("unexpected workload controller"),
    };
    let (before, tail) = src.split_once(start).unwrap();
    let (body, after) = tail.split_once(end).unwrap();
    let mut patched = body.to_owned();
    for &(old, new, n) in calls {
        assert_eq!(old.len(), new.len());
        assert_eq!(body.matches(old).count(), n, "{file} {old}");
        patched = patched.replace(old, new);
    }
    let mut out = format!("{before}{start}{patched}{end}{after}");
    if file == "xtask/src/resource_campaign.rs" {
        // Keep the worker's own namespace errno check native. Observe the
        // platform forwarded by the controller separately, at copyback.
        for (needle, replacement) in [
            (
                "check_proof(\n            &run_path,",
                "trace_proof(\n            &run_path,",
            ),
            (
                r#"options.docker_image.is_none() && cfg!(target_os = "macos")"#,
                "options.docker_image.is_none() && copyback_macos_platform()",
            ),
        ] {
            assert_eq!(out.matches(needle).count(), 1, "{needle}");
            // Standalone short-circuits are keyed by both ends of the span.
            assert_eq!(replacement.len(), needle.len());
            out = out.replace(needle, replacement);
        }
    }
    out
}

#[test]
fn workload_transcripts_pin_dispatches_and_preserve_offsets() {
    for (file, src, token) in [
        (
            "xtask/src/monthly_workload.rs",
            include_str!("../../../../xtask/src/monthly_workload.rs"),
            "c.ready_process(",
        ),
        (
            "xtask/src/resource_campaign.rs",
            include_str!("../../../../xtask/src/resource_campaign.rs"),
            "supervise::run_group_rss",
        ),
        (
            "xtask/src/resource_campaign.rs",
            include_str!("../../../../xtask/src/resource_campaign.rs"),
            "supervise::process_table()",
        ),
        (
            "xtask/src/resource_campaign.rs",
            include_str!("../../../../xtask/src/resource_campaign.rs"),
            "check_proof(\n            &run_path,",
        ),
        (
            "xtask/src/resource_campaign.rs",
            include_str!("../../../../xtask/src/resource_campaign.rs"),
            "options.docker_image.is_none() && cfg!",
        ),
    ] {
        let out = adapt(file, src);
        assert_eq!(src.len(), out.len());
        assert!(src.match_indices('?').eq(out.match_indices('?')));
        let changed = src.replace(token, "changed(");
        assert!(std::panic::catch_unwind(|| adapt(file, &changed)).is_err());
    }
}

// Bound both writes in the fill helper separately from the APFS controller
// transcript, which operates one layer above this helper.
pub(super) fn pressure(src: &str) -> String {
    let (prefix, body) = src.split_once("    fn bounded_fill_with_sync(").unwrap();
    let (body, suffix) = body
        .split_once("    #[cfg(all(test, target_os = \"macos\"))]")
        .unwrap();
    let mut out = body.to_owned();
    for (old, new, n) in [
        ("free_space(dir)", "free_bytes(dir)", 2),
        ("file.write(", "file.offer(", 1),
        ("probe.write(", "probe.offer(", 1),
    ] {
        assert_eq!(old.len(), new.len());
        assert_eq!(out.matches(old).count(), n, "{old}");
        out = out.replace(old, new);
    }
    assert_eq!(out.matches(".write(").count(), 1);
    assert!(out.contains(".write(true)"));
    format!(
        "{prefix}    fn bounded_fill_with_sync({out}    #[cfg(all(test, target_os = \"macos\"))]{suffix}"
    )
}

#[test]
fn ballast_transcript_covers_both_writes_and_measurements() {
    let src = include_str!("../../../../xtask/src/maintenance_space.rs");
    let out = pressure(src);
    assert_eq!(out.len(), src.len());
    assert!(src.match_indices('?').eq(out.match_indices('?')));
    let changed = src.replace("probe.write(", "probe.other(");
    assert!(std::panic::catch_unwind(|| pressure(&changed)).is_err());
}

// The namespace controller sees ordinary private files, names, permissions
// and inode changes. Command responses come from a fixed table. The seed is
// immutable, so hard links avoid rewriting a full image for each case.
pub(super) fn namespace(src: &str) -> String {
    let (head, tail) = src.split_once("pub(super) fn native_failures(").unwrap();
    let (body, rest) = tail.split_once("\nfn first(").unwrap();
    let mut out = body.to_owned();
    for (old, new, n) in [
        (".output()", ".answer()", 1),
        (
            "cfg!(target_os = \"macos\")",
            "offline::apple(         )",
            2,
        ),
        ("fs::set_permissions", "offline::set_access", 2),
        (
            "fs::write(&image, &original)",
            "fs::hard_link(source,&image)",
            1,
        ),
        ("fs::read(", "snapshot(", 8),
        ("fresh_check", "image_check", 3),
        ("Database::compact_file", "offline::restore_image", 1),
    ] {
        assert_eq!(old.len(), new.len());
        assert_eq!(out.matches(old).count(), n, "{old}");
        out = out.replace(old, new);
    }
    for native in [".output(", ".status(", ".spawn(", "fresh_check("] {
        assert!(!out.contains(native), "{native}");
    }
    let mut patched = format!("{head}pub(super) fn native_failures({out}\nfn first({rest}");
    let (_, recovery) = patched.split_once("pub(super) fn recovery(").unwrap();
    let at = patched.len() - recovery.len();
    let mut segment = recovery.to_owned();
    for (from, to, count) in [
        ("verify(", "audit (", 2),
        ("event(", "track(", 1),
        ("fresh_check(", "opened     (", 1),
        ("limits(if second", "narrow(if second", 1),
    ] {
        assert_eq!(from.len(), to.len());
        assert_eq!(segment.matches(from).count(), count, "{from}");
        segment = segment.replace(from, to);
    }
    patched.replace_range(at.., &segment);
    // Replay the child boundary synchronously. No processes, signals or parks.
    // The cut unwinds the real copy, then its file and retry are checked by
    // the controller. Lengths are pinned to the retained-marker fixture.
    let (start, tail) = patched.split_once("pub(super) fn child(").unwrap();
    let (driver, _) = tail.split_once("pub(super) fn namespace_child(").unwrap();
    let at = start.len() + "pub(super) fn child(".len();
    let mut fragment = driver.to_owned();
    for (old, new, n) in [
        ("thread::park()", "cut(e, hits)", 1),
        (
            "seen.lock().unwrap()[i] += 1;",
            "small::record(&seen, i, e);",
            1,
        ),
        ("66_154_496", "2_613_248", 1),
        ("63_074_304", "40_960", 1),
        ("fresh_check(", "opened(", 3),
        ("fs::read(", "snapshot(", 5),
        (".spawn()", ".trial()", 1),
        ("complete(", "finished(", 1),
    ] {
        assert!(old.len() >= new.len());
        assert_eq!(fragment.matches(old).count(), n, "{old}");
        fragment = fragment.replace(old, &format!("{new:width$}", width = old.len()));
    }
    for native in [
        ".spawn(",
        ".status(",
        ".output(",
        "thread::park(",
        "fresh_check(",
    ] {
        assert!(!fragment.contains(native), "{native}");
    }
    patched.replace_range(at..at + driver.len(), &fragment);
    let expect = "result.expect(\"uninjected namespace compaction\")";
    assert_eq!(patched.matches(expect).count(), 1);
    patched = patched.replace(
        expect,
        &format!(
            "{:width$}",
            "offline::installed(result, image)",
            width = expect.len()
        ),
    );
    patched
}
#[test]
fn namespace_adapter_preserves_the_controller_and_rejects_an_extra_launch() {
    let src = include_str!("../../../../tools/resource-envelope/src/resilience.rs");
    let out = namespace(src);
    assert_eq!(src.len(), out.len());
    assert!(src.match_indices("if ").eq(out.match_indices("if ")));
    for token in ["?", "for ", "while ", "\n", "match "] {
        assert!(src.match_indices(token).eq(out.match_indices(token)));
    }
    for token in [
        ".output()",
        ".spawn()",
        "thread::park()",
        "cfg!(target_os = \"macos\")",
        "fs::set_permissions",
        "seen.lock().unwrap()[i] += 1;",
        "result.expect(\"uninjected namespace compaction\")",
        "fresh_check(",
        "limits(if second",
    ] {
        let changed = src.replace(token, &format!("{token}{token}"));
        assert!(
            std::panic::catch_unwind(|| namespace(&changed)).is_err(),
            "{token}"
        );
    }
}

// These private observers forward the original operation and verify the
// result at the call site. A missing element can otherwise be overwritten
// by a later write or first noticed by an unrelated unwrap.
pub(super) fn monitored(file: &str, src: &str) -> Option<String> {
    let edits: &[(&str, &str, usize)] = match file {
        "tools/atomic-model/src/main.rs" => &[("ffi::run(control)", "handles(control)", 1)],
        "tools/atomic-model/src/budget.rs" | "tools/atomic-model/src/ffi.rs" => &[(
            ".store(next, Ordering::Relaxed)",
            ".write(next, Ordering::Relaxed)",
            1,
        )],
        "xtask/src/sqlite_baseline.rs" => &[
            (r#"cfg!(target_os = "macos")"#, "DARWIN.get()", 2),
            (r#"&binaries["sqlite"].0"#, "sqlite(&binaries)", 1),
            ("sha(&binary)? == hash", "sum(&binary)? == hash", 1),
        ],
        "tools/sqlite-baseline/src/sqlite.rs" => &[
            (
                "unsafe { libc::fcntl(file.as_raw_fd(), libc::F_FULLFSYNC) }",
                "sync_status(file.as_raw_fd())",
                1,
            ),
            ("std::io::Error::last_os_error()", "sync_error()", 1),
            (
                r#"db.pragma_update(None, "page_size","#,
                r#"db.set_page(None, "page_size","#,
                1,
            ),
        ],
        "tools/sqlite-baseline/src/main.rs" => &[
            ("observed.remove(&key)", "observed.claim(&key)", 1),
            ("seed.commit().unwrap()", "seed.submit(&db,work)", 1),
        ],
        "tools/resource-envelope/src/breadth.rs" => &[
            (
                "Database::create_file(&source, limits(CORE))",
                "bounded(&source,limits(CORE))",
                1,
            ),
            ("seed(&db);", "seen(&db);", 1),
            ("state(\"near_cap\"", "stamp(\"near_cap\"", 1),
            ("state(\"image_limit\"", "stamp(\"image_limit\"", 1),
            ("state(\"reopen\"", "stamp(\"reopen\"", 1),
            (
                "state(phase, &db, Updates::Seed",
                "stamp(phase, &db, Updates::Seed",
                1,
            ),
            ("storage::backup_file(&source,", "copy_to(&source,", 1),
            ("storage::restore_file(&backup,", "restore(&backup,", 1),
            (
                "Database::compact_file(destination,",
                "checked_compact(destination,",
                1,
            ),
            (
                "concurrent(dir, &compacted,",
                "check_copy(dir, &compacted,",
                1,
            ),
            ("simulate(&compacted);", "done(&compacted);", 1),
            (
                "verify_values(view, collection, digest,",
                "audit_values(view, collection, digest,",
                1,
            ),
            (
                "state(phase, &db, updates,",
                "audit(phase, &db, updates,",
                1,
            ),
            ("retry_torn_append(&image,", "prove_publication(&image,", 1),
            // The independent torn-append fixture uses a padded seed.
            // Check the selected write before arming the original tear,
            // then compare compacted bytes against its pristine twin.
            ("state(old_phase,", "audit(old_phase,", 2),
            (
                "compact.durable_image().unwrap() == image",
                "same_copy(&compact, image)",
                1,
            ),
            (
                ".unwrap();\n        disk.arm(\n            cut,",
                ".chosen();\n        disk.arm(\n            cut,",
                1,
            ),
            ("value.as_u64()", "value.number()", 1),
        ],
        // This helper has no Windows imports. Admit just the copy operation in
        // the Unix test binary, leaving every native controller gate intact.
        "tools/resource-envelope/src/space.rs" if cfg!(unix) => &[
            (
                "#[cfg(windows)]\npub(super) fn compact_copy",
                "#[cfg(test)]   \npub(super) fn compact_copy",
                1,
            ),
            ("cfg!(unix)", "host_os( )", 1),
            ("fs::remove_file(", "remove_owned(", 2),
        ],
        _ => return None,
    };
    let mut out = src.to_owned();
    for &(from, to, n) in edits {
        assert_eq!(out.matches(from).count(), n, "{file} {from}");
        assert!(to.len() <= from.len());
        out = out.replace(from, &format!("{to:width$}", width = from.len()));
    }
    Some(out)
}

#[test]
fn torn_tail_keeps_both_operands_and_the_real_publish_and_retry_calls() {
    let file = "tools/resource-envelope/src/breadth.rs";
    let src = include_str!("../../../../tools/resource-envelope/src/breadth.rs");
    let out = monitored(file, src).unwrap();
    for token in [
        "io.kind == IoKind::Write",
        ".contains(&physical)",
        "if prefix > last_fit",
        "disk.arm(",
        "Fault::Tear",
        "retry.commit()",
        "db.compact_to(",
        "recover(recovered_phase,",
    ] {
        assert!(src.contains(token));
        assert!(src.match_indices(token).eq(out.match_indices(token)));
    }
    for token in [
        "state(old_phase,",
        "compact.durable_image().unwrap() == image",
        ".unwrap();\n        disk.arm(\n            cut,",
    ] {
        let changed = src.replacen(token, "drift", 1);
        assert!(std::panic::catch_unwind(|| monitored(file, &changed)).is_err());
    }
}

#[test]
fn comparison_and_model_observers_reject_drift() {
    for (file, src, token) in [
        (
            "tools/resource-envelope/src/breadth.rs",
            include_str!("../../../../tools/resource-envelope/src/breadth.rs"),
            "retry_torn_append(&image,",
        ),
        (
            "tools/atomic-model/src/budget.rs",
            include_str!("../../../../tools/atomic-model/src/budget.rs"),
            ".store(next,",
        ),
        (
            "tools/atomic-model/src/main.rs",
            include_str!("../../../../tools/atomic-model/src/main.rs"),
            "ffi::run(control)",
        ),
        (
            "tools/atomic-model/src/ffi.rs",
            include_str!("../../../../tools/atomic-model/src/ffi.rs"),
            ".store(next,",
        ),
        (
            "xtask/src/sqlite_baseline.rs",
            include_str!("../../../../xtask/src/sqlite_baseline.rs"),
            "sha(&binary)? == hash",
        ),
        (
            "tools/sqlite-baseline/src/main.rs",
            include_str!("../../../../tools/sqlite-baseline/src/main.rs"),
            "observed.remove(",
        ),
        (
            "tools/sqlite-baseline/src/sqlite.rs",
            include_str!("../../../../tools/sqlite-baseline/src/sqlite.rs"),
            r#"db.pragma_update(None, "page_size","#,
        ),
    ] {
        let out = monitored(file, src).unwrap();
        assert_eq!(src.len(), out.len());
        for token in ["\n", "if ", "let ", "for ", "?"] {
            assert!(src.match_indices(token).eq(out.match_indices(token)));
        }
        assert!(
            std::panic::catch_unwind(|| monitored(file, &src.replace(token, "changed"))).is_err()
        );
    }
}

#[cfg(unix)]
#[test]
fn space_admits_the_portable_copy_but_preserves_the_token_and_controller_gates() {
    let file = "tools/resource-envelope/src/space.rs";
    let src = include_str!("../../../../tools/resource-envelope/src/space.rs");
    let out = monitored(file, src).unwrap();
    assert_eq!(out.len(), src.len());
    for token in ["\n", "?", "if ", "match ", "&&", "||"] {
        assert!(src.match_indices(token).eq(out.match_indices(token)));
    }
    assert_eq!(
        out.matches("#[cfg(windows)]").count() + 1,
        src.matches("#[cfg(windows)]").count()
    );
    assert!(out.contains("#[cfg(windows)]\n    if kind == \"ntfs-quota\""));
    for token in [
        "pub(super) fn compact_copy",
        "cfg!(unix)",
        "fs::remove_file(",
    ] {
        assert!(
            std::panic::catch_unwind(|| monitored(file, &src.replace(token, "stale"))).is_err()
        );
    }
}

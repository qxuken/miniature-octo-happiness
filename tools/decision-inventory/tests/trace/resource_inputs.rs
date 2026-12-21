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
    format!("{before}{start}{patched}{end}{after}")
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
    format!("{head}pub(super) fn native_failures({out}\nfn first({rest}")
}
#[test]
fn namespace_adapter_preserves_the_controller_and_rejects_an_extra_launch() {
    let src = include_str!("../../../../tools/resource-envelope/src/resilience.rs");
    let out = namespace(src);
    assert_eq!(src.len(), out.len());
    assert!(src.match_indices("if ").eq(out.match_indices("if ")));
    let changed = src.replace(".output()", ".output().output()");
    assert!(std::panic::catch_unwind(|| namespace(&changed)).is_err());
}

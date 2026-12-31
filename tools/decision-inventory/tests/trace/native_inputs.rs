//! Supply deterministic device responses to the private Linux drill. Leave
//! checks, operation selection, successful copies and byte comparisons intact.
pub(super) fn adapt(src: &str) -> String {
    let mut out = src.to_owned();
    for (needle, replacement) in [
        (
            "#[cfg(target_os = \"linux\")]\nmod linux {",
            "#[cfg(test)]mod linux {use super::sim;",
        ),
        ("std::env::var(\"WEEKEND_DB_SOURCE_ID\")", "sim::source()"),
        ("std::env::var(\"WEEKEND_PRIVATE_TMPFS\")", "sim::private()"),
        ("std::env::args().nth(1)", "sim::mode()"),
        ("std::env::args().nth(2)", "sim::root()"),
        ("fs::File::create_new(", "sim::ballast("),
        ("Database::create_file_with_diagnostics(", "sim::denied("),
        ("Database::create_file(", "sim::create("),
        ("tx.commit_with_diagnostics()", "sim::fault(&mut tx,&path)"),
        (
            "storage::with_storage_diagnostics(|| {",
            "sim::diagnose(|| {",
        ),
        (
            "storage::restore_file(&backup, &target,",
            "sim::restore(&backup, &target,",
        ),
        (
            "storage::backup_file(&path, &target,",
            "sim::backup(&path, &target,",
        ),
        (
            "storage::with_storage_diagnostics(|| Database::compact_file(&path,",
            "sim::diagnose(|| sim::compact(&path,",
        ),
        ("storage::inspect_file(", "sim::inspect("),
        ("Database::open_file(path,", "sim::open(path,"),
    ] {
        assert_eq!(out.matches(needle).count(), 1, "{needle}");
        assert!(replacement.len() <= needle.len());
        out = out.replace(
            needle,
            &format!("{replacement:width$}", width = needle.len()),
        );
    }
    assert_eq!(src.len(), out.len());
    out
}

#[test]
fn drill_keeps_native_successes_and_control_locations() {
    let src = include_str!("../../../../examples/native_faults.rs");
    let out = adapt(src);
    for s in [
        "if mode",
        "if restoring",
        "if partial.exists()",
        "for file in",
        "for (name, restoring)",
        "if let Err",
        "for _ in",
        "storage::backup_file(&path, &copied",
        "Database::compact_file(&path, Limits::default()).unwrap()",
    ] {
        assert!(out.contains(s));
        assert_eq!(src.find(s), out.find(s), "{s}");
    }
    assert!(!out.contains("fs::File::create_new"));
    syn::parse_file(&out).unwrap();
    assert!(
        std::panic::catch_unwind(|| adapt(
            &src.replace("tx.commit_with_diagnostics()", "tx.commit()")
        ))
        .is_err()
    );
}

// Only intercept inputs and the two external boundaries (device and output).
// The original controller still stages the writes, inspects both revisions,
// checks every reported error and formats the rows.
pub(super) fn quota(src: &str) -> String {
    let mut out = src.to_owned();
    for (needle, replacement, count) in [
        (
            "#[cfg(any(target_os = \"linux\", windows))]\nmod native {",
            "#[cfg(test)]mod native {use super::p;",
            1,
        ),
        ("    fn rows_json(", "pub fn rows_json(", 1),
        (
            "    fn await_writeback_fault(",
            "pub fn await_writeback_fault(",
            1,
        ),
        (
            "#[cfg(windows)]\n        assert!(!writeback);",
            "if p::ntfs(){assert!(!writeback);}",
            1,
        ),
        (
            "#[cfg(target_os = \"linux\")]\n                let expected_errno = ",
            "let expected_errno = if !p::ntfs(){ ",
            1,
        ),
        (
            ";\n                #[cfg(windows)]\n                let expected_errno = {",
            "} else {",
            1,
        ),
        (
            r#"std::env::var("WEEKEND_PRIVATE_QUOTA_ERRNO")"#,
            "p::calibration()",
            1,
        ),
        ("version::SOURCE_ID", "p::ID", 5),
        ("std::env::var(\"WEEKEND_DB_SOURCE_ID\")", "Some(p::ID)", 1),
        ("std::env::args_os()", "p::args()", 1),
        ("std::fs::symlink_metadata(gate)", "p::metadata(gate)", 1),
        ("Database::open_file(path,", "p::open(path,", 1),
        ("tx.commit_with_diagnostics()", "p::fault(&mut tx, mode)", 1),
        (" println!", " p::out!", 3),
    ] {
        assert_eq!(out.matches(needle).count(), count, "{needle}");
        assert!(replacement.len() <= needle.len());
        out = out.replace(
            needle,
            &format!("{replacement:width$}", width = needle.len()),
        );
    }
    assert_eq!(src.len(), out.len());
    out
}

#[test]
fn quota_keeps_control_offsets_without_emitting_native_reports() {
    let src = include_str!("../../../../tools/quota/fixture.rs");
    let copy = quota(src);
    assert!(
        src.match_indices("if ")
            .all(|(i, token)| copy[i..].starts_with(token))
    );
    assert!(!copy.contains("WEEKEND_PRIVATE_QUOTA_ERRNO"));
    for token in [
        "match ",
        "for ",
        "loop {",
        "stage(",
        "checked_state(",
        "rows_json(",
    ] {
        assert!(
            src.match_indices(token).eq(copy.match_indices(token)),
            "{token}"
        );
    }
    assert!(!copy.contains(" println!"));
    syn::parse_file(&copy).unwrap();
    assert!(
        std::panic::catch_unwind(|| quota(
            &src.replace("tx.commit_with_diagnostics()", "tx.commit()")
        ))
        .is_err()
    );
}

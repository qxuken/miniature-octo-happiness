//! Exercise only the Linux guest's early return on a macOS private checkout.
//! Leave the real guest module disabled. The disposable fixture supplies the
//! opaque argument and records its delivery without invoking any guest code.
pub(super) fn adapt(file: &str, src: String) -> String {
    if file != "xtask/src/main.rs" || !cfg!(target_os = "macos") {
        return src;
    }
    guest(src)
}

fn guest(mut src: String) -> String {
    const LINUX: &str = r#"#[cfg(target_os = "linux")]"#;
    assert!(src.contains(&format!("{LINUX}\nmod quota_guest;")));
    for item in [
        "\n    #[command(hide = true)]\n    QuotaGuest(quota_guest::Options),",
        "\n    if let Task::QuotaGuest(options) = cli.task {\n        return quota_guest::run(options);",
        "\n        Task::QuotaGuest(_) => unreachable!(),",
    ] {
        let gated = format!("{LINUX}{item}");
        assert_eq!(src.matches(&gated).count(), 1, "{item}");
        let start = src.find(&gated).unwrap();
        src.replace_range(
            start..start + LINUX.len(),
            &format!("{:width$}", "#[cfg(test)]", width = LINUX.len()),
        );
    }
    // A suppressed successful binding alone can reach this arm. Return an
    // explicit error so the dispatch assertion, not an unrelated panic,
    // identifies the missed early return.
    let fallback = "Task::QuotaGuest(_) => unreachable!()";
    assert_eq!(src.matches(fallback).count(), 1);
    src.replace(fallback, "Task::QuotaGuest(_) => late_guest()  ")
}

#[test]
fn only_the_private_early_return_is_enabled() {
    let src = include_str!("../../../../xtask/src/main.rs");
    let out = guest(src.to_owned());
    assert!(syn::parse_file(&out).is_ok());
    assert_eq!(src.len(), out.len());
    for token in ["\n", "?", "if ", "match "] {
        assert!(src.match_indices(token).eq(out.match_indices(token)));
    }
    assert!(out.contains("#[cfg(target_os = \"linux\")]\nmod quota_guest;"));
    assert!(out.contains("#[cfg(target_os = \"linux\")]\nmod quota_host;"));
    assert!(out.contains("Task::QuotaGuest(_) => late_guest()"));
    for token in [
        "mod quota_guest;",
        "QuotaGuest(quota_guest::Options)",
        "quota_guest::run(options)",
        "Task::QuotaGuest(_) => unreachable!()",
    ] {
        let changed = src.replacen(token, "changed", 1);
        assert!(std::panic::catch_unwind(|| guest(changed)).is_err());
    }
    assert_eq!(adapt("other.rs", src.to_owned()), src);
}

//! Preserve all call-site spans. Only the opt-in matrix fixture supplies
//! scripted compiler replies. The ordinary probes still execute their commands.
pub(super) fn adapt(src: &str) -> String {
    const BEFORE: &str = "c.command(";
    const AFTER: &str = "c.toolcmd(";
    assert_eq!(BEFORE.len(), AFTER.len());
    assert_eq!(src.matches(BEFORE).count(), 19);
    const ARCH: &str = r#"cfg!(target_arch = "aarch64")"#;
    assert_eq!(src.matches(ARCH).count(), 1);
    src.replace(BEFORE, AFTER)
        .replace(ARCH, &format!("{:width$}", "arm64()", width = ARCH.len()))
}

#[test]
fn changed_probe_invocations_require_adapter_review() {
    let src = include_str!("../../../../xtask/src/probe.rs");
    let out = adapt(src);
    assert_eq!(src.len(), out.len());
    assert!(src.match_indices('?').eq(out.match_indices('?')));
    let arch = r#"cfg!(target_arch = "aarch64")"#;
    let selection = format!("{:width$}", "arm64()", width = arch.len());
    assert_eq!(
        out.replace("c.toolcmd(", "c.command(")
            .replace(&selection, arch),
        src
    );
    for token in ["c.command(", arch] {
        let changed = src.replacen(token, "changed", 1);
        assert!(std::panic::catch_unwind(|| adapt(&changed)).is_err());
    }
}

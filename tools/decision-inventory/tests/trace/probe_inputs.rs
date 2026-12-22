//! Preserve all call-site spans. Only the opt-in matrix fixture supplies
//! scripted compiler replies. The ordinary probes still execute their commands.
pub(super) fn adapt(src: &str) -> String {
    const BEFORE: &str = "c.command(";
    const AFTER: &str = "c.toolcmd(";
    assert_eq!(BEFORE.len(), AFTER.len());
    assert_eq!(src.matches(BEFORE).count(), 19);
    src.replace(BEFORE, AFTER)
}

#[test]
fn changed_probe_invocations_require_adapter_review() {
    let src = include_str!("../../../../xtask/src/probe.rs");
    assert_eq!(adapt(src).replace("c.toolcmd(", "c.command("), src);
    let changed = src.replacen("c.command(", "c.command_at(", 1);
    assert!(std::panic::catch_unwind(|| adapt(&changed)).is_err());
}

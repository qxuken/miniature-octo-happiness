//! Supply readiness and inert Windows reports only to the disposable snapshot
//! controllers. Preserve the source byte positions of each decision.
pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
    let (mut out, edits): (String, &[(&str, &str)]) = match file {
        "xtask/src/snapshot_month.rs" if cfg!(target_os = "macos") => {
            (src.to_owned(), &[("c.ready_process(", "c.replay_ready(")])
        }
        "xtask/src/replica_progress.rs" if cfg!(unix) => (
            src.to_owned(),
            &[
                ("supervise::run(", "transcript::go("),
                (
                    "#[cfg(windows)]\n    fn run_cli(",
                    "#[cfg(test)]   \n    fn win_cli(",
                ),
                (
                    "use crate::trace_process::{self, Request};",
                    "use crate::trace_process::Request;",
                ),
                ("trace_process::run(", "inert::report("),
            ],
        ),
        _ => return None,
    };
    for &(from, to) in edits {
        assert_eq!(out.matches(from).count(), 1, "{file} {from}");
        assert!(to.len() <= from.len());
        out = out.replace(from, &format!("{to:width$}", width = from.len()));
    }
    assert_eq!(out.len(), src.len());
    Some(out)
}

#[cfg(unix)]
#[test]
fn offline_reports_require_both_dispatches_and_keep_residual_offsets() {
    let src = include_str!("../../../../xtask/src/replica_progress.rs");
    let file = "xtask/src/replica_progress.rs";
    let adapted = adapt(file, src).unwrap();
    for from in ["supervise::run(", "trace_process::run("] {
        assert!(!adapted.contains(from));
        let changed = src.replacen(from, "moved(", 1);
        assert!(std::panic::catch_unwind(|| adapt(file, &changed)).is_err());
    }
    assert!(src.match_indices('?').eq(adapted.match_indices('?')));
    assert!(syn::parse_file(&adapted).is_ok());
}

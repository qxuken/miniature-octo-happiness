//! Supply private command and readiness transcripts in disposable copies.
//! Preserve the source byte positions of each decision.
pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
    let (mut out, edits): (String, &[(&str, &str)]) = match file {
        "xtask/src/snapshot_upgrade.rs" if cfg!(target_os = "macos") => (
            src.to_owned(),
            &[
                (
                    "#[cfg(windows)]\n    fn prepare_credentials(",
                    "#[cfg(test)]   \n    fn fixture_credentials(",
                ),
                ("c.restrict_directories(", "c.record_directories("),
                (
                    "c.command(args, label, None, 45.)",
                    "c.shipper(args, label, None, 45.)",
                ),
                ("let out = c.command(", "let out = c.shipper("),
            ],
        ),
        "xtask/src/incident_recovery.rs" if cfg!(unix) => (
            src.to_owned(),
            &[
                ("self.c.command(argv,", "self.c.consult(argv,"),
                ("self.c.command_exit(argv,", "self.c.rejected(argv,"),
                (".command_exit(rejected,", ".rejected(rejected,"),
                ("self.c.loopback(", "self.c.recovery("),
            ],
        ),
        "xtask/src/snapshot_upgrade_linux.rs" if cfg!(target_os = "macos") => {
            assert_eq!(src.matches("c.command(").count(), 21);
            (
                src.replace("c.command(", "c.replica("),
                &[
                    ("c.ready_process(", "c.finite_reply("),
                    (
                        r#"TcpListener::bind("127.0.0.1:0")"#,
                        "crate::snapshot_proof::reserve()",
                    ),
                ],
            )
        }
        "xtask/src/snapshot_month.rs" if cfg!(target_os = "macos") => (
            src.to_owned(),
            &[
                ("c.ready_process(", "c.replay_ready("),
                (
                    r#"TcpListener::bind("127.0.0.1:0")"#,
                    "crate::snapshot_proof::reserve()",
                ),
            ],
        ),
        "xtask/src/replica_progress/monitor.rs" if cfg!(unix) => (
            src.to_owned(),
            &[("thread::sleep(interval)", "super::pause(interval)")],
        ),
        "xtask/src/replica_progress.rs" if cfg!(unix) => (
            src.to_owned(),
            &[
                ("file.read(&mut buffer)", "file.poll(&mut buffer)"),
                (
                    "let after = file_signature(&file)",
                    "let after = post_read(&file)",
                ),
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

#[cfg(target_os = "macos")]
#[test]
fn controller_transcripts_require_exact_command_and_readiness_calls() {
    for (file, src, calls) in [
        (
            "xtask/src/snapshot_upgrade_linux.rs",
            include_str!("../../../../xtask/src/snapshot_upgrade_linux.rs"),
            &["c.command(", "c.ready_process(", "TcpListener::bind("][..],
        ),
        (
            "xtask/src/snapshot_month.rs",
            include_str!("../../../../xtask/src/snapshot_month.rs"),
            &["c.ready_process(", "TcpListener::bind("][..],
        ),
        (
            "xtask/src/snapshot_upgrade.rs",
            include_str!("../../../../xtask/src/snapshot_upgrade.rs"),
            &[
                "c.command(args, label, None, 45.)",
                "let out = c.command(",
                "c.restrict_directories(",
                "#[cfg(windows)]\n    fn prepare_credentials(",
            ][..],
        ),
        (
            "xtask/src/incident_recovery.rs",
            include_str!("../../../../xtask/src/incident_recovery.rs"),
            &[
                "self.c.command(argv,",
                "self.c.command_exit(argv,",
                ".command_exit(rejected,",
                "self.c.loopback(",
            ][..],
        ),
    ] {
        let out = adapt(file, src).unwrap();
        for &name in calls {
            assert!(!out.contains(name));
            let drift = src.replacen(name, "changed(", 1);
            assert!(std::panic::catch_unwind(|| adapt(file, &drift)).is_err());
        }
        assert!(out.match_indices('?').eq(src.match_indices('?')));
        assert!(syn::parse_file(&out).is_ok());
    }
}

#[cfg(unix)]
#[test]
fn offline_reports_require_both_dispatches_and_keep_residual_offsets() {
    let monitor = include_str!("../../../../xtask/src/replica_progress/monitor.rs");
    let timer = "xtask/src/replica_progress/monitor.rs";
    let copied = adapt(timer, monitor).unwrap();
    assert!(copied.match_indices('?').eq(monitor.match_indices('?')));
    assert!(!copied.contains("thread::sleep("));
    assert!(
        std::panic::catch_unwind(|| adapt(timer, &monitor.replace("thread::sleep", "stale")))
            .is_err()
    );
    let src = include_str!("../../../../xtask/src/replica_progress.rs");
    let file = "xtask/src/replica_progress.rs";
    let adapted = adapt(file, src).unwrap();
    for from in [
        "supervise::run(",
        "trace_process::run(",
        "file.read(&mut buffer)",
        "let after = file_signature(&file)",
    ] {
        assert!(!adapted.contains(from));
        let changed = src.replacen(from, "moved(", 1);
        assert!(std::panic::catch_unwind(|| adapt(file, &changed)).is_err());
    }
    assert!(src.match_indices('?').eq(adapted.match_indices('?')));
    assert!(syn::parse_file(&adapted).is_ok());
}

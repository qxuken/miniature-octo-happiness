//! Keep command lines, staging and validation in the worker. Use a private
//! seed path and an inert sink for the Windows build and execution requests.
//! For coverage and cache tests inject individual receipt and filesystem inputs.
pub(super) fn adapt(file: &str, src: &str) -> String {
    let changes: &[(&str, &str, usize)] = match file {
        "xtask/src/support.rs" => &[("SystemTime::now()", "scratch_time()", 1)],
        "xtask/src/trace_process.rs" => &[("crate::supervise::run(", "trace_report(", 1)],
        "xtask/src/coverage.rs" => &[(
            r#"c.command(probe, "instrumentation-probe", None, 30.)"#,
            "tests_artifacts::probe_result(c, probe)",
            1,
        )],
        "xtask/src/mutations/preview.rs" => &[
            ("fs::create_dir(&dir)", "cache::make(&dir)", 1),
            ("fs::create_dir(&lease)", "cache::make(&lease)", 1),
            ("fs::metadata(output)", "cache::meta(output)", 1),
            (
                "fs::symlink_metadata(dir.join(\"build\"))",
                "cache::stat(dir.join(\"build\"))",
                1,
            ),
            ("fs::symlink_metadata(&ready)", "cache::stat(&ready)", 1),
        ],
        "xtask/src/artifact_trace.rs" => &[
            (r#"Path::new("/seed")"#, "fixture_seed(run)", 1),
            (
                "detached delivered trace worker; no Git identity",
                "offline worker transcript, simulated tools",
                1,
            ),
        ],
        "xtask/src/toolchain.rs" => &[
            (
                r#"cfg!(all(windows, target_arch = "x86_64"))"#,
                "offline::allowed(run)",
                1,
            ),
            (
                "compiler_environment(run, scratch.path())",
                "offline::env(run, scratch.path())",
                1,
            ),
            ("run.status(", "run.record(", 2),
            (
                r#"println!("Compiled Windows C and C++ consumers passed against delivered DLL");"#,
                "",
                1,
            ),
        ],
        _ => panic!("unexpected artifact controller {file}"),
    };
    let mut out = src.to_owned();
    for &(before, after, n) in changes {
        assert_eq!(out.matches(before).count(), n, "{file}: {before}");
        assert!(after.len() <= before.len());
        out = out.replace(before, &format!("{after:width$}", width = before.len()));
    }
    assert_eq!(out.len(), src.len());
    out
}

#[test]
fn disposable_consumers_use_only_recorded_calls_and_private_worker_seeds() {
    for (file, src, token) in [
        (
            "xtask/src/trace_process.rs",
            include_str!("../../../../xtask/src/trace_process.rs"),
            "crate::supervise::run(",
        ),
        (
            "xtask/src/support.rs",
            include_str!("../../../../xtask/src/support.rs"),
            "SystemTime::now()",
        ),
        (
            "xtask/src/coverage.rs",
            include_str!("../../../../xtask/src/coverage.rs"),
            "c.command(probe,",
        ),
        (
            "xtask/src/mutations/preview.rs",
            include_str!("../../../../xtask/src/mutations/preview.rs"),
            "fs::create_dir(&lease)",
        ),
        (
            "xtask/src/artifact_trace.rs",
            include_str!("../../../../xtask/src/artifact_trace.rs"),
            r#"Path::new("/seed")"#,
        ),
        (
            "xtask/src/toolchain.rs",
            include_str!("../../../../xtask/src/toolchain.rs"),
            "run.status(",
        ),
    ] {
        let out = adapt(file, src);
        assert!(!out.contains(token));
        assert!(out.match_indices('?').eq(src.match_indices('?')));
        let drift = src.replacen(token, "changed", 1);
        assert!(std::panic::catch_unwind(|| adapt(file, &drift)).is_err());
    }
}

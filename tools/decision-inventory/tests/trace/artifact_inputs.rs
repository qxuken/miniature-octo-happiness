//! Keep command lines, staging and validation in the worker. Use a private
//! seed path and an inert sink for the Windows build and execution requests.
//! For coverage and cache tests inject individual receipt and filesystem inputs.
pub(super) fn adapt(file: &str, src: &str) -> String {
    let changes: &[(&str, &str, usize)] = match file {
        "xtask/src/support.rs" => &[
            ("SystemTime::now()", "scratch_time()", 1),
            ("fs::create_dir(&p)", "create_scratch(&p)", 1),
            (
                r#"eprintln!("xtask: could not retire {}: {e}", self.path.display())"#,
                "report_retirement(&self.path, &e)",
                1,
            ),
            (r#"cfg!(target_os = "macos")"#, r#"os_is("macos")"#, 1),
            (r#"cfg!(target_os = "linux")"#, r#"os_is("linux")"#, 1),
            (r#"cfg!(target_os = "windows")"#, r#"os_is("windows")"#, 1),
            ("cfg!(windows)", "win_host()", 1),
        ],
        "xtask/src/abi.rs" => &[
            (
                r#"eprintln!("xtask ABI cleanup: {e:#}")"#,
                r#"cleanup!("xtask ABI cleanup: {e:#}")"#,
                1,
            ),
            (r#"cfg!(target_os = "macos")"#, r#"os_is("macos")"#, 1),
            (
                r#"cfg!(all(
                target_os = "linux",
                any(target_arch = "x86_64", target_arch = "aarch64")
            ))"#,
                "supports_linux_replacement()",
                1,
            ),
            ("cfg!(windows)", "win_host()", 1),
        ],
        "xtask/src/c_sanitizers.rs" => &[
            (r#"cfg!(target_os = "macos")"#, r#"os_is("macos")"#, 2),
            (r#"cfg!(target_os = "linux")"#, r#"os_is("linux")"#, 1),
        ],
        "xtask/src/delivery.rs" => &[("cfg!(windows)", "win_host()", 1)],
        "xtask/src/study_upgrade.rs" => &[(
            "fs::remove_dir_all(&runtime)",
            "retire_runtime(&runtime)",
            1,
        )],
        "xtask/src/delivered_faults.rs" => &[
            (
                "validate(&row, mode as u32)",
                "observed(&row, mode as u32)",
                1,
            ),
            (
                "validate(&bad, mode as u32)",
                "observed(&bad, mode as u32)",
                2,
            ),
            ("combine(&a, &b, 1)", "checked(&a, &b, 1)", 1),
        ],
        "xtask/src/delivery_matrix.rs" => {
            &[("serde_json::to_string_pretty", "tests_artifacts::pretty", 1)]
        }
        "xtask/src/r1_plan/qualify/dispatch/capture.rs" => {
            &[("serde_json::to_string_pretty", "super::super::logged", 1)]
        }
        "xtask/src/r1_plan/qualify/worker.rs" => &[
            ("serde_json::to_string_pretty", "super::logged", 1),
            ("std::env::consts::OS", "dispatch_host()", 1),
            ("session.job(&job)", "session.one(&job)", 1),
        ],
        "xtask/src/trace_process.rs" => &[
            ("crate::supervise::run(", "trace_report(", 1),
            // Use the real report predicates with the inert Windows child.
            // Keep the normal Unix path as the default for unstopped requests.
            ("#[cfg(windows)]\n    pub ", "#[cfg(test)]   \n    pub ", 5),
            (
                "#[cfg(windows)]\n        if self.stopped",
                "#[cfg(test)]   \n        if self.stopped",
                1,
            ),
            (
                "#[cfg(windows)]\npub fn run_stoppable",
                "#[cfg(test)]   \npub fn run_stoppable",
                1,
            ),
            (
                "report.failure\n            },\n        })",
                "report.failure\n},..Default::default()})",
                1,
            ),
        ],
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
            (r#"cfg!(target_os = "macos")"#, r#"os_is("macos")"#, 7),
            (
                "let execution = c.command_at(",
                "let execution = launch(c,",
                1,
            ),
            (r#"Path::new("/seed")"#, "fixture_seed(run)", 1),
            (
                "detached delivered trace worker; no Git identity",
                "offline worker transcript, simulated tools",
                1,
            ),
        ],
        "xtask/src/toolchain.rs" => &[
            ("cfg!(windows)", "win_host()", 5),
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
        // Binary decisions are indexed by both ends of their syntax span.
        // Trailing whitespace preserves the next token but shortens the
        // final operand. Keep the padding inside the call instead.
        let padded = if before.starts_with("cfg!(") {
            let call = after.strip_suffix(')').unwrap();
            format!("{call:width$})", width = before.len() - 1)
        } else {
            format!("{after:width$}", width = before.len())
        };
        out = out.replace(before, &padded);
    }
    assert_eq!(out.len(), src.len());
    out
}

#[test]
fn abi_host_inputs_keep_both_ends_of_each_short_circuit_span() {
    use syn::{spanned::Spanned, visit::Visit};
    #[derive(Default)]
    struct Conditions(Vec<[std::ops::Range<usize>; 3]>);
    impl<'a> Visit<'a> for Conditions {
        fn visit_expr_binary(&mut self, e: &'a syn::ExprBinary) {
            if matches!(e.op, syn::BinOp::And(_) | syn::BinOp::Or(_)) {
                self.0.push([
                    e.span().byte_range(),
                    e.left.span().byte_range(),
                    e.right.span().byte_range(),
                ]);
            }
            syn::visit::visit_expr_binary(self, e);
        }
    }
    let spans = |src| {
        let mut conditions = Conditions::default();
        conditions.visit_file(&syn::parse_file(src).unwrap());
        conditions.0
    };
    let src = include_str!("../../../../xtask/src/abi.rs");
    let expected = spans(src);
    assert!(expected.len() >= 2);
    assert_eq!(spans(&adapt("xtask/src/abi.rs", src)), expected);
}

#[test]
fn disposable_consumers_use_only_recorded_calls_and_private_worker_seeds() {
    for (file, src, token) in [
        (
            "xtask/src/abi.rs",
            include_str!("../../../../xtask/src/abi.rs"),
            "cfg!(windows)",
        ),
        (
            "xtask/src/delivery.rs",
            include_str!("../../../../xtask/src/delivery.rs"),
            "cfg!(windows)",
        ),
        (
            "xtask/src/delivery_matrix.rs",
            include_str!("../../../../xtask/src/delivery_matrix.rs"),
            "serde_json::to_string_pretty",
        ),
        (
            "xtask/src/r1_plan/qualify/dispatch/capture.rs",
            include_str!("../../../../xtask/src/r1_plan/qualify/dispatch/capture.rs"),
            "serde_json::to_string_pretty",
        ),
        (
            "xtask/src/r1_plan/qualify/worker.rs",
            include_str!("../../../../xtask/src/r1_plan/qualify/worker.rs"),
            "serde_json::to_string_pretty",
        ),
        (
            "xtask/src/c_sanitizers.rs",
            include_str!("../../../../xtask/src/c_sanitizers.rs"),
            r#"cfg!(target_os = "macos")"#,
        ),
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
            "xtask/src/support.rs",
            include_str!("../../../../xtask/src/support.rs"),
            r#"eprintln!("xtask: could not retire {}: {e}", self.path.display())"#,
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

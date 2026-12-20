//! Enable only controller bodies in disposable Unix tests. Public Windows
//! admission, metadata and reparse checks retain their original cfg gates.
//! A scripted receipt can never stand in for native evidence.
const TRACE: &str = "xtask/src/windows_trace.rs";
const FAULTS: &str = "xtask/src/windows_faults.rs";

pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
    if !cfg!(unix) {
        return None;
    }
    let (gates, calls): (&[&str], &[(&str, &str, usize)]) = match file {
        TRACE => (
            &[
                "fn odin_command(",
                "    InjectedFaults {",
                "    DiskFull {",
                "fn inputs(",
                "fn package_odin(",
                "fn copy_package(",
                "fn native(",
            ],
            &[
                ("crate::windows_process::volume(", "offline::volume(", 1),
                ("std::env::current_exe()", "offline::runner(run)", 1),
                (
                    "crate::toolchain::compiler_environment(",
                    "offline::compiler_environment(",
                    1,
                ),
                (
                    // Borrow the simulated path *after* the original try site.
                    // Use the preceding space so the probe wraps only the Result.
                    r#" dll.to_str().context("UTF-8 DLL path")"#,
                    "&offline::drive(&dll)",
                    2,
                ),
                (r#"println!("{summary}");"#, "drop(summary);", 1),
            ],
        ),
        FAULTS => (
            &["mod native {", "pub(super) use native::"],
            &[
                ("trace_process::call,", "windows_trace::call,", 1),
                ("windows_volume", "windows_trace", 12),
                (
                    "crate::windows_quota::exhaust(",
                    "crate::windows_trace::exhaust(",
                    1,
                ),
                (
                    r#" self.dll.to_str().context("UTF-8 DLL path")"#,
                    "&crate::windows_trace::drive(self.dll)",
                    1,
                ),
            ],
        ),
        _ => return None,
    };
    let mut out = src.to_owned();
    for gate in gates {
        let needle = format!("#[cfg(windows)]\n{gate}");
        assert_eq!(out.matches(&needle).count(), 1, "{file}: {gate}");
        out = out.replace(&needle, &format!("#[cfg(test)]   \n{gate}"));
    }
    for &(before, after, count) in calls {
        assert_eq!(out.matches(before).count(), count, "{file}: {before}");
        assert!(after.len() <= before.len());
        out = out.replace(before, &format!("{after:width$}", width = before.len()));
    }
    assert_eq!(out.len(), src.len());
    Some(out)
}

#[cfg(unix)]
#[test]
fn adapters_require_known_platform_boundaries_and_preserve_offsets() {
    let trace = include_str!("../../../../xtask/src/windows_trace.rs");
    let faults = include_str!("../../../../xtask/src/windows_faults.rs");
    let out = adapt(TRACE, trace).unwrap();
    assert!(out.contains("#[cfg(windows)]\nuse crate::trace_process::{call, write_proof}"));
    assert!(out.contains("#[cfg(windows)]\n    {\n        native("));
    assert!(!out.contains("crate::windows_process::"));
    let other = adapt(FAULTS, faults).unwrap();
    for native in ["windows_volume", "trace_process::call", "windows_quota"] {
        assert!(!other.contains(native));
    }
    for (file, src, updated, needle) in [
        (TRACE, trace, out, "crate::toolchain::compiler_environment"),
        (FAULTS, faults, other, "windows_volume::with_volume"),
    ] {
        assert!(syn::parse_file(&updated).is_ok());
        let offsets = |s: &str| s.match_indices('?').map(|(i, _)| i).collect::<Vec<_>>();
        assert_eq!(offsets(src), offsets(&updated));
        for (i, _) in src.match_indices("dll.to_str().context(\"UTF-8 DLL path\")") {
            let start = i - if file == FAULTS { "self.".len() } else { 0 };
            assert_eq!(&updated[start - 1..start], "&");
            assert!(!updated[start..].starts_with('&'));
        }
        let stale = src.replacen(needle, "changed", 1);
        assert!(std::panic::catch_unwind(|| adapt(file, &stale)).is_err());
    }
}

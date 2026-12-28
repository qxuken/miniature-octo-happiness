//! Capture effects in the disposable checkout. Keep all decision offsets
//! intact and reject any source drift at the substituted call sites.
pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
    if !cfg!(unix) {
        return None;
    }
    let calls: &[(&str, &str)] = match file {
        "apps/weekend-replicate/examples/live_month.rs" => &[(
            "eprintln!(\"{error}\");\n        std::process::exit(1)",
            "warn(&error);\n        stop(1)",
        )],
        "fuzz/src/snapshot.rs" => &[
            ("fs::create_dir(&path)", "mkdir(&path)"),
            ("fs::remove_dir_all(&self.0)", "retire_dir(&self.0)"),
        ],
        "xtask/src/assurance.rs" => {
            &[("ready_line(&request.stdout)", "read_ready(&request.stdout)")]
        }
        "xtask/src/mutations.rs" => &[
            (
                "preview::explain(&c.output, &case)",
                "hint(&c.output, &case)",
            ),
            (
                "eprintln!(\n                \"Preview caught",
                "summary!( \n                \"Preview caught",
            ),
            (
                "let report = &row[\"supervision\"];",
                "let report = lease_report(row);",
            ),
        ],
        "xtask/src/r1_plan/qualify/bundle.rs" => &[(
            "serde_json::to_string_pretty(&report)",
            "super::logged(&report)",
        )],
        "xtask/src/r1_plan/qualify/dispatch/unix.rs" => &[(
            "serde_json::to_string_pretty(&report)",
            "super::super::logged(&report)",
        )],
        _ => return None,
    };
    let mut out = src.to_owned();
    for &(from, to) in calls {
        assert_eq!(out.matches(from).count(), 1, "{file} {from}");
        assert!(to.len() <= from.len(), "{file} {to}");
        out = out.replace(from, &format!("{to:width$}", width = from.len()));
    }
    Some(out)
}

#[cfg(unix)]
#[test]
fn captured_calls_preserve_decisions_and_require_the_original_site() {
    macro_rules! check {
        ($file:literal) => {{
            let src = include_str!(concat!("../../../../", $file));
            let out = adapt($file, src).unwrap();
            syn::parse_file(&out).unwrap();
            assert_eq!(src.len(), out.len());
            for token in ["?", "if ", "&&", "||"] {
                assert!(
                    src.match_indices(token).eq(out.match_indices(token)),
                    "{}",
                    $file
                );
            }
            assert!(std::panic::catch_unwind(|| adapt($file, &out)).is_err());
        }};
    }
    check!("apps/weekend-replicate/examples/live_month.rs");
    check!("fuzz/src/snapshot.rs");
    check!("xtask/src/assurance.rs");
    check!("xtask/src/mutations.rs");
    check!("xtask/src/r1_plan/qualify/bundle.rs");
    check!("xtask/src/r1_plan/qualify/dispatch/unix.rs");
}

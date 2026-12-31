//! Exercise the archived caller against the current test allocator in the
//! disposable Unix fixture only. Neither the archived API nor the engine
//! build configuration is emulated. Preserve both decisions byte for byte.
const FILE: &str = "tools/resource-envelope/src/compound.rs";
const CURRENT: &str = r#"            #[cfg(not(legacy_allocation_hook))]
            let result = "#;
const SWITCH: &str = r#";
            #[cfg(legacy_allocation_hook)]
            let result = {"#;
const BODY: &str = r#"
                if name == "allocation" {
                    db.fail_allocations_after(Some(0));
                }
                let result = tx.commit();
                db.fail_allocations_after(None);
                result
            };"#;

pub(super) fn adapt(file: &str, mut src: String) -> String {
    if !cfg!(unix) || file != FILE {
        return src;
    }
    let schedule = format!(
        "{CURRENT}if let Some(allocator) = &allocator {{
                allocator.with_refusal(0, || tx.commit())
            }} else {{
                tx.commit()
            }}{SWITCH}{BODY}"
    );
    assert_eq!(src.matches(&schedule).count(), 1, "review caller contract");
    for (from, to) in [
        (CURRENT, "let result=if !tiny_faults::archived(){\n"),
        (
            SWITCH,
            " \n}else{ let(db,tx)=tiny_faults::legacy(\n&allocator,&mut tx);",
        ),
    ] {
        assert_eq!(src.matches(from).count(), 1);
        let mut lines = to.split('\n');
        let replacement = from
            .split('\n')
            .map(|line| format!("{:width$}", lines.next().unwrap(), width = line.len()))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(lines.next().is_none());
        assert_eq!(replacement.len(), from.len());
        src = src.replace(from, &replacement);
    }
    src
}

#[cfg(unix)]
#[test]
fn both_commit_paths_keep_their_positions_and_reject_caller_drift() {
    let src = include_str!("../../../../tools/resource-envelope/src/compound.rs");
    let out = adapt(FILE, src.into());
    assert_eq!(src.len(), out.len());
    for needle in ["if let Some(allocator) = &allocator", BODY, "tx.commit()"] {
        let offsets = |s: &str| s.match_indices(needle).map(|m| m.0).collect::<Vec<_>>();
        assert_eq!(offsets(src), offsets(&out));
    }
    for needle in ["with_refusal(0,", "after(Some(0))", "after(None)"] {
        let stale = src.replace(needle, "changed");
        assert!(std::panic::catch_unwind(|| adapt(FILE, stale)).is_err());
    }
}

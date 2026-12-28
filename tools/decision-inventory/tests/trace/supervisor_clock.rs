//! Opt-in timing for the disposable Unix preview supervisor only. Keep
//! stdout for its JSON response and the child's two streams for the verdict.

const SPAWN: &str = "        let mut child = command.spawn().context(\"spawn child\")?;\n";
const CLEANUP: &str = "        if let Err(e) = observed {\n";
const FINISH: &str = "        Ok(())\n    }\n    #[cfg(test)]\n    mod controls {\n";
const MARKER: &str = "WDB_SUPERVISOR_NS ";

pub(super) fn instrument(source: &str) -> String {
    assert!(!source.contains(MARKER), "supervisor already timed");
    let offsets = [
        "    fn execute_with(\n",
        SPAWN,
        "        let observed = (|| -> Result<()> {\n",
        CLEANUP,
        "        if let Err(e) = retire(&mut child, request, report, &mut owned, inspect) {\n",
        "        report.stderr_bytes = err.count;\n",
        FINISH,
    ]
    .map(|anchor| {
        let mut hits = source.match_indices(anchor);
        let (offset, _) = hits.next().unwrap_or_else(|| panic!("missing {anchor:?}"));
        assert!(hits.next().is_none(), "ambiguous {anchor:?}");
        offset
    });
    assert!(offsets.is_sorted(), "supervisor execution order changed");
    let [_, spawn, _, cleanup, _, _, finish] = offsets;

    // Sample before writing. A lost timing line must not change supervision.
    let mut timed = source.to_owned();
    timed.insert_str(
        finish,
        &format!(
            r#"        let preview_done = Instant::now();
        let _ = writeln!(std::io::stderr().lock(), "{MARKER}{{}} {{}}",
            preview_observed.duration_since(preview_spawn).as_nanos(),
            preview_done.duration_since(preview_observed).as_nanos());
"#
        ),
    );
    timed.insert_str(cleanup, "        let preview_observed = Instant::now();\n");
    timed.insert_str(spawn, "        let preview_spawn = Instant::now();\n");
    timed
}

// Expect exactly one complete line from this single-request supervisor.
pub(super) fn split(stderr: &[u8]) -> Option<(u64, u64)> {
    fn nanos(s: &str) -> Option<u64> {
        if !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse().ok()
    }
    let line = std::str::from_utf8(stderr).ok()?.strip_suffix('\n')?;
    let (child, cleanup) = line.strip_prefix(MARKER)?.split_once(' ')?;
    Some((nanos(child)?, nanos(cleanup)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = include_str!("../../../../xtask/src/supervise.rs");

    #[test]
    fn one_probe_requires_unique_ordered_execution_boundaries() {
        let timed = instrument(SOURCE);
        syn::parse_file(&timed).unwrap();
        assert_eq!(timed.matches(MARKER).count(), 1);
        for invalid in [
            timed,
            SOURCE.replace(SPAWN, ""),
            SOURCE.replace(CLEANUP, &CLEANUP.repeat(2)),
            format!("{FINISH}{}", SOURCE.replace(FINISH, "")),
        ] {
            assert!(std::panic::catch_unwind(|| instrument(&invalid)).is_err());
        }
    }

    #[test]
    fn accepts_only_one_complete_unsigned_pair() {
        let line = b"WDB_SUPERVISOR_NS 0 18446744073709551615\n";
        assert_eq!(split(line), Some((0, u64::MAX)));
        assert_eq!(split(&line.repeat(2)), None);
        assert_eq!(split(b""), None);
        assert_eq!(split(b"other 1 2\n"), None);
        assert_eq!(split(b"WDB_SUPERVISOR_NS 1 \xff\n"), None);
        for bad in [
            "1 2",
            "1\n",
            "1 2 3\n",
            "1  2\n",
            "+1 2\n",
            "1 -2\n",
            "1 18446744073709551616\n",
        ] {
            assert_eq!(split(format!("{MARKER}{bad}").as_bytes()), None);
        }
    }
}

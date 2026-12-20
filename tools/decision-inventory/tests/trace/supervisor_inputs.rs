//! Replace the Unix supervisor's OS boundaries in the disposable test copy.
//! Use equal-width identifiers even inside expressions with nested probes.
pub(super) fn adapt(src: &str) -> String {
    let (body, tests) = src
        .split_once("    #[cfg(test)]\n    mod controls {")
        .unwrap();
    let mut out = body.to_owned();
    for (before, after, count) in [
        ("unix::execute(request,", "unix::harness(request,", 1),
        ("child: &mut Child,", "child: &mut dyn C,", 1),
        ("command.spawn()", "command.start()", 1),
        (".spawn()?", ".watch()?", 1),
        ("signal(root,", "notice(root,", 1),
        ("signal(row.pid,", "notice(row.pid,", 1),
        ("signal(-pid,", "notice(-pid,", 1),
        ("match exited(child.id())", "match finish(child.id())", 1),
        (
            "let signals = Signals::new()",
            "let signals = fake_signals()",
            1,
        ),
        (
            "std::env::var(\"HELPER_PROCESS_JOURNAL\")",
            "host_variable(\"HELPER_PROCESS_JOURNAL\")",
            1,
        ),
        ("group_rss(child.id()", "group_mem(child.id()", 1),
        ("probe(&[\"-axo\"", "reply(&[\"-axo\"", 2),
        ("match probe(&[\"-o\"", "match reply(&[\"-o\"", 1),
        ("Err(_) if exited(pid)?", "Err(_) if finish(pid)?", 1),
    ] {
        assert_eq!(before.len(), after.len(), "{before}");
        assert_eq!(out.matches(before).count(), count, "{before}");
        out = out.replace(before, after);
    }
    let (head, work) = out.split_once("    fn retire(").unwrap();
    let (prefix, tail) = head.split_once("    fn probe(").unwrap();
    let (probe, suffix) = tail.split_once("    fn proc_identity(").unwrap();
    assert!(!probe.contains(".spawn("));
    let probe = probe
        .replace("Instant::now()", "sample_clock()")
        .replace("thread::sleep(", "scripted_wait(")
        .replace("started.elapsed()", "duration(started)");
    let mut work = work.to_owned();
    for (before, after, count) in [
        ("Instant::now()", "sample_clock()", 13),
        ("thread::sleep(", "scripted_wait(", 5),
        ("started.elapsed()", "duration(started)", 1),
    ] {
        assert_eq!(work.matches(before).count(), count, "{before}");
        assert_eq!(before.len(), after.len());
        work = work.replace(before, after);
    }
    for native in [
        ".spawn(",
        " signal(",
        "Signals::new(",
        "match exited(",
        "group_rss(",
        "std::env::var(",
    ] {
        assert!(!work.contains(native), "{native}");
    }
    let out = format!(
        "{prefix}    fn probe({probe}    fn proc_identity({suffix}    fn retire({work}    #[cfg(test)]\n    mod controls {{{tests}"
    );
    assert_eq!(src.len(), out.len());
    out
}

#[test]
fn supervisor_transcript_requires_known_boundaries_and_fixed_offsets() {
    let src = include_str!("../../../../xtask/src/supervise.rs");
    let adapted = adapt(src);
    assert!(syn::parse_file(&adapted).is_ok());
    let offsets = |s: &str| s.match_indices('?').map(|(i, _)| i).collect::<Vec<_>>();
    assert_eq!(offsets(src), offsets(&adapted));
    for needle in [
        "command.spawn()",
        ".spawn()?",
        "signal(row.pid,",
        "match exited(child.id())",
        "group_rss(child.id()",
        "probe(&[\"-axo\"",
    ] {
        assert!(std::panic::catch_unwind(|| adapt(&src.replacen(needle, "changed", 1))).is_err());
    }
}

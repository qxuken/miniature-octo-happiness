//! Replace the Unix supervisor's OS boundaries in the disposable test copy.
//! Use equal-width identifiers even inside expressions with nested probes.
use sha2::{Digest, Sha256};

// The scripted closure runs synchronously in the parent and has no real
// syscalls. Keep the original registration byte-for-byte outside every
// decision span for tests that actually launch a child.
fn registration(src: &str) -> &str {
    let start = src
        .find("unsafe {\n            command.pre_exec(move ||")
        .unwrap();
    let end = start + src[start..].find("\n        let mut child =").unwrap();
    let block = &src[start..end];
    assert_eq!(
        format!("{:x}", Sha256::digest(block)),
        "5fe41f6677ca41b98f5286a4c3094b6365edce03a410773a44c8b681c037bc37",
        "review the native setup and parent-only transcript together"
    );
    block
}

pub(super) fn native_setup(src: &str) -> String {
    let block = registration(src);
    format!("\nfn native_setup(command: &mut Command, file_limit: Option<u64>) {{\n{block}\n}}\n")
}

fn parent_setup(src: &str) -> String {
    let block = registration(src);
    let mut parent = block.to_owned();
    for (original, replacement) in [
        (
            "unsafe {\n            command.pre_exec(move || {",
            "{ setup_call(&mut command,file_limit,move || {",
        ),
        ("libc::setsid()", "tape::setsid()"),
        ("libc::setrlimit(", "tape::setrlimit("),
        ("io::Error::last_os_error()", "tape::error()"),
    ] {
        assert!(replacement.len() <= original.len());
        parent = parent.replace(
            original,
            &format!("{replacement:width$}", width = original.len()),
        );
    }
    assert!(!parent.contains("pre_exec") && !parent.contains("unsafe"));
    src.replacen(block, &parent, 1)
}

pub(super) fn capture(src: &str) -> String {
    // Only fixtures installing a private transcript take the Windows path.
    // Avoid compiling a real spawn in that branch, even for a changed test.
    let mut out = src.to_owned();
    for (input, replacement) in [
        (
            "#[cfg(unix)]\n        let result = {",
            "let result= \n        if !fake()   {",
        ),
        (
            "};\n        #[cfg(not(unix))]\n        let result = {",
            "} \n                         \n        else         {",
        ),
        ("command.spawn()", "command.trial()"),
        (
            "std::time::Instant::now();\n            let status",
            "shot::time()             ;\n            let status",
        ),
    ] {
        assert_eq!(input.len(), replacement.len(), "{input}");
        assert_eq!(out.matches(input).count(), 1, "{input}");
        out = out.replace(input, replacement);
    }
    out
}

#[test]
fn capture_transcript_preserves_all_operand_positions() {
    let src = include_str!("../../../../xtask/src/support.rs");
    let out = capture(src);
    assert!(syn::parse_file(&out).is_ok());
    for token in ["?", "\n", "if let", "child."] {
        assert!(src.match_indices(token).eq(out.match_indices(token)));
    }
    assert!(!out.contains("command.spawn()"));
}

pub(super) fn adapt(src: &str) -> String {
    let (body, tests) = src
        .split_once("    #[cfg(test)]\n    mod controls {")
        .unwrap();
    let mut out = parent_setup(body);
    // The registration test controls OS return values, never receipt of a
    // real signal. The original calls remain lazy for native observations.
    let start = out.find("    fn exited(pid:").unwrap();
    let end = out.find("    // A trusted non-forking OS probe").unwrap();
    let mut calls = out[start..end].to_owned();
    for (raw, adapted, count) in [
        (
            "let rc = unsafe {\n            libc::waitid(\n                libc::P_PID,\n                pid,\n                &mut info,\n                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,\n            )\n        };",
            "let rc = os(|| unsafe {\n            libc::waitid(libc::P_PID, pid, &mut info,\n                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT)\n        });",
            1,
        ),
        (
            "unsafe { libc::kill(pid, sig) } == 0",
            "os(||unsafe{libc::kill(pid,sig)})==0",
            1,
        ),
        ("io::Error::last_os_error()", "actions::error()", 2),
        ("signal_hook::SigId", "actions::Slot", 1),
        ("signal_hook::flag::register(", "actions::register(", 1),
        ("signal_hook::low_level::unregister(", "actions::remove(", 1),
    ] {
        assert_eq!(calls.matches(raw).count(), count, "{raw}");
        assert!(adapted.len() <= raw.len(), "{raw}");
        calls = calls.replace(raw, &format!("{adapted:width$}", width = raw.len()));
    }
    out.replace_range(start..end, &calls);
    for (before, after, count) in [
        ("std::io::stdin()", "input_stream()  ", 1),
        ("std::io::stdout().lock()", "fixture_output()        ", 1),
        (
            "write_response(&run(&request)?)",
            "write_response(&sim(&request)?)",
            1,
        ),
        (
            "write_response(&process_table()?)",
            "write_response(&offline_table()?)",
            1,
        ),
        ("unix::execute(request,", "unix::harness(request,", 1),
        ("child: &mut Child,", "child: &mut dyn C,", 1),
        ("command.spawn()", "command.start()", 1),
        ("self.pipe.read(", "self.pipe.pull(", 1),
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
        (
            "cfg!(target_os = \"macos\")",
            "actions::apple(         )",
            1,
        ),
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
    let mut out = format!(
        "{prefix}    fn probe({probe}    fn proc_identity({suffix}    fn retire({work}    #[cfg(test)]\n    mod controls {{{tests}"
    );
    // Keep the host observer intact. Compile the other parser alongside it
    // with a separate name and no access to a process filesystem.
    if cfg!(target_os = "macos") {
        for (declaration, renamed) in [
            ("fn proc_identity(", "fn proc_identity("),
            ("fn proc_stats(", "fn proc_stats("),
            ("pub(super) fn table()", "pub(super) fn linux()"),
            ("fn group_rss(", "fn linux_rss("),
        ] {
            let from = format!("#[cfg(target_os = \"linux\")]\n    {declaration}");
            assert_eq!(out.matches(&from).count(), 1);
            let width = from.len() - renamed.len() - 5;
            out = out.replace(&from, &format!("{:width$}\n    {renamed}", "#[cfg(test)]"));
        }
        for (from, to) in [
            ("fs::read_dir(\"/proc\")", "proc_rows::entries()"),
            ("File::open(&stat)", "read_stat(&stat)"),
            // Replay the Linux status-file arm only when a per-thread
            // transcript was explicitly installed. Keep the native parser
            // and every expression inside both blocks in their old places.
            (
                "#[cfg(target_os = \"linux\")]\n            {\n                match fs::read_to_string(format!(\"/proc/{pid}/status\"))",
                "if proc_rows::active()     \n            {\n                match proc_rows::status(pid)",
            ),
            (
                "#[cfg(not(target_os = \"linux\"))]\n            {\n                match reply(&[\"-o\"",
                "else                            \n            {\n                match reply(&[\"-o\"",
            ),
        ] {
            assert_eq!(out.matches(from).count(), 1);
            assert!(to.len() <= from.len());
            out = out.replace(from, &format!("{to:width$}", width = from.len()));
        }
    }
    assert_eq!(src.len(), out.len());
    out
}

#[test]
fn supervisor_transcript_requires_known_boundaries_and_fixed_offsets() {
    let src = include_str!("../../../../xtask/src/supervise.rs");
    let adapted = adapt(src);
    assert!(native_setup(src).contains(registration(src)));
    assert!(!adapted.contains("command.pre_exec(move ||"));
    assert!(
        std::panic::catch_unwind(|| adapt(&src.replacen(
            "libc::setsid() < 0",
            "libc::setsid() > 0",
            1
        )))
        .is_err()
    );
    assert!(syn::parse_file(&adapted).is_ok());
    let offsets = |s: &str| s.match_indices('?').map(|(i, _)| i).collect::<Vec<_>>();
    assert_eq!(offsets(src), offsets(&adapted));
    if cfg!(target_os = "macos") {
        let original = "fs::read_to_string(format!(\"/proc/{pid}/status\"))";
        assert!(!adapted.contains(original));
        for token in [
            "Ok(text) => Ok(text",
            "Err(e) if e.kind()",
            "match reply(&[\"-o\"",
        ] {
            let original = token.replace("reply", "probe");
            assert!(
                src.match_indices(&original)
                    .map(|p| p.0)
                    .eq(adapted.match_indices(token).map(|p| p.0))
            );
        }
        assert!(std::panic::catch_unwind(|| adapt(&src.replacen(original, "changed", 1))).is_err());
    }
    for needle in [
        "std::io::stdin()",
        "std::io::stdout().lock()",
        "write_response(&run(&request)?)",
        "write_response(&process_table()?)",
        "command.spawn()",
        "self.pipe.read(",
        ".spawn()?",
        "signal(row.pid,",
        "libc::waitid(",
        "signal_hook::flag::register(",
        "signal_hook::low_level::unregister(",
        "libc::kill(pid, sig)",
        "match exited(child.id())",
        "group_rss(child.id()",
        "probe(&[\"-axo\"",
    ] {
        assert!(std::panic::catch_unwind(|| adapt(&src.replacen(needle, "changed", 1))).is_err());
    }
}

// Advance only the clock read by the wait loop, on the fixture's thread.
// Session creation, polling the worker, requesting stop and joining are real.
pub(super) fn interactive(src: &str) -> String {
    let poll = "!worker.is_finished() && Instant::now() < deadline";
    let scripted = "!worker.is_finished() && close_clock()  < deadline";
    assert_eq!(poll.len(), scripted.len());
    assert_eq!(src.matches(poll).count(), 1);
    src.replace(poll, scripted)
}

#[test]
fn close_clock_keeps_the_worker_checks_and_original_deadline() {
    let src = include_str!("../../../../xtask/src/interactive.rs");
    let adapted = interactive(src);
    assert!(syn::parse_file(&adapted).is_ok());
    for token in [
        "?",
        "if ",
        "while ",
        "!worker.is_finished()",
        " < deadline",
        "Instant::now() + CLOSE_WAIT",
    ] {
        assert!(src.match_indices(token).eq(adapted.match_indices(token)));
    }
    assert!(
        std::panic::catch_unwind(|| interactive(&src.replace(" < deadline", " <= deadline")))
            .is_err()
    );
}

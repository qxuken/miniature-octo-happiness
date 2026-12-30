//! Enable only controller bodies in disposable Unix tests. Public Windows
//! admission, metadata and reparse checks retain their original cfg gates.
//! A scripted receipt can never stand in for native evidence.
const TRACE: &str = "xtask/src/windows_trace.rs";
const FAULTS: &str = "xtask/src/windows_faults.rs";
const PROCESS: &str = "xtask/src/windows_process.rs";
const COMPAT: &str = "xtask/src/windows_compatibility.rs";
const QUOTA: &str = "xtask/src/windows_quota.rs";
const IDENTITY: &str = "tools/quota/windows_identity.rs";
const TOKEN: &str = "tools/resource-envelope/src/quota_token.rs";
const SPACE: &str = "tools/resource-envelope/src/space.rs";
const VOLUME: &str = "xtask/src/windows_volume.rs";

// Suppress whole native-only blocks, retaining their original byte positions.
// The observation pass has already scheduled some probes by byte range.
// Keep those inside a comment so skipped sites never record observations.
fn exclude(out: &mut String, start: &str, end: &str) {
    assert_eq!(out.matches(start).count(), 1, "{start}");
    let a = out.find(start).unwrap();
    let b = if end.is_empty() {
        out.len()
    } else {
        a + out[a..].find(end).unwrap()
    };
    assert!(!out[a..b].contains("*/") && !out[a..b].contains("/*"));
    out.replace_range(a..a + 2, "/*");
    out.replace_range(b - 2..b, "*/");
}

// Substitute a single OS input, retaining the original enclosing expression.
fn input(out: &mut String, start: &str, end: &str, replacement: &str) {
    assert_eq!(out.matches(start).count(), 1, "{start}");
    let a = out.find(start).unwrap();
    let b = a + out[a..].find(end).unwrap();
    assert!(replacement.len() <= b - a && !out[a..b].contains('?'));
    out.replace_range(a..b, &format!("{replacement:width$}", width = b - a));
}

pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
    if !cfg!(unix) {
        return None;
    }
    let (gates, calls): (&[&str], &[(&str, &str, usize)]) = match file {
        IDENTITY => (&[], &[("io::Error::last_os_error()", "open_error()", 2)]),
        TOKEN => (
            &[],
            &[
                ("let mut user =", "let user =", 1),
                ("io::Error::last_os_error()", "denied()", 1),
            ],
        ),
        SPACE => (
            &[],
            &[
                (
                    "#[cfg(windows)]\n#[path = \"quota_token.rs\"]",
                    "#[cfg(test)]   \n#[path = \"quota_token.rs\"]",
                    1,
                ),
                (
                    "#[cfg(unix)]\n    assert!(matches!(",
                    "if host_os(){   assert!(matches!(",
                    1,
                ),
                (
                    "#[cfg(windows)]\n    assert!(matches!(kind.as_str()",
                    "} else {            assert!(matches!(kind.as_str()",
                    1,
                ),
                (
                    "#[cfg(windows)]\n    if kind == \"ntfs-quota\"",
                    "}                   if kind == \"ntfs-quota\"",
                    1,
                ),
            ],
        ),
        "xtask/src/main.rs" => (
            &[
                "mod windows_compatibility;",
                "mod windows_process;",
                "mod windows_quota;",
                "mod windows_volume;",
            ],
            &[],
        ),
        COMPAT => (
            &[],
            &[
                ("std::env::current_exe()", "offline::runner(run)", 1),
                ("trace_process::write_proof(", "offline::save(", 1),
                ("trace_process::run_stoppable(", "offline::server(", 1),
                ("trace_process::run(", "offline::invoke(", 1),
                ("scope.spawn(|| {", "scope.named(|| {", 1),
                ("AtomicBool::new(false)", "offline::stop(false)", 1),
                (
                    "ready_line(&invocation.stdout)",
                    "count_line(&invocation.stdout)",
                    1,
                ),
            ],
        ),
        PROCESS => (
            &[],
            &[
                (
                    "use crate::trace_process::{Report, Request};",
                    "use crate::trace_process::Request;",
                    1,
                ),
                ("process::{Child, Command, Stdio},", "", 1),
                ("    ptr,", "", 1),
                ("thread::spawn(move ||", "reader::spawn(move ||", 1),
                ("thread::JoinHandle", "reader::JoinHandle", 1),
                ("if Instant::now() < end", "if reader::time() < end", 1),
                ("&& Instant::now() < end", "&& reader::time() < end", 1),
            ],
        ),
        VOLUME => (
            &[],
            &[
                (
                    "use crate::{support::path, trace_process::call};",
                    "use crate::support::path;",
                    1,
                ),
                ("ffi::{OsStr, OsString},", "ffi::OsString,", 1),
                ("ptr::{null, null_mut},", "", 1),
                (
                    "fn physical_disk(handle: HANDLE)",
                    "fn physical_disk(handle: &Disk)",
                    1,
                ),
                (
                    r#"PathBuf::from(format!("{letter}:\\"))"#,
                    r#"output.join("drive")"#,
                    1,
                ),
            ],
        ),
        QUOTA => (
            &[],
            &[
                ("ptr::{null, null_mut},", "", 1),
                (
                    "trace_process::{admission, call, write_proof},",
                    "trace_process::admission,",
                    1,
                ),
                ("file.write(&block[..count])", "feed(&mut file,count)", 1),
                ("root.to_str().context(", "alias(root).context(", 1),
                ("std::env::current_exe()", "runner(run)", 1),
                (
                    r#"println!("{}", output.join("evidence.json").display());"#,
                    "",
                    1,
                ),
            ],
        ),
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
                (r#"println!("{summary}");"#, "offline::end(summary);", 1),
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
    let mut out = if file == SPACE {
        super::resource_inputs::monitored(file, src).unwrap()
    } else {
        src.to_owned()
    };
    match file {
        // The SID reader also compiles in the compound fixture. Remove
        // every FFI operation, including handle construction and copying.
        // Keep the original return paths and both length comparisons.
        IDENTITY => {
            input(
                &mut out,
                "use std::{",
                "pub(crate) fn process_token",
                "use std::io; ",
            );
            input(&mut out, "let mut handle =", "if unsafe", "");
            input(
                &mut out,
                "unsafe { OpenProcessToken(",
                " == 0",
                "open_token(access)",
            );
            input(
                &mut out,
                "Ok(unsafe { OwnedHandle::",
                "\n}",
                "Ok(OwnedHandle(access))",
            );
            input(&mut out, "let mut storage =", "let mut sid", "");
            input(
                &mut out,
                "// SAFETY: the aligned",
                "if GetTokenInformation",
                "{ ",
            );
            input(
                &mut out,
                "GetTokenInformation(",
                " == 0",
                "query_token(token)",
            );
            input(
                &mut out,
                "let user = (*storage",
                "if length == ",
                "let length = sid_length(); ",
            );
            input(
                &mut out,
                "std::ptr::copy_nonoverlapping(",
                ";",
                "copy_sid(&mut sid, length)",
            );
        }
        TOKEN => {
            input(
                &mut out,
                "use std::{",
                "pub(super) fn set_copy_owner",
                "use std::io; ",
            );
            input(&mut out, "let owner = TOKEN_OWNER", "if unsafe", "");
            input(
                &mut out,
                "unsafe {\n        SetTokenInformation(",
                " == 0",
                "assign(user)",
            );
        }
        COMPAT => exclude(&mut out, "#[cfg(test)]\nmod tests {", ""),
        QUOTA => {
            exclude(&mut out, "os::windows::", "path::{Path,");
            exclude(&mut out, "use windows_sys::", "const MIB");
            // Keep the query, short circuit and error handling in verify.
            // The fixture owns plain values, with no native token or pointer.
            exclude(
                &mut out,
                "    pub(crate) fn local_service(",
                "    pub(crate) fn current_user(",
            );
            exclude(
                &mut out,
                "    fn resolve(mut sid:",
                "    pub(crate) fn verify(",
            );
            input(
                &mut out,
                "let name: Vec<u16> = file.",
                "if result != 0",
                "let (result, owner) = offline::query(file); ",
            );
            input(
                &mut out,
                "let matches = unsafe {",
                "let matches =\n",
                "let matches = { ",
            );
            input(
                &mut out,
                "EqualSid(owner, self.sid.",
                " != 0;",
                "owner.compare(&self.sid)",
            );
            input(
                &mut out,
                "LocalFree(descriptor);",
                "matches\n        };",
                "",
            );
        }
        VOLUME => {
            exclude(&mut out, "os::windows::", "path::{Path,");
            exclude(&mut out, "use windows_sys::", "pub const CLUSTER");
            exclude(&mut out, "fn wide(", "fn status(");
            exclude(&mut out, "fn query_space(", "pub fn space(");
            exclude(&mut out, "fn drives(", "fn disk_number(");
            input(
                &mut out,
                "unsafe { GetVirtualDiskPhysicalPath(",
                ",\n        \"locate attached VHD\"",
                "disk_path(handle, &mut name, &mut bytes)",
            );
            input(
                &mut out,
                "let store = VIRTUAL_STORAGE_TYPE {",
                "status(\n        unsafe {\n            CreateVirtualDisk(",
                "let handle = offline::create(image, bytes); ",
            );
            input(
                &mut out,
                "unsafe {\n            CreateVirtualDisk(",
                ",\n        \"create private fixed VHD\"",
                "u32::from(handle.is_err())",
            );
            input(
                &mut out,
                "Ok(unsafe { OwnedHandle::from_raw_handle(handle) })",
                "\n}",
                "handle",
            );
            exclude(&mut out, "pub fn system_command(", "pub fn with_volume(");
            input(
                &mut out,
                "unsafe {\n                AttachVirtualDisk(",
                ",\n            \"attach private VHD\"",
                "attach(handle)",
            );
            input(
                &mut out,
                "unsafe {\n                DetachVirtualDisk(",
                ",\n            \"detach private VHD\"",
                "detach_disk(handle.as_ref())",
            );
            input(
                &mut out,
                "unsafe {\n            GetDiskFreeSpaceW(",
                ";\n        ensure!(",
                "geometry(&mut sectors,&mut sector_bytes)",
            );
        }
        PROCESS => {
            exclude(&mut out, "os::windows::", "path::Path,");
            exclude(&mut out, "\nuse windows_sys::", "pub(crate) const JOB");
            exclude(&mut out, "struct Handle(", "struct Job(");
            // Keep the acquisition, primary-thread search and accounting
            // decisions. Only feed them inert, bounded replies.
            input(
                &mut out,
                "unsafe {\n            CreateJobObjectW(",
                ")?);",
                "child, \"job\"",
            );
            input(
                &mut out,
                "let mut limits = JOBOBJECT_",
                "// SAFETY: take an owned",
                "ensure!(child.mode != \"assign\", \"assignment refused\");",
            );
            input(
                &mut out,
                "unsafe { CreateToolhelp32Snapshot(",
                ")?;",
                "child, \"snapshot\"",
            );
            input(
                &mut out,
                "unsafe { Thread32First(",
                ";",
                "snapshot.next(&mut entry)",
            );
            input(
                &mut out,
                "unsafe { Thread32Next(",
                ";",
                "snapshot.next(&mut entry)",
            );
            input(
                &mut out,
                "unsafe { GetLastError()",
                ",\n            \"incomplete",
                "snapshot.complete()",
            );
            input(&mut out, "unsafe { OpenThread(", ")?;", "child, \"thread\"");
            input(
                &mut out,
                "unsafe { ResumeThread(",
                ",\n            \"cannot resume",
                "primary.resume(found[0]) == 1",
            );
            input(
                &mut out,
                "unsafe { TerminateJobObject(self.0.0,",
                ",\n            \"terminate job:",
                "self.0.terminate()",
            );
            input(
                &mut out,
                "let end = Instant::now() + Duration::from_secs(5);\n        loop {\n            let mut info",
                "if info.ActiveProcesses",
                "let end = 2; loop { let info = self.0.query(); ",
            );
            input(
                &mut out,
                "Instant::now() < end, \"job children",
                " < end",
                "self.0.time()",
            );
            input(
                &mut out,
                "thread::sleep(Duration::from_millis(10));\n        }\n    }\n}\nimpl Drop for Job",
                ";\n        }\n    }",
                "self.0.tick()",
            );
            exclude(&mut out, "impl Drop for Job", "fn drain(");
            exclude(
                &mut out,
                "    use windows_sys::Win32::",
                "    volume(directory.parent()",
            );
            input(
                &mut out,
                "let mut name: Vec<u16> = directory.",
                ";\n    let result = if created",
                "let created=std::fs::create_dir(directory).is_ok() as i32",
            );
            exclude(
                &mut out,
                "// SAFETY: descriptor is the unique",
                "    result\n}",
            );
            input(
                &mut out,
                "let name: Vec<u16> = directory.",
                "let root_name = String::from_utf16",
                "let (root,filesystem,serial,flags,process,native)=offline::metadata(directory); ",
            );
            input(
                &mut out,
                "unsafe { GetDriveTypeW(",
                ";\n    ensure!(",
                "offline::drive(directory)",
            );
            exclude(&mut out, "#[cfg(test)]\nmod tests {", "");
            input(
                &mut out,
                "Command::new(&request.argv[0])",
                ".context(\"spawn suspended",
                "launch(request)",
            );
            input(
                &mut out,
                "let (mut created,",
                "report.creation_time_100ns =",
                "let created=child.created();\n",
            );
        }
        _ => {}
    }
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
    if matches!(file, IDENTITY | TOKEN) {
        for forbidden in [
            "unsafe",
            "windows_sys",
            "ptr::",
            "as_ptr",
            "as_mut_ptr",
            "raw_handle",
        ] {
            assert!(!out.contains(forbidden), "{file} {forbidden}");
        }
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

#[cfg(unix)]
#[test]
fn platform_transcripts_are_inert_and_keep_original_try_sites() {
    use quote::ToTokens;
    for (file, source, boundary) in [
        (
            COMPAT,
            include_str!("../../../../xtask/src/windows_compatibility.rs"),
            "trace_process::run_stoppable(",
        ),
        (
            PROCESS,
            include_str!("../../../../xtask/src/windows_process.rs"),
            "Command::new(&request.argv[0])",
        ),
        (
            VOLUME,
            include_str!("../../../../xtask/src/windows_volume.rs"),
            "AttachVirtualDisk(",
        ),
        (
            QUOTA,
            include_str!("../../../../xtask/src/windows_quota.rs"),
            "file.write(&block[..count])",
        ),
    ] {
        let adapted = adapt(file, source).unwrap();
        let text = syn::parse_file(&adapted)
            .unwrap()
            .into_token_stream()
            .to_string();
        for forbidden in [
            "windows_sys",
            "unsafe {",
            "Command :: new",
            "trace_process :: run",
            "trace_process :: call",
            "trace_process :: write_proof",
        ] {
            assert!(!text.contains(forbidden), "{file}: {forbidden}");
        }
        for (i, _) in adapted.match_indices('?') {
            assert_eq!(source.as_bytes()[i], b'?');
        }
        if file == COMPAT {
            assert_eq!(adapted.matches("scope.named(|| {").count(), 1);
            assert!(adapted.contains("scope.spawn(|| a.capture("));
            let stale = source.replacen("scope.spawn(|| {", "changed", 1);
            assert!(std::panic::catch_unwind(|| adapt(file, &stale)).is_err());
        }
        let stale = source.replacen(boundary, "changed", 1);
        assert!(std::panic::catch_unwind(|| adapt(file, &stale)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn reader_inputs_only_change_thread_and_deadline_boundaries() {
    let source = include_str!("../../../../xtask/src/windows_process.rs");
    let adapted = adapt(PROCESS, source).unwrap();
    let start = source.find("fn drain(").unwrap();
    let end = source.find("pub fn run(").unwrap();
    let drain = &adapted[start..end];
    assert_eq!(drain.replace("reader::", "thread::"), source[start..end]);
    assert_eq!(adapted.matches("reader::time()").count(), 2);
    for token in [
        "thread::spawn(move ||",
        "thread::JoinHandle",
        "if Instant::now() < end",
        "&& Instant::now() < end",
    ] {
        let stale = source.replacen(token, "changed", 1);
        assert!(std::panic::catch_unwind(|| adapt(PROCESS, &stale)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn job_inputs_keep_the_thread_search_and_retirement_checks() {
    let source = include_str!("../../../../xtask/src/windows_process.rs");
    let out = adapt(PROCESS, source).unwrap();
    for check in [
        "while valid != 0",
        "if entry.th32OwnerProcessID == child.id()",
        "found.push(entry.th32ThreadID)",
        "if info.ActiveProcesses == 0",
    ] {
        let index = source.find(check).unwrap();
        assert!(out[index..].starts_with(check));
    }
    for token in [
        "CreateJobObjectW(",
        "CreateToolhelp32Snapshot(",
        "Thread32First(",
        "Thread32Next(",
        "OpenThread(",
        "ResumeThread(",
    ] {
        let stale = source.replacen(token, "changed(", 1);
        assert!(std::panic::catch_unwind(|| adapt(PROCESS, &stale)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn quota_lookup_keeps_identity_checks_and_token_error_positions() {
    let source = include_str!("../../../../xtask/src/windows_quota.rs");
    let out = adapt(QUOTA, source).unwrap();
    for token in [
        "token_user(",
        "if result != 0",
        "!owner.is_null()",
        " != 0;",
    ] {
        assert!(out.match_indices(token).eq(source.match_indices(token)));
    }
    assert!(out.contains("offline::query(file)"));
    for boundary in [
        "EqualSid(owner,",
        "LocalFree(descriptor);",
        "let name: Vec<u16> = file.",
    ] {
        let stale = source.replacen(boundary, "changed", 1);
        assert!(std::panic::catch_unwind(|| adapt(QUOTA, &stale)).is_err());
    }
}

// A second scripted input for the macOS maintenance transcript. Keep
// the native quota provider, account tools and volume entry points gated.
// Only the existing controller sees an inert per-owner space allowance.
pub(super) fn quota_transcript(src: &str) -> String {
    let (head, rest) = src.split_once("    fn qualify(").unwrap();
    let (controller, tail) = rest.split_once("    pub fn run(run:").unwrap();
    let mut body = controller.to_owned();
    for (old, new, count) in [
        (
            "#[cfg(windows)]\n            let after_reopen = {",
            "let after_reopen = if nt_mode(){",
            1,
        ),
        (
            "};\n            #[cfg(target_os = \"macos\")]\n            let after_reopen = {",
            "} else {",
            1,
        ),
        (
            "#[cfg(target_os = \"macos\")]\n        let quota_active = false;",
            "#[cfg(any())] let quota_active = false;",
            1,
        ),
        ("#[cfg(windows)]", "#[cfg(test)]", 7),
        ("fixture.owner_quota", "owner_mode()", 1),
        ("OwnerQuota::", "QuotaInput::", 2),
    ] {
        assert_eq!(body.matches(old).count(), count, "{old}");
        assert!(new.len() <= old.len());
        body = body.replace(old, &format!("{new:width$}", width = old.len()));
    }
    let mut out = format!("{head}    fn qualify({body}    pub fn run(run:{tail}");
    // Compile only the owner controller methods exercised with inert
    // arguments. Its OS tools, owner setup and real write probe stay out.
    exclude(&mut out, "        const RAISED: u64 =", "        fn quota(");
    exclude(&mut out, "        fn create_probe(", "        fn free(");
    exclude(
        &mut out,
        "        fn raise(",
        "    }\n\n    pub fn bounded_fill(",
    );
    for (old, new) in [
        (
            "#[cfg(windows)]\n    struct OwnerQuota",
            "#[cfg(test)]   \n    struct OwnerQuota",
        ),
        (
            "#[cfg(windows)]\n    impl OwnerQuota",
            "#[cfg(test)]   \n    impl OwnerQuota",
        ),
        ("owner: windows_quota::Owner,", "owner: ntfs_reply::Owner,"),
        (
            "windows_volume::physical_space(data, Capacity::Maintenance)",
            "ntfs_reply::physical_space(data)",
        ),
        (
            "windows_quota::exhaust(&probe, oracle::MIB)",
            "ntfs_reply::exhaust(&probe, oracle::MIB)",
        ),
        (
            "crate::windows_process::volume(&output)",
            "ntfs_reply::host_volume(&output)",
        ),
        ("windows_volume::with_volume(", "ntfs_reply::with_volume("),
    ] {
        assert_eq!(out.matches(old).count(), 1, "{old}");
        assert!(new.len() <= old.len());
        out = out.replace(old, &format!("{new:width$}", width = old.len()));
    }
    for (start, end, after) in [
        (
            "#[cfg(windows)]\n            {\n                proof[\"host_volume\"]",
            "{\n                proof",
            "if plain() ",
        ),
        (
            "#[cfg(target_os = \"macos\")]\n            {\n                proof[\"host_volume\"]",
            "{\n                proof",
            "else ",
        ),
        (
            "#[cfg(windows)]\n            ntfs_reply::with_volume(",
            "ntfs_reply::with_volume(",
            "if plain() { ",
        ),
        (
            "#[cfg(target_os = \"macos\")]\n            offline_disk::with_volume(",
            "offline_disk::with_volume(",
            "} else { ",
        ),
        (
            ";\n            ensure!(\n                sha(&binary)",
            "ensure!(",
            ";} ",
        ),
    ] {
        input(&mut out, start, end, after);
    }
    // Exercise the alternative, file-truncation based headroom path
    // in a private directory. No device or owner APIs are enabled.
    for (start, end, after) in [
        (
            "#[cfg(target_os = \"macos\")]\n        {\n            let mut file = OpenOptions::new()",
            "{\n            let mut file",
            "if !ntfs(data) ",
        ),
        (
            "#[cfg(windows)]\n        {\n            let file = OpenOptions::new().write(true).open(ballast)",
            "{\n            let file",
            "if ntfs(data) ",
        ),
        (
            "#[cfg(target_os = \"macos\")]\n        fs::remove_file(reserve)",
            "fs::remove_file",
            "else { ",
        ),
        (
            ";\n        let available = fixture_fs(data)",
            "let available",
            ";} ",
        ),
        (
            "#[cfg(windows)]\n        ensure!(\n            available == HEADROOM,",
            "ensure!(",
            "if ntfs(data){ ",
        ),
        (
            "#[cfg(target_os = \"macos\")]\n        ensure!(\n            available.saturating_sub",
            "ensure!(",
            "} else { ",
        ),
        (
            "\n        Ok((filled, saturated, available))",
            "Ok((filled",
            "} ",
        ),
    ] {
        input(&mut out, start, end, after);
    }
    for (old, new, count) in [
        ("PROFILE.replaces_source(", "style().replaces_source(", 2),
        ("profile: PROFILE,", "profile: style(),", 1),
        ("match PROFILE {", "match style() {", 1),
        (
            "#[cfg(windows)]\n        let scope = if opts.owner_quota {",
            "#[cfg(test)]   \n        let scope = if owner_mode()    {",
            1,
        ),
    ] {
        assert_eq!(out.matches(old).count(), count, "{old}");
        assert!(new.len() <= old.len());
        out = out.replace(old, &format!("{new:width$}", width = old.len()));
    }
    assert_eq!(out.len(), src.len());
    assert!(out.match_indices('?').eq(src.match_indices('?')));
    out
}

#[test]
fn simulated_allowance_only_enters_the_maintenance_controller() {
    let original = include_str!("../../../../xtask/src/maintenance_space.rs");
    let src = super::maintenance_transcript(original);
    let out = quota_transcript(&src);
    assert!(syn::parse_file(&out).is_ok());
    let compiled = quote::ToTokens::to_token_stream(&syn::parse_file(&out).unwrap()).to_string();
    for native in [
        "windows_volume :: with_volume",
        "windows_process :: volume",
        "windows_quota :: exhaust",
        "windows_volume :: system_command",
        "windows_volume :: physical_space",
    ] {
        assert!(!compiled.contains(native), "{native}");
    }
    assert!(out.contains("ntfs_reply::with_volume("));
    assert!(out.contains("ntfs_reply::host_volume("));
    assert!(out.contains("QuotaInput::setup("));
    assert_eq!(out.matches("ntfs(data)").count(), 3);
    for name in [
        "fixture.owner_quota",
        "windows_volume::physical_space(",
        "windows_quota::exhaust(&probe, oracle::MIB)",
        "crate::windows_process::volume(",
        "windows_volume::with_volume(",
        "OwnerQuota::setup(",
        "PROFILE.replaces_source(",
    ] {
        let drift = src.replacen(name, "changed", 1);
        assert!(std::panic::catch_unwind(|| quota_transcript(&drift)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn identity_adapters_preserve_branches_without_native_handles_or_raw_memory() {
    use quote::ToTokens;
    for (file, src, boundary) in [
        (
            IDENTITY,
            include_str!("../../../../tools/quota/windows_identity.rs"),
            "GetTokenInformation(",
        ),
        (
            TOKEN,
            include_str!("../../../../tools/resource-envelope/src/quota_token.rs"),
            "SetTokenInformation(",
        ),
        (
            SPACE,
            include_str!("../../../../tools/resource-envelope/src/space.rs"),
            "if kind == \"ntfs-quota\"",
        ),
    ] {
        let out = adapt(file, src).unwrap();
        for needle in [
            "?",
            "if length",
            "length == 0",
            "length > size_of_val",
            "if kind",
            "if mode",
            " == 0",
        ] {
            assert!(
                src.match_indices(needle).eq(out.match_indices(needle)),
                "{file} {needle}"
            );
        }
        let code = syn::parse_file(&out)
            .unwrap()
            .into_token_stream()
            .to_string();
        for forbidden in [
            "unsafe",
            "windows_sys",
            "ptr ::",
            "as_ptr",
            "as_mut_ptr",
            "raw_handle",
        ] {
            assert!(!code.contains(forbidden), "{file} {forbidden}");
        }
        let stale = src.replace(boundary, "other");
        assert!(std::panic::catch_unwind(|| adapt(file, &stale)).is_err());
    }
}

//! Test-only Linux transcripts. Keep the original branch, call-site and `?` byte
//! positions for the inventory. Only the disposable instrumented copy is edited.
pub(super) fn adapt(file: &str, src: &str) -> String {
    let mut out = src.to_owned();
    let mut patch = |start: &str, end: &str, replacements: &[(&str, &str, usize)]| {
        let a = src.find(start).unwrap();
        let b = a + src[a..].find(end).unwrap();
        let mut body = out[a..b].to_owned();
        for &(before, after, count) in replacements {
            assert_eq!(body.matches(before).count(), count, "{file}: {before}");
            assert!(after.len() <= before.len(), "{file}: {after}");
            body = body.replace(before, &format!("{after:width$}", width = before.len()));
        }
        out.replace_range(a..b, &body);
    };
    match file {
        "xtask/src/quota_guest.rs" => patch(
            "fn inode_ballast(",
            "#[cfg(test)]",
            &[
                (
                    r#"fs::read_to_string("/proc/self/status")"#,
                    "status(&opts.directory)",
                    1,
                ),
                (".uid()", ".who()", 8),
                ("statvfs(data)", "stats(data)", 7),
                ("output(&", "create(&", 9),
                ("fill(&mut file,", "feed(&mut file,", 2),
                ("space(data)", "avail(data)", 2),
                ("println!(\"{row}\")", "capture(row)", 1),
            ],
        ),
        "xtask/src/quota_host.rs" => {
            // Guest selection sees only an ordered table of synthetic replies.
            // Preserve the loop, lookup status check and vacancy decision.
            patch(
                "fn guest_uid()",
                "fn drop_privileges(",
                &[
                    (
                        "let mut pwd = std::mem::MaybeUninit::<libc::passwd>::uninit();",
                        "",
                        1,
                    ),
                    ("let mut bytes = [0u8; 65536];", "", 1),
                    ("let mut result = std::ptr::null_mut();", "", 1),
                    (
                        "// SAFETY: getpwuid_r initializes the bounded writable buffers/result.",
                        "",
                        1,
                    ),
                    ("let status = unsafe {", "let(status,result)={", 1),
                    ("libc::getpwuid_r(", "accounts::query(", 1),
                    ("pwd.as_mut_ptr(),", "", 1),
                    ("bytes.as_mut_ptr().cast(),", "", 1),
                    ("bytes.len(),", "", 1),
                    ("&mut result,", "", 1),
                ],
            );
            patch(
                "impl Calls<",
                "fn mount_state(",
                &[("supervise::run(&Request", "simulated::run(&Request", 1)],
            );
            patch(
                "pub fn run(",
                "fn finish_qualification(",
                &[
                    ("command_context(", "fixture_context(", 1),
                    ("source_binding(", "fixture_source(", 1),
                    ("Scratch::create()", "trial(&run.root)", 1),
                    ("guest_uid()", "uid(&run)", 1),
                    ("private_directory(", "fixture_directory(", 3),
                    ("std::env::current_exe()", "fixture_task(&run.root)", 1),
                ],
            );
            patch(
                "fn finish_qualification(",
                "fn json_rows(",
                &[("campaign.cancelled()", "stopped(&campaign)", 1)],
            );
            patch(
                "pub fn enospc_worker(",
                "#[cfg(test)]",
                &[
                    (r#"Path::new("/faults")"#, r#"&run.root.join("v")"#, 1),
                    (
                        "crate::quota_guest::space(volume)",
                        "fixture_capacity(volume)",
                        1,
                    ),
                    ("guest_uid()", "uid(run)", 1),
                    ("private_directory(", "fixture_directory(", 2),
                    ("std::env::current_exe()", "fixture_task(&run.root)", 1),
                ],
            );
        }
        "xtask/src/quota_writeback.rs" => patch(
            "impl Mapping {",
            "fn mount(",
            &[
                (
                    "fs::symlink_metadata(loop_device)",
                    "loop_meta(scratch,loop_device)",
                    1,
                ),
                (
                    "fs::symlink_metadata(&self.node)",
                    "node_meta(&self.node)",
                    1,
                ),
            ],
        ),
        _ => panic!("unexpected quota module {file}"),
    }
    assert_eq!(out.len(), src.len());
    out
}

#[test]
fn quota_replay_substitutes_bounded_inputs_at_stable_offsets() {
    for (file, src) in [
        (
            "xtask/src/quota_guest.rs",
            include_str!("../../../../xtask/src/quota_guest.rs"),
        ),
        (
            "xtask/src/quota_host.rs",
            include_str!("../../../../xtask/src/quota_host.rs"),
        ),
        (
            "xtask/src/quota_writeback.rs",
            include_str!("../../../../xtask/src/quota_writeback.rs"),
        ),
    ] {
        let out = adapt(file, src);
        for token in ["?", "if ", "ensure!(", "for ", "\n"] {
            assert!(
                src.match_indices(token).eq(out.match_indices(token)),
                "{file} token {token}"
            );
        }
        if file.ends_with("quota_writeback.rs") {
            assert!(out.contains("loop_meta(scratch,loop_device)"));
            assert!(out.contains("node_meta(&self.node)"));
            assert_eq!(out.matches(".is_block_device()").count(), 2);
            continue;
        }
        let run = out
            .split_once("pub fn run(")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        if file.ends_with("quota_host.rs") {
            let selection = out
                .split_once("fn guest_uid()")
                .unwrap()
                .1
                .split_once("fn drop_privileges(")
                .unwrap()
                .0;
            assert!(!selection.contains("unsafe") && !selection.contains("libc::"));
            assert!(selection.contains("accounts::query("));
            assert!(out.contains("stopped(&campaign)"));
            assert!(
                !out.split_once("fn finish_qualification(")
                    .unwrap()
                    .1
                    .split_once("fn json_rows(")
                    .unwrap()
                    .0
                    .contains("campaign.cancelled()")
            );
            assert!(out.contains("simulated::run(&Request"));
            assert!(!out.contains("supervise::run(&Request"));
            assert!(!run.contains("private_directory("));
            assert!(!run.contains("Scratch::create()"));
            let worker = out
                .split_once("pub fn enospc_worker(")
                .unwrap()
                .1
                .split_once("#[cfg(test)]")
                .unwrap()
                .0;
            assert!(!worker.contains("private_directory("));
            assert!(!worker.contains(r#"Path::new("/faults")"#));
            assert!(!worker.contains("crate::quota_guest::space("));
        } else {
            assert!(!run.contains("fill(&mut"));
            assert!(!run.contains("statvfs("));
        }
    }
}

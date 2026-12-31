#[cfg(all(test, target_os = "linux"))]
mod accounts {
    use super::*;
    use std::cell::{Cell, RefCell};
    thread_local! {
        static REPLY: Cell<Option<(u32, i32)>> = const { Cell::new(None) };
        static LOOKUPS:RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };

    }
    pub(super) struct Slot(bool);
    impl Slot {
        pub(super) fn is_null(&self) -> bool {
            self.0
        }
    }
    pub(super) fn query(uid: u32) -> (i32, Slot) {
        let (stop, status) = REPLY.get().expect("guest lookup outside transcript");
        LOOKUPS.with_borrow_mut(|seen| seen.push(uid));
        if uid == stop {
            (status, Slot(true))
        } else {
            (0, Slot(false))
        }
    }
    pub(super) fn select(stop: u32, status: i32) -> (Result<u32>, Vec<u32>) {
        assert!(REPLY.replace(Some((stop, status))).is_none());
        let result = guest_uid();
        REPLY.take();
        (result, LOOKUPS.take())
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests_local {
    use super::*;
    use crate::support::Scratch as Temp;

    pub(super) const SOURCE: &str = "0123456789abcdef0123456789abcdef01234567";
    const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn offline_guest_selection_stops_at_first_free_record_or_lookup_failure() {
        // Check the whole observed sequence after selection. A lookup returns
        // the same row even if a prior UID was omitted.
        for first in [60000, 60002, 64999] {
            let (chosen, seen) = accounts::select(first, 0);
            assert_eq!(chosen.ok(), Some(first));
            assert!((60000..=first).eq(seen));
        }
        let (failed, seen) = accounts::select(60001, 5);
        assert_eq!(
            failed.err().map(|e| e.to_string()).as_deref(),
            Some("numeric guest account lookup failed: 5")
        );
        assert_eq!(seen, [60000, 60001]);
        let (exhausted, seen) = accounts::select(65000, 0);
        assert_eq!(
            exhausted.err().map(|e| e.to_string()).as_deref(),
            Some("no unused private numeric UID")
        );
        assert!((60000..65000).eq(seen));
    }

    #[test]
    fn backing_identity_survives_path_reuse_only_for_the_original_inode() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-replaced")?;
        let s = scratch(tmp.path())?;
        fs::rename(&s.image, s.directory.join("reserved"))?;
        fs::write(&s.image, b"changed")?;
        let result = s.ownership();
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("quota backing image identity changed")
        );
        Ok(())
    }

    #[test]
    fn both_source_hashes_are_required_even_if_the_first_matches() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-tree")?;
        let hashes = BTreeMap::from([("a".into(), HASH.into()), ("b".into(), HASH.into())]);
        fs::write(tmp.path().join("a"), b"abc")?;
        fs::write(tmp.path().join("b"), b"changed")?;
        let result = compare_tree(tmp.path(), &hashes);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("source differs from requested commit: b")
        );
        fs::write(tmp.path().join("b"), b"abc")?;
        assert!(compare_tree(tmp.path(), &hashes).is_ok());
        Ok(())
    }

    #[test]
    fn basic_inventory_requires_both_setquota_and_mount() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-missing-mount")?;
        let root = tmp.path();
        let run = context(root);
        let c = Campaign::detached(&run, &root.join("receipt"), "offline tools")?;
        let opts = Options {
            fixture: root.join("fixture"),
            source: SOURCE.to_owned(),
            output: root.join("output"),
            probe_only: false,
            maintenance: false,
            inode_quota: false,
            inode_enospc: false,
            namespace_enospc: false,
            writeback: false,
            copy_barrier: None,
        };
        for name in HOST_TOOLS {
            script(&root.join(name), "exit 99")?;
        }
        let tools = support_tools(&c, &opts);
        assert!(tools.is_ok());
        assert_eq!(tools?.get("setquota"), Some(&root.join("setquota")));
        fs::remove_file(root.join("mount"))?;
        let result = support_tools(&c, &opts);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("missing quota tool: mount")
        );

        Ok(())
    }

    pub(super) fn context(root: &Path) -> Run {
        let mut run = Run::new(root.to_owned());
        run.env = BTreeMap::from([(path("PATH"), path(root)), (path("HERE"), path(root))]);
        run
    }
    fn script(file: &Path, body: &str) -> Result<()> {
        fs::write(file, format!("#!/bin/sh\nset -eu\n{body}\n"))?;
        fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
        Ok(())
    }

    #[test]
    fn qualification_needs_a_full_lowercase_source_and_matching_regular_files() -> Result<()> {
        for (name, valid) in [
            (SOURCE.to_owned(), true),
            ("0".repeat(40), true),
            ("f".repeat(40), true),
            ("F".repeat(40), false),
            ("g".repeat(40), false),
            ("1".repeat(39), false),
            ("a".repeat(41), false),
        ] {
            assert_eq!(valid_source(&name), valid);
        }
        let tmp = Temp::new(&std::env::temp_dir(), "quota-tree")?;
        let root = tmp.path();
        fs::write(root.join("a"), b"abc")?;
        fs::write(root.join("b"), b"abc")?;
        let pins = BTreeMap::from([("a".to_owned(), HASH.into()), ("b".to_owned(), HASH.into())]);
        assert!(compare_tree(root, &pins).is_ok());
        fs::write(root.join("b"), b"ABC")?;
        assert_eq!(
            compare_tree(root, &pins).unwrap_err().to_string(),
            "source differs from requested commit: b"
        );
        fs::remove_file(root.join("b"))?;
        std::os::unix::fs::symlink("a", root.join("b"))?;
        assert_eq!(
            compare_tree(root, &pins).unwrap_err().to_string(),
            "source differs from requested commit: b"
        );
        assert_eq!(
            bounded_executable(Path::new("relative"), 3)
                .unwrap_err()
                .to_string(),
            "absolute executable path required"
        );
        assert!(bounded_executable(&root.join("a"), 3).is_ok());
        assert!(bounded_executable(&root.join("a"), 2).is_err());
        Ok(())
    }

    #[test]
    fn archive_binding_attests_the_declared_object_and_the_extracted_bytes() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-source")?;
        let root = tmp.path();
        let mut run = context(root);
        run.env.insert("REV".into(), SOURCE.into());
        script(
            &root.join("git"),
            r#"case "$5" in
rev-parse) test "$6" = --verify;test "$7" = --end-of-options;test "$8" = "$REV^{commit}";echo "$REV" ;;
ls-tree) test "$6" = -r;test "$7" = "$REV";printf '100644 blob abc\ta\n100755 blob def\tb\n' ;;
archive) test "$6" = --format=tar;test "$7" = --output;test "$9" = "$REV";printf abc >"$8" ;;
*) exit 2 ;;
esac"#,
        )?;
        script(
            &root.join("tar"),
            r#"test "$1" = -xf;test -f "$2";test "$3" = -C;printf abc >"$4/a";printf abc >"$4/b""#,
        )?;
        for name in ["a", "b"] {
            fs::write(root.join(name), b"abc")?;
        }
        let mut campaign = Campaign::detached(&run, &root.join("archive"), "offline archive")?;
        let good = source_binding(&mut campaign, SOURCE);
        assert!(good.is_ok(), "{good:?}");
        assert_eq!(
            campaign.evidence["source_binding"],
            json!({"source":SOURCE,"commit_verified":true,"archive_sha256":HASH,"files":{"a":HASH,"b":HASH}})
        );
        assert_eq!(campaign.evidence["commands"].as_array().unwrap().len(), 4);
        let mut bad = Campaign::detached(&run, &root.join("stale"), "offline archive")?;
        fs::write(root.join("b"), b"different")?;
        assert_eq!(
            source_binding(&mut bad, SOURCE)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("source differs from requested commit: b")
        );
        assert!(bad.evidence.get("source_binding").is_none());
        Ok(())
    }

    #[test]
    fn support_inventory_is_exact_for_quota_global_exhaustion_and_journal_profiles() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-tools")?;
        let root = tmp.path();
        let run = context(root);
        let c = Campaign::detached(&run, &root.join("receipt"), "offline tools")?;
        let mut opts = Options {
            fixture: root.join("fixture"),
            source: SOURCE.to_owned(),
            output: root.join("output"),
            probe_only: false,
            maintenance: false,
            inode_quota: false,
            inode_enospc: false,
            namespace_enospc: false,
            writeback: false,
            copy_barrier: None,
        };
        let absent = support_tools(&c, &opts).unwrap_err();
        assert!(absent.is::<Unsupported>());
        assert_eq!(absent.to_string(), "missing quota tool: losetup");
        let basic = [
            "losetup",
            "mkfs.ext4",
            "mount",
            "findmnt",
            "setpriv",
            "umount",
            "uname",
        ];
        let block = ["dmsetup", "fallocate", "filefrag", "mknod"];
        for tool in basic
            .into_iter()
            .chain(block)
            .chain(["setquota", "cc", "env", "debugfs"])
        {
            script(&root.join(tool), "exit 99")?;
        }
        for (maintenance, inode, namespace, writeback, barrier, extras) in [
            (false, false, false, false, None, &["setquota"][..]),
            (true, true, false, false, None, &[]),
            (true, false, true, false, None, &["cc", "env"]),
            (false, false, false, true, None, &block),
            (
                true,
                false,
                false,
                true,
                Some(CopyBarrier::Slot),
                &["cc", "env", "dmsetup", "fallocate", "filefrag", "mknod"],
            ),
            (
                true,
                false,
                false,
                true,
                Some(CopyBarrier::CleanupFile),
                &[
                    "cc",
                    "env",
                    "dmsetup",
                    "fallocate",
                    "filefrag",
                    "mknod",
                    "debugfs",
                ],
            ),
        ] {
            opts.maintenance = maintenance;
            opts.inode_enospc = inode;
            opts.namespace_enospc = namespace;
            opts.writeback = writeback;
            opts.copy_barrier = barrier;
            let expected = basic
                .into_iter()
                .chain(extras.iter().copied())
                .map(|name| (name.to_owned(), root.join(name)))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(support_tools(&c, &opts)?, expected);
        }
        assert_eq!(c.evidence["commands"], json!([]));
        Ok(())
    }

    fn scratch(root: &Path) -> Result<Scratch> {
        let directory = root.join(format!("weekend-quota-{}-27", "a".repeat(32)));
        fs::create_dir(&directory)?;
        let mut s = Scratch {
            image: directory.join("image.ext4"),
            mount: directory.join("mount"),
            directory,
            image_identity: None,
        };
        assert!(s.ownership().is_ok());
        s.prepare(64)?;
        assert!(s.ownership().is_ok());
        Ok(s)
    }

    #[test]
    fn scratch_requires_an_exact_name_layout_and_the_same_backing_inode() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-owner")?;
        let root = tmp.path();
        let mut s = scratch(root)?;
        for bad in [
            "abc-1".to_owned(),
            format!("{}-", "a".repeat(32)),
            format!("{}-1", "x".repeat(32)),
            format!("{}-1x", "a".repeat(32)),
        ] {
            let d = root.join(format!("weekend-quota-{bad}"));
            fs::create_dir(&d)?;
            s.directory = d;
            assert_eq!(
                s.ownership().unwrap_err().to_string(),
                "unowned quota scratch directory"
            );
            s.directory = s.image.parent().unwrap().to_owned();
        }
        let old = s.mount.clone();
        s.mount = s.image.clone();
        assert_eq!(
            s.ownership().unwrap_err().to_string(),
            "unowned quota paths"
        );
        s.mount = old;
        fs::rename(&s.image, s.directory.join("previous"))?;
        fs::write(&s.image, b"same path, different file")?;
        assert_eq!(
            s.ownership().unwrap_err().to_string(),
            "quota backing image identity changed"
        );
        Ok(())
    }

    #[test]
    fn cleanup_observes_absence_together_and_detaches_only_original_devices() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-retirement")?;
        let s = scratch(tmp.path())?;
        let mut history = Vec::new();
        let mut observed = 0;
        let mut paused = 0;
        let reply = cleanup_with(
            &s,
            |op| match op {
                CleanupOp::LoopInventory => {
                    observed += 1;
                    history.push("inventory".to_owned());
                    let names = match observed {
                        1 | 2 => vec!["/dev/loop3", "/dev/loop4"],
                        3 => vec!["/dev/loop4"],
                        _ => vec![],
                    };
                    let rows = names
                        .iter()
                        .map(|name| json!({"name":name,"back-file":s.image}))
                        .collect::<Vec<_>>();
                    Ok(Some(json!({"loopdevices":rows}).to_string()))
                }
                CleanupOp::Mount => {
                    history.push("mount".to_owned());
                    Ok((observed == 3).then(|| "still visible".to_string()))
                }
                CleanupOp::Detach(name) => {
                    history.push(name);
                    Ok(None)
                }
                CleanupOp::Unmount => anyhow::bail!("unexpected unmount"),
            },
            || paused += 1,
        )?;
        assert_eq!(
            reply,
            json!({"verified":true,"errors":[],"mount_absent":true,"loops_absent":true})
        );
        assert_eq!(paused, 2);
        assert_eq!(
            history,
            [
                "inventory",
                "mount",
                "inventory",
                "/dev/loop3",
                "/dev/loop4",
                "mount",
                "inventory",
                "mount",
                "inventory",
                "mount",
                "inventory"
            ]
        );
        assert!(!s.directory.exists());
        Ok(())
    }

    #[test]
    fn offline_cancelled_probe_cannot_become_a_capability_success() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-cancelled")?;
        let run = context(tmp.path());
        let output = tmp.path().join("receipt");
        let mut campaign = Campaign::detached(&run, &output, "offline cancellation")?;
        campaign.evidence["offline_cancel"] = json!(true);
        let observed = finish_qualification(campaign, Ok(()), true, true);
        assert_eq!(
            observed.err().map(|e| e.to_string()).as_deref(),
            Some("quota controller cancelled")
        );
        let proof: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(proof["status"], "failed");
        assert_eq!(proof["error"], "quota controller cancelled");
        assert_eq!(proof["passed"], false);
        assert_eq!(proof["verified"], false);
        Ok(())
    }

    #[test]
    fn cleanup_and_inventory_take_precedence_over_qualification_and_probes() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-finish")?;
        let root = tmp.path();
        let run = context(root);
        for (n, (probe, clean, outcome, status, ok)) in [
            (false, true, "ok", "qualified", true),
            (true, true, "ok", "capability-only", true),
            (false, true, "unsupported", "unsupported", false),
            (true, true, "unsupported", "unsupported", true),
            (true, true, "operation", "failed", false),
            (true, false, "unsupported", "cleanup-failed", false),
            (false, false, "ok", "cleanup-failed", false),
            (false, true, "bad-inventory", "rejected", false),
            (false, true, "both", "failed", false),
        ]
        .into_iter()
        .enumerate()
        {
            let output = root.join(n.to_string());
            let campaign = Campaign::detached(&run, &output, "offline status")?;
            fs::write(output.join("proof"), b"abc")?;
            let result = match outcome {
                "ok" => Ok(()),
                "both" => {
                    std::os::unix::fs::symlink("missing", output.join("alias"))?;
                    Err(anyhow::anyhow!("operation"))
                }
                "bad-inventory" => {
                    std::os::unix::fs::symlink("missing", output.join("alias"))?;
                    Ok(())
                }
                "unsupported" => Err(unsupported(anyhow::anyhow!("unavailable"), "probe")),
                _ => Err(anyhow::anyhow!("operation")),
            };
            let finished = finish_qualification(campaign, result, clean, probe);
            assert_eq!(finished.is_ok(), ok, "{status}: {finished:?}");
            let evidence: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
            assert_eq!(evidence["passed"], ok);
            assert_eq!(evidence["verified"], status == "qualified");
            assert_eq!(evidence["status"], status);
            if matches!(outcome, "bad-inventory" | "both") {
                if outcome == "both" {
                    assert_eq!(evidence["error"], "operation");
                }
                assert!(evidence["inventory_error"].is_string());
                assert!(evidence.get("artifact_sha256").is_none());
            } else {
                assert_eq!(evidence["artifact_sha256"], json!({"proof":HASH}));
            }
            if !clean {
                assert_eq!(evidence["error"], "owned quota resources remain");
                assert_eq!(
                    evidence.get("operation_error").is_some(),
                    outcome == "unsupported"
                );
            }
            if ok && outcome == "unsupported" {
                assert_eq!(evidence["unsupported_reason"], "probe: unavailable");
            }
        }
        Ok(())
    }

    #[test]
    fn remount_and_cleanup_recheck_the_same_owned_device_in_the_transcript() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-transcript")?;
        let root = tmp.path();
        let run = context(root);
        let s = scratch(root)?;
        let mut c = Campaign::detached(&run, &root.join("proof"), "offline remount")?;
        let mounted = json!({"source":"/dev/loop7","target":s.mount,"fstype":"ext4"});
        c.env.insert(
            path("MOUNTS"),
            path(json!({"filesystems":[mounted]}).to_string()),
        );
        c.env.insert(
            path("LOOPS"),
            path(json!({"loopdevices":[{"name":"/dev/loop7","back-file":s.image}]}).to_string()),
        );
        c.env.insert(path("TARGET"), path(&s.mount));
        fs::write(root.join("state"), "up\n")?;
        // Each tool resolves to an absolute transcript script. The only state is
        // two private text files. No system tool is present on the child PATH.
        let mut tools = BTreeMap::new();
        for (tool, body) in [
            (
                "losetup",
                r#"if test "$1" = --detach;then
    test "$2" = /dev/loop7
    : > "$HERE/detached"
elif test -f "$HERE/detached";then
    echo '{"loopdevices":[]}'
else
    echo "$LOOPS"
fi"#,
            ),
            (
                "findmnt",
                r#"read state < "$HERE/state"
if test "$state" = down;then exit 1;fi
echo "$MOUNTS""#,
            ),
            (
                "umount",
                r#"test "$1" = "$TARGET"
echo down > "$HERE/state""#,
            ),
            (
                "mount",
                r#"test "$*" = "-t ext4 -o rw,nodev,nosuid,noexec /dev/loop7 $TARGET"
echo up > "$HERE/state""#,
            ),
        ] {
            let file = root.join(format!("transcript-{tool}"));
            script(&file, body)?;
            tools.insert(tool.to_owned(), file);
        }
        let mut calls = Calls {
            c: &mut c,
            tools,
            sequence: 0,
        };
        assert_eq!(calls.remount_ext4(&s, "/dev/loop7")?, mounted);
        assert_eq!(
            cleanup(&mut calls, &s)?,
            json!({"verified":true,"errors":[],"mount_absent":true,"loops_absent":true})
        );
        assert!(!s.directory.exists());
        assert!(root.join("detached").is_file());
        assert_eq!(fs::read(root.join("state"))?, b"down\n");
        Ok(())
    }

    // Guest identities and kernel results are transcript fields only. There is
    // no privilege wrapper and every child is a script in the private directory.
    fn simulated_guest(run: &Run) -> Result<Guest> {
        let data = run.root.join("data");
        fs::create_dir(&data)?;
        let uid = fs::metadata(&data)?.uid();
        let mut env = run.env.clone();
        env.insert(
            path("IDENTITY"),
            path(quota_oracle::identity(uid).to_string()),
        );
        let runner = run.root.join("guest-probe");
        script(
            &runner,
            r#"test "$1" = quota-guest
test "$3" = "$HERE/data"
test "$5" = --ceiling
printf '{"mode":"%s","pid":%s,"identity":%s,"global_free_bytes":33554432,"available_bytes":33554432,"errno":122,"ceiling":%s,"written":262144,"removed":true,"fsynced_bytes":4096}\n' "$2" "$$" "$IDENTITY" "$6""#,
        )?;
        Ok(Guest {
            uid,
            runner,
            fixture: run.root.join("transcript"),
            data,
            env,
            drop: Vec::new(),
        })
    }

    #[test]
    fn guest_calibrates_then_preserves_revision_three_until_retry() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-append")?;
        let root = tmp.path();
        let run = context(root);
        let guest = simulated_guest(&run)?;
        let mut campaign = Campaign::detached(&run, &root.join("proof"), "offline append")?;
        let mut calls = Calls {
            c: &mut campaign,
            tools: BTreeMap::new(),
            sequence: 0,
        };
        guest.normal(&mut calls, SOURCE, true)?;
        assert_eq!(calls.sequence, 3);
        assert!(calls.c.evidence.get("results").is_none());
        assert_eq!(calls.c.evidence["calibration_full"]["errno"], 122);
        assert_eq!(
            calls.c.evidence["calibration_control"]["fsynced_bytes"],
            4096
        );
        let stages = [
            ("seed", 3),
            ("fail", 3),
            ("inspect", 3),
            ("retry", 4),
            ("inspect", 4),
        ];
        let mut body =
            String::from("test \"$2\" = \"$HERE/data/database.wdb\"\ncase \"$1:${3-}\" in\n");
        for (stage, revision) in stages {
            let expected = crate::quota_append::expected(SOURCE, stage, revision, 987654, 122)
                .to_string()
                .replace("\"pid\":987654", "\"pid\":'\"$$\"'");
            let arg = if stage == "inspect" {
                revision.to_string()
            } else {
                String::new()
            };
            body.push_str(&format!("{stage}:{arg}) printf '%s\\n' '{expected}' ;;\n"));
        }
        body.push_str("*) exit 9 ;;\nesac");
        script(&guest.fixture, &body)?;
        assert_eq!(
            guest
                .normal(&mut calls, SOURCE, false)
                .err()
                .map(|e| format!("{e:#}")),
            None
        );
        assert_eq!(calls.sequence, 13);
        let results = calls.c.evidence["results"].as_array().unwrap();
        assert_eq!(results.len(), 5);
        let mut pids = BTreeSet::new();
        for ((stage, revision), row) in stages.into_iter().zip(results) {
            assert_eq!(row["stage"], stage);
            assert_eq!(row["current_revision"], revision);
            assert_eq!(row["retained_revision"], 2);
            assert_eq!(row["recovery_required"], stage == "fail");
            assert!(pids.insert(row["pid"].as_u64().unwrap()));
        }
        let labels = calls.c.evidence["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|command| {
                let args = &command["argv"];
                if args[1] == "quota-guest" {
                    args[2].as_str().unwrap()
                } else {
                    args[1].as_str().unwrap()
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(
            labels,
            [
                "fill",
                "remove",
                "write-control",
                "fill",
                "remove",
                "write-control",
                "seed",
                "fill",
                "fail",
                "inspect",
                "remove",
                "retry",
                "inspect"
            ]
        );
        Ok(())
    }

    pub(super) fn native_transcript() -> String {
        let copy = json!({"copy_budget":256*MIB});
        let mut lines = String::new();
        for (i, (phase, detail)) in [
            ("fixture", json!({})),
            ("drafts_ready", json!({"drafts":8,"prepare_ns":vec![1;8]})),
            ("core_limit_rejected", json!({"error":"Limit","drafts":8})),
            ("drafts_released", json!({"baseline_live":1})),
            (
                "contended_commits",
                json!({"writers":8,"rounds":4,"commit_ns":vec![1;32],"reader_ns":vec![1;256]}),
            ),
            (
                "image_limit_rejected",
                json!({"error":"Limit","new_payload_bytes":4*MIB}),
            ),
            ("reopen", json!({})),
            (
                "backup_budget_rejected",
                json!({"error":"Limit","copy_budget":96*MIB}),
            ),
            ("backup", copy.clone()),
            ("restore", copy.clone()),
            ("compact", copy),
        ]
        .into_iter()
        .enumerate()
        {
            let seq = if i < 4 { 0 } else { 4 };
            let value = json!({"phase":phase,"revision":if i<4{180}else{212},"seq":seq,"changed":false,"roots":64,
                "digests":resource_oracle::digests(seq,false),"live_bytes":if i==2{96*MIB}else{1},"peak_bytes":96*MIB,
                "cap_bytes":96*MIB,"file_bytes":if (4..8).contains(&i){66154496}else{63074304},"elapsed_ns":1,"rss_kib":1,"detail":detail});
            lines.push_str(&format!("{value}\n"));
        }
        lines.push_str(&resource_oracle::completion("native", SOURCE).to_string());
        lines
    }

    #[test]
    fn maintenance_replays_failures_reopens_and_retries_across_all_three_operations() -> Result<()>
    {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-maintenance")?;
        let root = tmp.path();
        let run = context(root);
        let mut guest = simulated_guest(&run)?;
        let seed = root.join("seed");
        fs::create_dir(&seed)?;
        // One sparse private file and links stand in for the byte comparisons.
        // This checks the controller protocol only, never real quota enforcement.
        let backup = seed.join("backup.wdb");
        fs::File::create(&backup)?.set_len(63_074_304)?;
        fs::write(seed.join("source.wdb"), b"abc")?;
        for name in ["backup.wdb", "source.wdb"] {
            fs::hard_link(seed.join(name), guest.data.join(name))?;
        }
        fs::hard_link(&backup, guest.data.join("failed-backup.wdb"))?;
        let installed = json!({"backup.wdb":{"bytes":63074304,"sha256":sha(&backup)?},"source.wdb":{"bytes":3,"sha256":HASH}});
        for (key, value) in [
            ("REV", SOURCE.to_owned()),
            ("SEED", native_transcript()),
            ("INSTALLED", installed.to_string()),
            (
                "RETAINED",
                json!(resource_oracle::digests(4, false)).to_string(),
            ),
            (
                "ADVANCED",
                json!(resource_oracle::digests(4, true)).to_string(),
            ),
        ] {
            guest.env.insert(path(key), path(value));
        }
        script(
            &guest.runner,
            r#"test "$1" = quota-guest
test "$3" = "$HERE/data"
case "$2" in
install-seed) test "$7" = --seed;test "$8" = "$HERE/seed";;
inode-fill) : > "$HERE/data/ballast";;
remove) /bin/rm "$HERE/data/ballast";;
write-control) test ! -f "$HERE/data/ballast";;
*) exit 4;;
esac
printf '{"mode":"%s","pid":%s,"identity":%s,"global_free_bytes":33554432,"available_bytes":33554432,"errno":122,"global_free_inodes":30,"installed":%s,"removed":true,"fsynced_bytes":4096}\n' "$2" "$$" "$IDENTITY" "$INSTALLED""#,
        )?;
        script(
            &guest.fixture,
            r#"if test "$1" = "$HERE/seed";then printf '%s\n' "$SEED";exit 0;fi
test "$1" = "$HERE/data"
case "$3" in
space-check|space-advance)
    case "$4" in
    advanced|advanced-source) rev=213;changed=true;digests="$ADVANCED";;
    *) rev=212;changed=false;digests="$RETAINED";;
    esac
    if test "$4" = advanced-source;then test "$5" = changed;else test "$#" = 4;fi
    printf '{"phase":"space_%s","revision":%s,"seq":4,"changed":%s,"roots":64,"digests":%s,"live_bytes":1,"peak_bytes":2,"cap_bytes":100663296,"file_bytes":63074304,"elapsed_ns":1,"rss_kib":1,"detail":{"fresh_process":true}}\n' "$4" "$rev" "$changed" "$digests";;
space-fail)
    if test ! -f "$1/ballast";then echo 'Result::unwrap_err() `Ok` CompactionStats' >&2;exit 101;fi
    printf '{"stage":"fail","operation":"%s","pid":%s,"error":14,"category":"Quota","raw":122,"native_operation":"Create","partial_bytes":0,"source_unchanged":true,"backup_unchanged":true,"inventory_unchanged":true}\n' "$4" "$$";;
space-retry)
    test ! -f "$1/ballast"
    case "$4" in
    compact) /bin/ln -f "$1/backup.wdb" "$1/source.wdb";;
    backup|restore) /bin/ln "$1/backup.wdb" "$1/failed-$4.wdb";;
    *) exit 5;;
    esac
    printf '{"stage":"retry","operation":"%s","pid":%s,"no_partial":true,"matches_backup":true}\n' "$4" "$$";;
space-retire)
    case "$4" in backup|restore) /bin/rm "$1/failed-$4.wdb";;esac
    printf '{"stage":"retire","operation":"%s","pid":%s,"owned_outputs_removed":true}\n' "$4" "$$";;
*) exit 3;;
esac
printf '{"complete":true,"profile":"%s","source_id":"%s","features":4,"abi":1,"format":2}\n' "$3" "$REV""#,
        )?;
        let mut campaign = Campaign::detached(&run, &root.join("proof"), "offline maintenance")?;
        let mut calls = Calls {
            c: &mut campaign,
            tools: BTreeMap::new(),
            sequence: 0,
        };
        assert_eq!(
            guest
                .maintenance(&mut calls, SOURCE, Space::InodeQuota, &seed, None)
                .err()
                .map(|e| format!("{e:#}")),
            None
        );
        let evidence = &campaign.evidence;
        assert_eq!(evidence["maintenance_negative"]["exit"], 101);
        assert_eq!(evidence["maintenance_seed"]["installed"], installed);
        let cases = evidence["maintenance_cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for (case, op) in cases.iter().zip(["backup", "restore", "compact"]) {
            assert_eq!(case["operation"], op);
            assert_eq!(case["failure"]["raw"], 122);
            assert_eq!(case["failure"]["native_operation"], "Create");
            assert_eq!(case["ballast_removed"]["removed"], true);
        }
        let records = evidence["maintenance_records"].as_array().unwrap();
        assert_eq!(records.len(), 30);
        assert_eq!(records[28]["rows"][0]["revision"], 213);
        assert_eq!(records[29]["rows"][0]["revision"], 212);
        assert_eq!(evidence["maintenance_pids"].as_array().unwrap().len(), 32);
        for name in ["source.wdb", "backup.wdb"] {
            assert_eq!(
                sha(&campaign.output.join("images").join(name))?,
                installed["backup.wdb"]["sha256"].as_str().unwrap()
            );
        }
        Ok(())
    }

    #[test]
    fn qualification_file_sets_require_all_inputs_and_bind_maintenance_only_when_requested()
    -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-inputs")?;
        let root = tmp.path();
        let mut pins = BTreeMap::new();
        for (maintenance, names) in [
            (
                false,
                &[
                    "Cargo.lock",
                    "xtask/Cargo.toml",
                    "xtask/src/main.rs",
                    "xtask/src/quota_host.rs",
                    "xtask/src/quota_guest.rs",
                    "xtask/src/quota_oracle.rs",
                    "xtask/src/quota_append.rs",
                    "xtask/src/quota_writeback.rs",
                    "xtask/src/supervise.rs",
                    "xtask/src/assurance.rs",
                    "tools/quota/fixture.rs",
                ][..],
            ),
            (
                true,
                &[
                    "xtask/src/resource_oracle.rs",
                    "tools/resource-envelope/Cargo.toml",
                    "tools/resource-envelope/Cargo.lock",
                    "tools/resource-envelope/src/compound.rs",
                    "tools/resource-envelope/src/resilience.rs",
                    "tools/resource-envelope/src/space.rs",
                    writeback::GATE_SOURCE,
                ][..],
            ),
        ] {
            assert!(qualification_files(root, maintenance).is_err());
            for name in names {
                let file = root.join(name);
                fs::create_dir_all(file.parent().unwrap())?;
                fs::write(file, b"abc")?;
                pins.insert((*name).to_string(), HASH.to_string());
            }
            assert_eq!(qualification_files(root, maintenance)?, pins);
        }
        Ok(())
    }

    #[test]
    fn cleanup_needs_independent_absence_after_retirement_errors() -> Result<()> {
        for (failure, error) in [
            ("none", None),
            ("missing", Some("missing loop inventory")),
            ("initial", Some("initial")),
            ("remaining", Some("remaining")),
            ("query", Some("query")),
            ("mismatch", Some("mount/backing identity mismatch")),
            ("unmount", Some("unmount")),
            ("detach", Some("detach")),
            ("changed", Some("loop identity changed during cleanup")),
            ("unknown", None),
        ] {
            let tmp = Temp::new(&std::env::temp_dir(), "quota-retire-error")?;
            let s = scratch(tmp.path())?;
            let mut inventories = 0;
            let mut mounts = 0;
            let mut release = Vec::new();
            let mut paused = 0;
            let reply = cleanup_with(
                &s,
                |op| match op {
                    CleanupOp::LoopInventory => {
                        inventories += 1;
                        match (failure, inventories) {
                            ("missing", 1) => return Ok(None),
                            ("initial", 1) | ("remaining", 2) => anyhow::bail!("{failure}"),
                            _ => (),
                        }
                        let name = if failure == "changed" && inventories == 2 {
                            "/dev/loop8"
                        } else {
                            "/dev/loop7"
                        };
                        let listed = inventories == 1
                            || (inventories == 2
                                && matches!(failure, "changed" | "detach" | "unmount"));
                        let rows = if listed {
                            json!([{"name":name,"back-file":s.image}])
                        } else {
                            json!([])
                        };
                        Ok(Some(json!({"loopdevices":rows}).to_string()))
                    }
                    CleanupOp::Mount => {
                        mounts += 1;
                        if mounts == 1 && failure == "query" {
                            anyhow::bail!("query")
                        }
                        if mounts == 2 && failure == "unknown" {
                            anyhow::bail!("unknown")
                        }
                        if mounts == 1 && matches!(failure, "mismatch" | "unmount" | "detach") {
                            let source = if failure == "mismatch" {
                                "/dev/loop8"
                            } else {
                                "/dev/loop7"
                            };
                            return Ok(Some(json!({"filesystems":[{"source":source,"fstype":"ext4","target":s.mount}]}).to_string()));
                        }
                        Ok(None)
                    }
                    CleanupOp::Unmount => {
                        release.push("unmount");
                        if failure == "unmount" {
                            anyhow::bail!("unmount")
                        }
                        Ok(None)
                    }
                    CleanupOp::Detach(name) => {
                        assert_eq!(name, "/dev/loop7");
                        release.push("detach");
                        if failure == "detach" {
                            anyhow::bail!("detach")
                        }
                        Ok(None)
                    }
                },
                || paused += 1,
            )?;
            assert_eq!(paused, 0);
            assert_eq!(reply["verified"], failure != "unknown", "{failure}");
            assert_eq!(s.directory.exists(), failure == "unknown");
            if failure == "unknown" {
                assert_eq!(reply["errors"].as_array().unwrap().len(), 1);
                let error = reply["errors"][0].as_str().unwrap();
                assert!(error.starts_with("absence queries: Err(unknown"));
                assert!(error.ends_with("), Ok([])"));
            } else {
                assert_eq!(
                    reply["errors"],
                    json!(error.into_iter().collect::<Vec<_>>()),
                    "{failure}"
                );
            }
            if matches!(failure, "unmount" | "detach") {
                assert_eq!(release, ["unmount", "detach"]);
            } else {
                assert!(release.is_empty());
            }
        }
        Ok(())
    }

    #[test]
    fn cleanup_errors_require_fresh_independent_absence_reports() -> Result<()> {
        for (profile, failed, failed_index, expected_count) in [
            ("inventory-error", "losetup", 0, 3),
            ("unmount-error", "umount", 2, 6),
            ("detach-error", "losetup", 4, 7),
        ] {
            let tmp = Temp::new(&std::env::temp_dir(), "quota-dispatch")?;
            let root = tmp.path();
            let run = context(root);
            let mut c = Campaign::detached(&run, &root.join("proof"), "offline cleanup")?;
            let mut scratch = trial(root)?;
            scratch.prepare(4096)?;
            fs::write(root.join("profile"), profile)?;
            fs::write(root.join("attached"), [])?;
            fs::write(root.join("mounted"), EXT4_NO_QUOTA)?;
            let mut calls = Calls {
                c: &mut c,
                tools: ["losetup", "findmnt", "umount"]
                    .into_iter()
                    .map(|k| (k.to_owned(), root.join(k)))
                    .collect(),
                sequence: 0,
            };
            let report = cleanup(&mut calls, &scratch)?;
            assert_eq!(report["errors"].as_array().unwrap().len(), 1);
            assert_eq!(report["verified"], true);
            assert_eq!(report["mount_absent"], true);
            assert_eq!(report["loops_absent"], true);
            assert!(!scratch.directory.exists());
            let logs = c.evidence["commands"].as_array().unwrap();
            assert_eq!(logs.len(), expected_count);
            assert_eq!(logs[failed_index]["argv"][0], json!(root.join(failed)));
            assert_eq!(logs[failed_index]["supervision"]["returncode"], 1);
            if profile == "unmount-error" {
                // An uncertain unmount requires a new loop inventory
                // before considering detach, then both absence queries.
                assert_eq!(logs[3]["argv"][0], json!(root.join("losetup")));
                assert_eq!(logs[3]["supervision"]["returncode"], 0);
            }
            assert_eq!(logs[logs.len() - 2]["argv"][0], json!(root.join("findmnt")));
            assert_eq!(logs[logs.len() - 1]["argv"][0], json!(root.join("losetup")));
        }
        Ok(())
    }

    // All paths and executable reports below belong to this test's Temp.
    // The host consumes the worker's frozen inventory and exact tmpfs report.
    // Nothing is created at /faults. No command performs a real build.
    #[test]
    fn offline_tmpfs_worker_rechecks_source_and_guest_after_partial_writes() -> Result<()> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-dispatch")?;
        let root = tmp.path();
        let run = context(root);
        fs::write(root.join("profile"), "worker")?;
        fs::create_dir(root.join("v"))?;
        fs::write(root.join("runner"), b"abc")?;
        let source = root.join("source");
        fs::create_dir(&source)?;
        fs::write(source.join("Cargo.lock"), b"abc")?;
        script(
            &root.join("findmnt"),
            r#"test "$1" = --mountpoint;test "$2" = /faults;echo 'tmpfs 256M rw'"#,
        )?;
        script(&root.join("rustc"), r#"test "$1" = -vV;echo compiler"#)?;
        script(&root.join("setpriv"), "exit 99")?;
        script(
            &root.join("cargo"),
            r#"
test "$1" = build
while test "$1" != --target-dir; do shift; done
test "$2" = "$HERE/proof/cargo-target"
/bin/mkdir -p "$2/release"
printf abc >"$2/release/weekend-compound-resource""#,
        )?;
        let out = root.join("proof");
        let result = enospc_worker(&run, &source, SOURCE, &out);
        // SAFETY: the worker retains its read-only credential check.
        if unsafe { libc::geteuid() } != 0 {
            assert_eq!(
                result.unwrap_err().to_string(),
                "ENOSPC worker requires container root"
            );
            assert!(!out.exists());
            return Ok(());
        }
        assert!(result.is_ok(), "{result:?}");
        let row: Value = serde_json::from_slice(&fs::read(out.join("evidence.json"))?)?;
        assert_eq!(row["verified"], true);
        assert_eq!(row["engine_source"], SOURCE);
        assert_eq!(row["engine_source_hashes"]["Cargo.lock"], HASH);
        assert_eq!(row["guest_runner_sha256"], HASH);
        assert_eq!(row["fixture_sha256"], HASH);
        assert!(row["artifact_sha256"]["images/source.wdb"].is_string());
        check_maintenance(&row, 28, false);
        Ok(())
    }

    fn check_maintenance(row: &Value, errno: u64, inode: bool) {
        assert_eq!(row["maintenance_pids"].as_array().unwrap().len(), 32);
        assert_eq!(row["maintenance_negative"]["exit"], 101);
        let cases = row["maintenance_cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for (case, op) in cases.iter().zip(["backup", "restore", "compact"]) {
            assert_eq!(case["operation"], op);
            assert_eq!(case["failure"]["raw"], errno);
            assert_eq!(
                case["failure"]["native_operation"],
                if inode { "Create" } else { "Write" }
            );
            assert_eq!(case["ballast_removed"]["removed"], true);
            assert_eq!(case["write_control"]["fsynced_bytes"], 4096);
            if inode {
                assert_eq!(case["full"]["created"], if op == "backup" { 3 } else { 1 });
                assert!(case["headroom"].is_null());
            } else {
                assert_eq!(case["headroom"]["released_bytes"], 8 * MIB);
            }
        }
        let records = row["maintenance_records"].as_array().unwrap();
        assert_eq!(records.len(), 30);
        assert_eq!(records[28]["rows"][0]["revision"], 213);
        assert_eq!(records[29]["rows"][0]["revision"], 212);
    }

    #[test]
    fn offline_partial_quota_writes_retry_after_releasing_headroom() -> Result<()> {
        let row = controller("blocks")?;
        if !row.is_null() {
            assert_eq!(row["quota"]["hard_kib"], 262144);
            assert_eq!(row["status"], "qualified");
            check_maintenance(&row, 122, false);
        }
        Ok(())
    }

    #[test]
    fn offline_inode_refills_need_exactly_one_free_slot_after_each_retry() -> Result<()> {
        let row = controller("refill")?;
        if !row.is_null() {
            assert_eq!(row["inode_limit"]["quota_enabled"], false);
            assert_eq!(row["status"], "qualified");
            check_maintenance(&row, 28, true);
        }
        Ok(())
    }

    #[test]
    fn offline_mapped_publication_reopens_the_replacement_after_both_exhaustions() -> Result<()> {
        let row = controller("namespace")?;
        if !row.is_null() {
            assert_eq!(row["status"], "qualified");
            assert_eq!(row["writeback_gate"]["binary_sha256"], HASH);
            assert_eq!(row["maintenance_cases"].as_array().unwrap().len(), 1);
            let case = &row["maintenance_cases"][0];
            assert_eq!(case["publication"]["stage"], "publish");
            assert_eq!(case["mount_after_publication"]["source"], "/dev/loop7");
            let pressure = &case["pressure"];
            assert_ne!(pressure["original_inode"], pressure["replacement_inode"]);
            assert_eq!(pressure["inode_exhaustion"]["global_free_inodes"], 0);
            assert_eq!(pressure["full"]["available_bytes"], 0);
            assert_eq!(pressure["namespace_checks"].as_array().unwrap().len(), 2);
            assert_eq!(
                row["artifact_sha256"]["images/source.wdb"],
                pressure["replacement_sha256"]
            );
            assert_eq!(row["maintenance_pids"].as_array().unwrap().len(), 9);
        }
        Ok(())
    }

    fn journal_case(profile: &str, old_scratch: bool) -> Result<()> {
        let row = controller(profile)?;
        if row.is_null() {
            return Ok(());
        }
        assert_eq!(row["verified"], true);
        assert_eq!(row["mapper_absent"], true);
        assert_eq!(
            row["writeback_mount"]["options"],
            "rw,nodiscard,nodev,nosuid,noexec"
        );
        let commands = row["commands"].as_array().unwrap();
        assert!(
            commands
                .iter()
                .any(|entry| entry["maximum_bytes"] == LOG_BYTES)
        );
        // A read immediately after retry or advance must see the remounted
        // image. A successful check alone cannot attest this ordering.
        for mode in ["space-retry", "space-advance"] {
            let step = |entry: &Value, key: &str| {
                entry["argv"]
                    .as_array()
                    .is_some_and(|argv| argv.iter().any(|arg| arg == key))
            };
            let index = commands.iter().position(|c| step(c, mode)).unwrap();
            let barriers = commands[index + 1..]
                .iter()
                .take_while(|c| !step(c, "space-check"))
                .filter_map(|c| Path::new(c["argv"][0].as_str()?).file_name()?.to_str())
                .filter(|name| matches!(*name, "umount" | "mount"))
                .collect::<Vec<_>>();
            assert_eq!(barriers, ["umount", "mount"], "{mode}");
        }
        let cases = row["maintenance_cases"].as_array().unwrap();
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0]["operation"], "compact");
        assert_eq!(cases[0]["failure"]["raw"], 5);
        assert!(cases[0]["headroom"].is_null());
        assert!(cases[0]["ballast_removed"].is_null());
        let report = &cases[0]["writeback"];
        assert_eq!(report["barrier"], profile);
        assert_eq!(report["journal_inode"], 8);
        assert_eq!(report["sector"], 40);
        assert_eq!(report["end_sector_exclusive"], 48);
        assert_eq!(report["remounted"], true);
        assert_eq!(report["source_mode_remounted"], 0o640);
        let backup = &row["maintenance_seed"]["installed"]["backup.wdb"]["sha256"];
        let installed = &row["artifact_sha256"];
        assert_eq!(installed["images/source.wdb"], *backup);
        assert_eq!(installed["images/backup.wdb"], *backup);
        let published = matches!(
            profile,
            "replacement-file" | "cleanup-file" | "cleanup-directory"
        );
        if published {
            assert_eq!(report["source_sha256_remounted"], *backup);
        } else {
            assert_eq!(report["source_sha256_remounted"], HASH);
        }
        if matches!(profile, "replacement-file" | "cleanup-file") {
            assert_eq!(report["kernel_fsync"]["errno"], 5);
            assert_eq!(report["scratch_present_at_gate"], old_scratch);
            assert_eq!(report["scratch_present_after_remount"], old_scratch);
        }
        if profile == "cleanup-file" {
            assert!(report.get("scratch_mode_remounted").is_none());
        } else {
            assert_eq!(
                report["scratch_mode_remounted"],
                if profile == "file-metadata" {
                    0o600
                } else {
                    0o640
                }
            );
            let digest = if profile == "replacement-file" {
                &report["scratch_sha256_remounted"]
            } else {
                &report["failed_target_sha256"]
            };
            if old_scratch {
                assert_eq!(*digest, HASH)
            } else {
                assert_eq!(*digest, *backup)
            }
        }
        let labels = row["maintenance_records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["label"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            labels.contains(&"recovered-scratch"),
            profile != "cleanup-file"
        );
        assert!(labels.ends_with(&["advanced", "advanced-source", "final-backup"]));
        Ok(())
    }
    #[test]
    fn offline_mapped_slot_failure_preserves_nonjournal_targets_after_retry() -> Result<()> {
        let row = controller("slot")?;
        if row.is_null() {
            return Ok(());
        }
        assert_eq!(row["verified"], true);
        assert_eq!(row["mapper_absent"], true);
        let cases = row["maintenance_cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        let expected = [
            ("backup", "failed-backup.wdb", 15),
            ("restore", "failed-restore.wdb", 15),
            (
                "compact",
                ".wdb-compact-0123456789abcdef0123456789abcdef.tmp",
                14,
            ),
        ];
        for (case, (op, name, error)) in cases.iter().zip(expected) {
            assert_eq!(case["operation"], op);
            assert_eq!(case["failure"]["error"], error);
            assert_eq!(case["failure"]["raw"], 5);
            assert_eq!(case["failure"]["native_operation"], "Sync");
            let writeback = &case["writeback"];
            assert_eq!(writeback["barrier"], "slot");
            assert_eq!(writeback["target"], name);
            assert_eq!(writeback["logical_offset"], 4096);
            assert_eq!(writeback["sector"], 53456);
            assert_eq!(writeback["remounted"], true);
            assert_eq!(writeback["failed_block_zero"], true);
            assert!(writeback.get("journal_inode").is_none());
            assert_eq!(
                writeback["failed_target_sha256"],
                row["artifact_sha256"][format!("failed-images/{op}.wdb")]
            );
        }
        Ok(())
    }

    #[test]
    fn offline_mapped_metadata_failure_keeps_unpublished_private_scratch() -> Result<()> {
        journal_case("file-metadata", false)
    }
    #[test]
    fn offline_mapped_directory_failure_reopens_before_publication() -> Result<()> {
        journal_case("exchange-directory", false)
    }
    #[test]
    fn offline_mapped_replacement_failure_preserves_exchanged_original() -> Result<()> {
        journal_case("replacement-file", true)
    }
    #[test]
    fn offline_mapped_cleanup_directory_failure_preserves_the_original_inode() -> Result<()> {
        journal_case("cleanup-directory", true)
    }
    #[test]
    fn offline_mapped_cleanup_file_failure_keeps_the_replacement_alone() -> Result<()> {
        journal_case("cleanup-file", false)
    }

    #[test]
    fn offline_mapped_append_preserves_revision_three_until_retry_or_witness_repair() -> Result<()>
    {
        let row = controller("append")?;
        if !row.is_null() {
            assert_eq!(row["status"], "qualified");
            assert_eq!(row["mapper_absent"], true);
            assert_eq!(row["results"][1]["commit_error"], 14);
            assert_eq!(row["results"][3]["stage"], "retry");
            let publication = &row["publication_writeback"];
            assert_eq!(publication.as_array().unwrap().len(), 2);
            assert_eq!(publication[0]["media"][0]["revision"], 3);
            assert_eq!(publication[0]["results"][3]["stage"], "retry");
            assert_eq!(publication[1]["media"][0]["revision"], 4);
            assert_eq!(publication[1]["media"][0]["witnessed"], false);
            assert_eq!(publication[1]["media"][1]["witnessed"], true);
        }
        Ok(())
    }

    #[test]
    fn offline_mapped_cleanup_refusal_differs_from_failure_before_setup() -> Result<()> {
        let early = controller("missing")?;
        if !early.is_null() {
            assert_eq!(early["status"], "failed");
            assert!(early.get("cleanup").is_none());
            assert!(early.get("scratch").is_none());
            let failed = controller("retire")?;
            assert_eq!(failed["status"], "cleanup-failed");
            assert_eq!(failed["cleanup"]["verified"], false);
            assert!(failed["cleanup"]["error"].is_string());
            assert!(failed["operation_error"].is_string());
        }
        Ok(())
    }

    // This script only models the visible inode state at a controller
    // checkpoint. All paths are private regular files under the test root.
    const PUBLISH: &str = r#"
test "$1" = --reuid
while test "$#" -gt 0; do
    case "$1" in
      WDB_WRITEBACK_DIRECTORY=*) dir=${1#*=} ;;
      WDB_WRITEBACK_GATE=*) gate=${1#*=} ;;
      WDB_WRITEBACK_BARRIER=*) barrier=${1#*=} ;;
      WDB_WRITEBACK_TARGET=*) target=${1#*=} ;;
    esac
    shift
done
test "$dir" = "$HERE"/weekend-quota-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-73/mount/data
name=.wdb-compact-0123456789abcdef0123456789abcdef.tmp
scratch=$dir/$name
source=$dir/source.wdb
label=writeback-compact
file=$scratch
case "$barrier" in
    slot)
        case "$target" in
            failed-backup.wdb) op=backup; name=$target; code=15 ;;
            failed-restore.wdb) op=restore; name=$target; code=15 ;;
            scratch) op=compact; code=14 ;;
            *) exit 12 ;;
        esac
        label=writeback-$op
        file=$dir/$name
        /usr/bin/truncate -s 63074304 "$file"
        /bin/chmod 600 "$file" ;;
    namespace-enospc|file-metadata|exchange-directory)
        /usr/bin/truncate -s 63074304 "$scratch"
        mode=640
        if test "$barrier" = file-metadata; then mode=600; fi
        if test "$barrier" = namespace-enospc; then label=namespace-enospc; fi
        /bin/chmod "$mode" "$scratch" ;;
    replacement-file|cleanup-file|cleanup-directory)
        /bin/mv "$source" "$scratch"
        /usr/bin/truncate -s 63074304 "$source"
        /bin/chmod 640 "$source"
        if test "$barrier" = cleanup-file; then /bin/rm "$scratch"; fi
        if test "$barrier" != cleanup-directory; then file=$source; fi ;;
    *) exit 11 ;;
esac
if test -f "$HERE"/short-ready; then
    echo "ready $label $$ 11 22"
else
    echo "ready $label $$ $(/usr/bin/stat -c '%d %i' "$file") $name"
fi
n=0
while ! test -d "$gate"; do
    n=$((n+1))
    test "$n" -lt 900 || exit 55
    /bin/sleep 0.01
done
case "$barrier" in
  slot)
    stage=space-fail
    printf '{"stage":"fail","operation":"%s","pid":%s,"error":%s,"category":"Other","raw":5,"native_operation":"Sync","partial_bytes":63074304,"source_unchanged":true,"backup_unchanged":true}\n' "$op" "$$" "$code" ;;
  namespace-enospc)
    echo 'exchange available_blocks=0 available_inodes=0' >&2
    /bin/mv "$scratch" "$source"
    echo 'unlink available_blocks=0 available_inodes=0' >&2
    echo '{"stage":"publish","operation":"compact","pid":'$$',"before_bytes":66154496,"after_bytes":63074304,"matches_backup":true,"scratch_removed":true}'
    stage=space-publish ;;
  *)
    stage=space-fail
    case "$barrier" in
      replacement-file|cleanup-file)
        test "$(/usr/bin/stat -c %a "$source")" = 740
        /bin/chmod 640 "$source"
        echo "kernel $barrier fsync: rc=-1 errno=5" >&2 ;;
    esac
    case "$barrier" in
      file-metadata)
        echo '{"stage":"fail","operation":"compact","pid":'$$',"error":14,"category":"Other","raw":5,"native_operation":"Sync","partial_bytes":63074304,"source_unchanged":true,"backup_unchanged":true}' ;;
      *)
        state=original
        case "$barrier" in cleanup-*) state=absent ;; esac
        echo '{"stage":"fail","operation":"compact","pid":'$$',"error":15,"category":"Other","raw":5,"native_operation":"Sync","source_matches_backup":true,"scratch":"'"$state"'","backup_unchanged":true}' ;;
    esac ;;
esac
echo '{"complete":true,"profile":"'"$stage"'","source_id":"0123456789abcdef0123456789abcdef01234567","features":4,"abi":1,"format":2}'
"#;

    #[test]
    fn offline_mapped_retry_rechecks_the_original_private_scratch() -> Result<()> {
        let row = controller_case("file-metadata", Some("damage-retry"))?;
        if !row.is_null() {
            assert_eq!(row["verified"], false);
            assert_eq!(row["error"], "retry modified the failed destination");
            assert_eq!(row["cleanup"]["verified"], true);
            assert_eq!(row["mapper_absent"], true);
        }
        Ok(())
    }

    #[test]
    fn offline_mapped_publication_requires_scratch_identity_before_exhaustion() -> Result<()> {
        let row = controller_case("namespace", Some("short-ready"))?;
        if !row.is_null() {
            assert_eq!(row["verified"], false);
            assert_eq!(row["error"], "missing compaction scratch readiness");
            assert_eq!(row["cleanup"]["verified"], true);
            assert!(row.get("maintenance_cases").is_none());
        }
        Ok(())
    }

    fn controller(profile: &str) -> Result<Value> {
        controller_case(profile, None)
    }

    fn controller_case(profile: &str, fault: Option<&str>) -> Result<Value> {
        let tmp = Temp::new(&std::env::temp_dir(), "quota-dispatch")?;
        let root = tmp.path();
        let context = context(root);
        for name in [
            "Cargo.lock",
            "xtask/Cargo.toml",
            "xtask/src/main.rs",
            "xtask/src/quota_host.rs",
            "xtask/src/quota_guest.rs",
            "xtask/src/quota_oracle.rs",
            "xtask/src/quota_append.rs",
            "xtask/src/quota_writeback.rs",
            "xtask/src/supervise.rs",
            "xtask/src/assurance.rs",
            "tools/quota/fixture.rs",
            "xtask/src/resource_oracle.rs",
            "tools/resource-envelope/Cargo.toml",
            "tools/resource-envelope/Cargo.lock",
            "tools/resource-envelope/src/compound.rs",
            "tools/resource-envelope/src/resilience.rs",
            "tools/resource-envelope/src/space.rs",
            writeback::GATE_SOURCE,
            "fixture",
            "runner",
        ] {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, b"abc")?;
        }
        for tool in HOST_TOOLS.into_iter().chain([
            "dmsetup",
            "fallocate",
            "filefrag",
            "mknod",
            "cc",
            "env",
            "debugfs",
        ]) {
            script(&root.join(tool), "exit 99")?;
        }
        let output = root.join("proof");
        fs::write(root.join("profile"), profile)?;
        if let Some(marker) = fault {
            assert!(matches!(marker, "short-ready" | "damage-retry"));
            fs::write(root.join(marker), [])?;
        }
        let barrier = barrier_for(profile);
        if profile == "namespace" || barrier.is_some() {
            script(&root.join("setpriv"), PUBLISH)?;
        } else if profile == "append" {
            writeback::tests_local::append_rows(root, SOURCE)?;
            let body = writeback::tests_local::FIXTURE.replace("offline", SOURCE);
            script(&root.join("setpriv"), &format!("shift 9\n{body}"))?;
        } else if profile == "missing" {
            fs::remove_file(root.join("fixture"))?;
        }
        let maintenance = barrier.is_some()
            || matches!(
                profile,
                "inode" | "quota" | "journal" | "blocks" | "refill" | "namespace"
            );
        let opts = Options {
            fixture: root.join("fixture"),
            source: SOURCE.into(),
            output: output.clone(),
            probe_only: matches!(profile, "probe" | "unsupported"),
            maintenance,
            inode_quota: profile == "quota",
            inode_enospc: matches!(profile, "inode" | "refill"),
            namespace_enospc: profile == "namespace",
            writeback: barrier.is_some() || matches!(profile, "journal" | "append" | "retire"),
            copy_barrier: barrier.or((profile == "journal").then_some(CopyBarrier::FileMetadata)),
        };
        let result = super::run(&context, opts);
        // Read-only credential query. Unprivileged runners stop at the original gate.
        if unsafe { libc::geteuid() } != 0 {
            assert_eq!(
                result.unwrap_err().to_string(),
                "requires Linux root controller; elevate only this entrypoint"
            );
            assert!(!output.try_exists()?);
            return Ok(Value::Null);
        }
        if fault.is_some()
            || matches!(
                profile,
                "inode" | "quota" | "journal" | "missing" | "retire"
            )
        {
            assert!(result.is_err());
        } else {
            assert_eq!(
                result.as_ref().err().map(|e| format!("{e:#}")),
                None,
                "{profile}"
            );
        }
        let evidence: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(
            evidence["scope"],
            match profile {
                "append" | "retire" | "journal" =>
                    "native delayed writeback error on owned private Linux ext4",
                "namespace" =>
                    "native ext4 compaction publication with exhausted user blocks and inodes",
                "inode" | "refill" => "native global inode exhaustion on owned private Linux ext4",
                _ if barrier.is_some() =>
                    "native delayed writeback error on owned private Linux ext4",
                _ => "native kernel quotas on owned private Linux ext4",
            }
        );
        if matches!(profile, "missing" | "retire") {
            assert_eq!(evidence["verified"], false);
            assert_eq!(scratch_path(root).exists(), profile == "retire");
            return Ok(evidence);
        }
        assert_eq!(evidence["cleanup"]["verified"], true, "{result:?}");
        assert_eq!(evidence["cleanup"]["mount_absent"], true);
        assert_eq!(evidence["cleanup"]["loops_absent"], true);
        assert!(!scratch_path(root).try_exists()?);
        assert_eq!(evidence["kernel"], "fixture-kernel");
        assert_eq!(
            evidence["executables"].get("setquota").is_some(),
            matches!(profile, "blocks" | "probe" | "unsupported" | "quota")
        );
        assert_eq!(
            evidence["image_bytes"],
            if maintenance { 512 * MIB } else { 64 * MIB }
        );
        Ok(evidence)
    }

    #[test]
    fn offline_controller_probes_and_detaches_only_the_owned_loop() -> Result<()> {
        let row = controller("probe")?;
        if row.is_null() {
            return Ok(());
        }
        assert_eq!(row["status"], "capability-only");
        assert_eq!(row["verified"], false);
        assert_eq!(row["quota"]["hard_kib"], 4096);
        assert_eq!(
            row["guest_identity"]["identity"],
            quota_oracle::identity(73)
        );
        assert_eq!(row["calibration_full"]["errno"], 122);
        assert_eq!(row["calibration_control"]["fsynced_bytes"], 4096);
        assert_eq!(row["guest_runner_sha256"], HASH);
        assert_eq!(row["fixture_sha256"], HASH);
        assert_eq!(row["cleanup"]["errors"], json!([]));
        let actions = row["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                Path::new(r["argv"][0].as_str().unwrap())
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            actions,
            [
                "uname",
                "mkfs.ext4",
                "losetup",
                "losetup",
                "mount",
                "losetup",
                "findmnt",
                "losetup",
                "findmnt",
                "setquota",
                "setpriv",
                "setpriv",
                "setpriv",
                "setpriv",
                "losetup",
                "findmnt",
                "umount",
                "losetup",
                "losetup",
                "findmnt",
                "losetup"
            ]
        );
        Ok(())
    }
    #[test]
    fn offline_controller_retires_failed_format_and_distinguishes_probe_only() -> Result<()> {
        for profile in ["unsupported", "journal"] {
            let row = controller(profile)?;
            if row.is_null() {
                continue;
            }
            assert_eq!(row["status"], "unsupported");
            assert_eq!(row["verified"], false);
            assert_eq!(row["passed"], profile == "unsupported");
            if profile == "journal" {
                assert_eq!(row["commands"][1]["argv"][6], "^quota,^fast_commit");
            }
        }
        Ok(())
    }
    #[test]
    fn offline_controller_keeps_global_and_user_inode_profiles_separate() -> Result<()> {
        for profile in ["inode", "quota"] {
            let row = controller(profile)?;
            if row.is_null() {
                continue;
            }
            assert_eq!(row["status"], "failed");
            assert_eq!(row["verified"], false);
            assert_eq!(
                row["guest_identity"]["identity"],
                quota_oracle::identity(73)
            );
            if profile == "inode" {
                assert_eq!(row["inode_limit"]["quota_enabled"], false);
                assert_eq!(row["inode_mount"]["options"], EXT4_NO_QUOTA);
                assert!(row.get("quota").is_none());
            } else {
                assert_eq!(row["quota"]["inode_hard"], 4);
                assert_eq!(row["quota"]["hard_kib"], 0);
                assert!(row.get("inode_limit").is_none());
            }
        }
        Ok(())
    }
}

// All controller data lives under a Temp guard, including the sparse file.
// There is no mount or loop device. The mock below interprets requests in
// memory or uses a private transcript script under the same Temp.
fn fixture_context(root: &Path, _: &str) -> Result<Run> {
    ensure!(simulated::is_controller(root), "outside quota replay");
    Ok(tests_local::context(root))
}
fn barrier_for(profile: &str) -> Option<CopyBarrier> {
    Some(match profile {
        "slot" => CopyBarrier::Slot,
        "file-metadata" => CopyBarrier::FileMetadata,
        "exchange-directory" => CopyBarrier::ExchangeDirectory,
        "replacement-file" => CopyBarrier::ReplacementFile,
        "cleanup-directory" => CopyBarrier::CleanupDirectory,
        "cleanup-file" => CopyBarrier::CleanupFile,
        _ => return None,
    })
}
fn fixture_source(c: &mut Campaign<'_>, source: &str) -> Result<BTreeMap<String, String>> {
    let profile = fs::read_to_string(c.run.root.join("profile"))?;
    if profile == "namespace" || barrier_for(&profile).is_some() {
        let file = c.output.join("frozen-source").join(writeback::GATE_SOURCE);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::copy(c.run.root.join(writeback::GATE_SOURCE), file)?;
    }
    let archive = c.output.join("source.tar");
    fs::write(&archive, source)?;
    c.evidence["source_binding"] = json!({"archive_sha256":sha(&archive)?});
    Ok(BTreeMap::from([(
        "Cargo.lock".into(),
        sha(&c.run.root.join("Cargo.lock"))?,
    )]))
}
fn fixture_task(root: &Path) -> Result<PathBuf> {
    Ok(root.join("runner"))
}
fn uid(run: &Run) -> Result<u32> {
    ensure!(simulated::is_controller(&run.root), "outside quota replay");
    let profile = fs::read_to_string(run.root.join("profile"))?;
    Ok(
        if barrier_for(&profile).is_some()
            || matches!(
                profile.as_str(),
                "namespace" | "blocks" | "refill" | "worker"
            )
        {
            fs::metadata(&run.root)?.uid()
        } else {
            73
        },
    )
}
fn fixture_capacity(volume: &Path) -> Result<(u64, u64, u64)> {
    ensure!(
        volume.ends_with("v") && volume.parent().is_some_and(simulated::is_controller),
        "outside quota replay"
    );
    Ok((256 * MIB, 256 * MIB, 256 * MIB))
}
fn fixture_directory(path: &Path, uid: u32) -> Result<()> {
    ensure!(
        uid == 73 || uid == fs::metadata(path.parent().unwrap())?.uid(),
        "unexpected guest"
    );
    fs::create_dir(path)?;
    Ok(())
}
fn scratch_path(root: &Path) -> PathBuf {
    root.join(format!("weekend-quota-{}-73", "b".repeat(32)))
}
fn trial(root: &Path) -> Result<Scratch> {
    let directory = scratch_path(root);
    fs::create_dir(&directory)?;
    Ok(Scratch {
        image: directory.join("image.ext4"),
        mount: directory.join("mount"),
        directory,
        image_identity: None,
    })
}
mod simulated {
    use super::*;
    pub(super) fn is_controller(root: &Path) -> bool {
        root.file_name()
            .and_then(OsStr::to_str)
            .is_some_and(|s| s.starts_with(".weekend-quota-dispatch-"))
    }
    fn probe(root: &Path, profile: &str, args: &[String], pid: u32) -> Result<String> {
        let data = Path::new(&args[2]);
        let id = fs::metadata(data)?.uid();
        ensure!(
            args[3] == id.to_string() && args[4] == "--ceiling",
            "incorrect guest id or ceiling flag"
        );
        let mode = &args[1];
        let mut row = json!({"mode":mode,"pid":pid,"identity":quota_oracle::identity(id),"global_free_bytes":32*MIB,"available_bytes":32*MIB});
        let ballast = root.join("pressure");
        match mode.as_str() {
            "identity" => (),
            "install-seed" => {
                ensure!(args[6] == "--seed", "missing seed path");
                let mut files = BTreeMap::new();
                for name in ["source.wdb", "backup.wdb"] {
                    let source = Path::new(&args[7]).join(name);
                    files.insert(
                        name,
                        json!({"bytes":fs::metadata(&source)?.len(),"sha256":sha(&source)?}),
                    );
                    fs::copy(source, data.join(name))?;
                }
                row["installed"] = json!(files);
            }
            "inode-exhaust" => {
                let previous = root.join("refill").exists();
                fs::write(&ballast, [])?;
                row["created"] = json!(if previous { 1 } else { 3 });
                row["global_free_inodes"] = json!(0);
                row["errno"] = json!(28);
                row["fsynced_bytes"] = json!(4096);
            }
            "inode-release" => {
                fs::remove_file(&ballast)?;
                fs::write(root.join("refill"), [])?;
                row["removed"] = json!(true);
                row["before_free_inodes"] = json!(0);
                row["global_free_inodes"] = json!(1);
            }
            "fill" | "fill-inode-ballast" => {
                ensure!(args[5] == (384 * MIB).to_string(), "wrong ceiling");
                if mode == "fill-inode-ballast" {
                    ensure!(ballast.exists(), "inodes not exhausted");
                    row["available_bytes"] = json!(0);
                    row["global_free_inodes"] = json!(0);
                    row["create_errno"] = json!(28);
                } else {
                    fs::write(&ballast, [])?;
                }
                row["errno"] = json!(if profile == "blocks" { 122 } else { 28 });
                row["ceiling"] = json!(384 * MIB);
                row["written"] = json!(32 * MIB);
            }
            "headroom" => {
                ensure!(ballast.exists(), "absent ballast");
                row["released_bytes"] = json!(8 * MIB);
            }
            "remove" => {
                fs::remove_file(&ballast)?;
                row["removed"] = json!(true);
            }
            "write-control" => {
                ensure!(!ballast.exists(), "ballast still present");
                row["fsynced_bytes"] = json!(4096);
            }
            _ => anyhow::bail!("unknown probe {mode}"),
        }
        Ok(row.to_string())
    }

    fn maintenance(
        root: &Path,
        profile: &str,
        args: &[String],
        pid: u32,
    ) -> Result<(i32, String, String)> {
        if let Some(i) = args.iter().position(|s| s == "quota-guest") {
            return Ok((0, probe(root, profile, &args[i..], pid)?, String::new()));
        }
        if let Some(i) = args.iter().position(|s| Path::new(s) == root.join("cc")) {
            ensure!(
                (profile == "namespace" || barrier_for(profile).is_some()) && args[i + 9] == "-o",
                "wrong gate build"
            );
            let library = scratch_path(root).join("shim-build/gate.so");
            ensure!(Path::new(&args[i + 10]) == library, "wrong gate location");
            fs::write(library, b"abc")?;
            return Ok((0, String::new(), String::new()));
        }
        let i = args
            .iter()
            .position(|s| Path::new(s).ends_with("fixture"))
            .context("missing fixture")?;
        let args = &args[i + 1..];
        let data = Path::new(&args[0]);
        if args.len() == 1 {
            ensure!(data.ends_with("seed-parent/seed"), "unexpected seed");
            fs::create_dir(data)?;
            fs::write(data.join("source.wdb"), b"abc")?;
            fs::File::create(data.join("backup.wdb"))?.set_len(63_074_304)?;
            return Ok((0, tests_local::native_transcript(), String::new()));
        }
        let source = data.join("source.wdb");
        let backup = data.join("backup.wdb");
        let stage = &args[2];
        let op = &args[3];
        let inode = profile == "refill";
        let dest = data.join(format!(
            "{}-{op}.wdb",
            if inode { "failed" } else { "retry" }
        ));
        let row = match stage.as_str() {
            "space-check" | "space-advance" => {
                ensure!(Path::new(&args[1]).is_file(), "missing reopened image");
                let changed = matches!(op.as_str(), "advanced" | "advanced-source");
                ensure!(
                    (op == "advanced-source") == args.get(4).is_some_and(|s| s == "changed"),
                    "wrong revision"
                );
                json!({"phase":format!("space_{op}"),"revision":if changed{213}else{212},"seq":4,"changed":changed,"roots":64,"digests":resource_oracle::digests(4,changed),"live_bytes":1,"peak_bytes":2,"cap_bytes":96*MIB,"file_bytes":63074304,"elapsed_ns":1,"rss_kib":1,"detail":{"fresh_process":true}})
            }
            "space-fail" if !root.join("pressure").exists() => {
                ensure!(op == "backup", "wrong negative control");
                fs::hard_link(&backup, data.join("failed-backup.wdb"))?;
                return Ok((
                    101,
                    String::new(),
                    "Result::unwrap_err() `Ok` CompactionStats".to_owned(),
                ));
            }
            "space-fail" if inode => {
                json!({"stage":"fail","operation":op,"pid":pid,"error":14,"category":"DiskFull","raw":28,"native_operation":"Create","partial_bytes":0,"source_unchanged":true,"backup_unchanged":true,"inventory_unchanged":true})
            }
            "space-fail" => {
                json!({"stage":"fail","operation":op,"pid":pid,"error":14,"category":if profile=="blocks"{"Quota"}else{"DiskFull"},"raw":if profile=="blocks"{122}else{28},"native_operation":"Write","partial_bytes":8*MIB,"source_unchanged":true,"backup_unchanged":true})
            }
            "space-retry" => {
                ensure!(!root.join("pressure").exists(), "missing release");
                if op == "compact" {
                    fs::remove_file(&source)?;
                    fs::hard_link(&backup, &source)?;
                } else {
                    fs::hard_link(&backup, &dest)?;
                }
                if barrier_for(profile).is_some_and(CopyBarrier::fault_journal) {
                    fs::set_permissions(&source, fs::Permissions::from_mode(0o640))?;
                }
                if root.join("damage-retry").try_exists()? {
                    let target = data.join(".wdb-compact-0123456789abcdef0123456789abcdef.tmp");
                    ensure!(target.is_file(), "missing private scratch before retry");
                    fs::write(target, b"changed by retry")?;
                }
                if inode || profile == "cleanup-file" {
                    json!({"stage":"retry","operation":op,"pid":pid,"no_partial":true,"matches_backup":true})
                } else if barrier_for(profile).is_some_and(CopyBarrier::fault_journal) {
                    json!({"stage":"retry","operation":op,"pid":pid,"partial_verified_witnessed":true,"existing_rejected":false,"partial_preserved":true,"matches_backup":true})
                } else {
                    json!({"stage":"retry","operation":op,"pid":pid,"partial_rejected":true,"existing_rejected":op!="compact","partial_preserved":true,"matches_backup":true})
                }
            }
            "space-retire" => {
                if profile == "slot" && op != "compact" {
                    fs::remove_file(data.join(format!("failed-{op}.wdb")))?;
                } else if barrier_for(profile).is_some() && profile != "cleanup-file" {
                    fs::remove_file(
                        data.join(".wdb-compact-0123456789abcdef0123456789abcdef.tmp"),
                    )?;
                }
                if op != "compact" {
                    fs::remove_file(dest)?;
                }
                json!({"stage":"retire","operation":op,"pid":pid,"owned_outputs_removed":true})
            }
            _ => anyhow::bail!("unexpected phase"),
        };
        Ok((
            0,
            format!(
                "{row}\n{}",
                resource_oracle::completion(stage, tests_local::SOURCE)
            ),
            String::new(),
        ))
    }

    pub(super) fn run(req: &Request) -> Result<supervise::Report> {
        let root = req.cwd.as_deref().context("missing root")?;
        // Pre-existing transcript tests use private child scripts. They do
        // not call fixture_context and keep their original dispatch.
        if !is_controller(root) {
            return supervise::run(req);
        }
        let tool = Path::new(&req.argv[0]);
        ensure!(tool.parent() == Some(root), "tool outside replay: {tool:?}");
        let args = &req.argv[1..];
        let profile = fs::read_to_string(root.join("profile"))?;
        if matches!(
            tool.file_name().unwrap().to_str(),
            Some("losetup" | "findmnt")
        ) && matches!(args.first().map(String::as_str), Some("--json"))
        {
            let cleanup = req
                .stdout
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("cleanup-");
            assert_eq!(req.timeout_seconds, if cleanup { 10. } else { 30. });
        }
        let scratch = scratch_path(root);
        let mount = scratch.join("mount");
        let image = scratch.join("image.ext4");
        let attached = root.join("attached");
        let mounted = root.join("mounted");
        let dev = "/dev/loop7";
        let node = scratch.join("block");
        let append = matches!(profile.as_str(), "append" | "retire");
        let linear = if append {
            "0 131072 linear 7:7 0"
        } else {
            "0 1048576 linear 7:7 0"
        };
        let device = if barrier_for(&profile).is_some() || append {
            node.to_str().unwrap()
        } else {
            dev
        };
        let mut exit = 0;
        let mut stderr = String::new();
        let mut pid = 17;
        let mut stdout = String::new();
        match tool.file_name().and_then(OsStr::to_str).unwrap() {
            "uname" => stdout = "fixture-kernel".into(),
            "mkfs.ext4" => {
                ensure!(
                    args.last().map(Path::new) == Some(image.as_path()),
                    "wrong image"
                );
                if matches!(profile.as_str(), "unsupported" | "journal") {
                    exit = 1;
                }
            }
            "losetup" => match args[0].as_str() {
                "--find" => {
                    ensure!(args[3] == image.to_str().unwrap(), "wrong image");
                    fs::write(&attached, [])?;
                    stdout = dev.into();
                }
                "--detach" => {
                    ensure!(args[1] == dev && !mounted.try_exists()?, "wrong detach");
                    fs::remove_file(&attached)?;
                    if profile == "detach-error" {
                        exit = 1;
                    }
                }
                "--json" if profile == "inventory-error" && attached.exists() => {
                    // External retirement is simulated by removing only the
                    // private state files before the next absence query.
                    fs::remove_file(&attached)?;
                    fs::remove_file(&mounted)?;
                    exit = 1;
                }
                "--json" => {
                    stdout = if attached.try_exists()? {
                        json!({"loopdevices":[{"name":dev,"back-file":image}]})
                    } else {
                        json!({"loopdevices":[]})
                    }
                    .to_string()
                }
                _ => anyhow::bail!("unexpected loop request"),
            },
            "dmsetup" => {
                let name = scratch.file_name().unwrap().to_str().unwrap();
                let table = root.join("table");
                let next = root.join("pending");
                match args[0].as_str() {
                    "info" => {
                        ensure!(
                            args.last().unwrap() == &format!("name={name}"),
                            "foreign selection"
                        );
                        if table.exists() {
                            stdout = format!("{name}:wdb-writeback-{name}:253:9");
                        }
                    }
                    "create" => {
                        ensure!(
                            args[2] == name
                                && args[4] == format!("wdb-writeback-{name}")
                                && args[6] == linear,
                            "unexpected initial table"
                        );
                        fs::write(table, &args[6])?;
                    }
                    "table" => {
                        ensure!(args[1] == name, "foreign table");
                        stdout = fs::read_to_string(table)?;
                    }
                    "load" => {
                        ensure!(args[1] == name, "foreign load");
                        fs::write(next, &args[3])?;
                    }
                    "suspend" => ensure!(args[3] == name && next.exists(), "unexpected suspend"),
                    "resume" => {
                        ensure!(args[2] == name, "foreign resume");
                        fs::rename(next, table)?;
                    }
                    "remove" => {
                        ensure!(
                            args[3] == name
                                && !mounted.exists()
                                && fs::read_to_string(&table)? == linear,
                            "invalid removal"
                        );
                        ensure!(profile != "retire", "scripted retirement refusal");
                        fs::remove_file(table)?;
                    }
                    _ => anyhow::bail!("unexpected mapper action"),
                }
            }
            "mknod" => {
                ensure!(
                    Path::new(&args[1]) == node && args[2..] == ["b", "253", "9"],
                    "unowned node"
                );
                fs::write(&node, b"253:9")?;
            }
            "fallocate" if append => ensure!(args[0] == "--keep-size", "unexpected preallocation"),
            "filefrag" if profile == "slot" => {
                let target = Path::new(&args[2]);
                ensure!(
                    args[..2] == ["-v", "-b512"]
                        && target.parent() == Some(mount.join("data").as_path())
                        && target.is_file(),
                    "unexpected slot extent request"
                );
                stdout = "0: 0.. 111: 53448.. 53559: 112: last,eof".into();
            }
            "filefrag" if append => {
                stdout = "0: 0.. 39: 80.. 119: 40:\n1: 40.. 47: 128.. 135: 8: unwritten,last".into()
            }
            "debugfs" => {
                ensure!(
                    args[1] == "stat <8>" && Path::new(&args[2]) == image,
                    "foreign geometry"
                );
                stdout = "Inode: 8 Size: 8192\nEXTENTS:\n(0-1):4-5".to_owned();
            }
            "mount" => {
                ensure!(
                    args[4] == device && Path::new(&args[5]) == mount && attached.try_exists()?,
                    "wrong mount"
                );
                fs::write(&mounted, &args[3])?;
            }
            "findmnt" => {
                if mounted.try_exists()? {
                    stdout=json!({"filesystems":[{"source":device,"target":mount,"fstype":"ext4","options":fs::read_to_string(&mounted)?}]}).to_string();
                } else {
                    exit = 1
                }
            }
            "umount" => {
                ensure!(Path::new(&args[0]) == mount, "wrong unmount");
                fs::remove_file(&mounted)?;
                if profile == "unmount-error" {
                    fs::remove_file(&attached)?;
                    exit = 1;
                }
            }
            "setquota" => {
                ensure!(
                    args[1] == if profile == "blocks" { "0" } else { "73" }
                        && Path::new(&args[6]) == mount,
                    "wrong quota target"
                );
            }
            "setpriv" if profile == "append" && !args.iter().any(|s| s == "quota-guest") => {
                ensure!(
                    args[8] == "--no-new-privs" && Path::new(&args[9]) == scratch.join("fixture"),
                    "wrong append transcript"
                );
                return supervise::run(req);
            }
            "setpriv"
                if barrier_for(&profile).is_some()
                    || matches!(
                        profile.as_str(),
                        "namespace" | "blocks" | "refill" | "worker"
                    ) =>
            {
                let seq = req
                    .stdout
                    .file_stem()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .strip_prefix("quota-")
                    .unwrap()
                    .parse::<u32>()?;
                pid = 1_000_000 + seq;
                (exit, stdout, stderr) = maintenance(root, &profile, args, pid)?;
            }
            "setpriv" => {
                if let Some(i) = args.iter().position(|s| s == "quota-guest") {
                    ensure!(
                        Path::new(&args[i + 2]) == mount.join("data") && args[i + 3] == "73",
                        "unexpected probe"
                    );
                    stdout=json!({"pid":17,"mode":args[i+1],"identity":quota_oracle::identity(73),"global_free_bytes":32*MIB,"available_bytes":32*MIB,"errno":122,"written":4096,"ceiling":CHUNK,"fsynced_bytes":4096,"removed":true}).to_string();
                } else {
                    exit = 1;
                }
            }
            other => anyhow::bail!("unexpected transcript tool {other}"),
        }
        fs::write(&req.stdout, &stdout)?;
        fs::write(&req.stderr, &stderr)?;
        Ok(supervise::Report {
            pid: Some(pid),
            stderr_bytes: stderr.len() as u64,
            returncode: Some(exit),
            cleanup_verified: true,
            stdout_bytes: stdout.len() as u64,
            ..Default::default()
        })
    }
}

// Simulate an observed cancellation at finalization without signalling a
// process. An actual cancellation always takes precedence over the fixture.
#[cfg(all(test, target_os = "linux"))]
fn stopped(campaign: &Campaign<'_>) -> bool {
    campaign.cancelled() || campaign.evidence["offline_cancel"] == true
}

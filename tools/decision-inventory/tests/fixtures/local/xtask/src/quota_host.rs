#[cfg(all(test, target_os = "linux"))]
mod tests_local {
    use super::*;
    use crate::support::Scratch as Temp;

    const SOURCE: &str = "0123456789abcdef0123456789abcdef01234567";
    const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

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
            source_binding(&mut bad, SOURCE).unwrap_err().to_string(),
            "source differs from requested commit: b"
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
        ]
        .into_iter()
        .enumerate()
        {
            let output = root.join(n.to_string());
            let campaign = Campaign::detached(&run, &output, "offline status")?;
            fs::write(output.join("proof"), b"abc")?;
            let result = match outcome {
                "ok" => Ok(()),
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
            if outcome == "bad-inventory" {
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
        guest.normal(&mut calls, SOURCE, false)?;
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

    fn native_transcript() -> String {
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
        guest.maintenance(&mut calls, SOURCE, Space::InodeQuota, &seed, None)?;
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

    fn controller(profile: &str) -> Result<Value> {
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
        let opts = Options {
            fixture: root.join("fixture"),
            source: SOURCE.into(),
            output: output.clone(),
            probe_only: matches!(profile, "probe" | "unsupported"),
            maintenance: matches!(profile, "inode" | "quota" | "journal"),
            inode_quota: profile == "quota",
            inode_enospc: profile == "inode",
            namespace_enospc: false,
            writeback: profile == "journal",
            copy_barrier: (profile == "journal").then_some(CopyBarrier::FileMetadata),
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
        if matches!(profile, "inode" | "quota" | "journal") {
            assert!(result.is_err());
        } else {
            assert!(result.is_ok(), "{result:?}");
        }
        let evidence: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(evidence["cleanup"]["verified"], true, "{result:?}");
        assert_eq!(evidence["cleanup"]["mount_absent"], true);
        assert_eq!(evidence["cleanup"]["loops_absent"], true);
        assert!(!scratch_path(root).try_exists()?);
        assert_eq!(evidence["kernel"], "fixture-kernel");
        assert_eq!(
            evidence["image_bytes"],
            if matches!(profile, "inode" | "quota" | "journal") {
                512 * MIB
            } else {
                64 * MIB
            }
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
// memory and never launches any executable from a controller transcript.
fn fixture_context(root: &Path, _: &str) -> Result<Run> {
    ensure!(simulated::is_controller(root), "outside quota replay");
    Ok(tests_local::context(root))
}
fn fixture_source(c: &mut Campaign<'_>, source: &str) -> Result<BTreeMap<String, String>> {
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
fn dummy_uid() -> Result<u32> {
    Ok(73)
}
fn fixture_directory(path: &Path, uid: u32) -> Result<()> {
    ensure!(uid == 73, "unexpected guest");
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
        let scratch = scratch_path(root);
        let mount = scratch.join("mount");
        let image = scratch.join("image.ext4");
        let attached = root.join("attached");
        let mounted = root.join("mounted");
        let dev = "/dev/loop7";
        let mut exit = 0;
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
            "mount" => {
                ensure!(
                    args[4] == dev && Path::new(&args[5]) == mount && attached.try_exists()?,
                    "wrong mount"
                );
                fs::write(&mounted, &args[3])?;
            }
            "findmnt" => {
                if mounted.try_exists()? {
                    stdout=json!({"filesystems":[{"source":dev,"target":mount,"fstype":"ext4","options":fs::read_to_string(&mounted)?}]}).to_string();
                } else {
                    exit = 1
                }
            }
            "umount" => {
                ensure!(Path::new(&args[0]) == mount, "wrong unmount");
                fs::remove_file(&mounted)?;
            }
            "setquota" => {
                ensure!(
                    args[1] == "73" && Path::new(&args[6]) == mount,
                    "wrong quota target"
                );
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
        fs::write(&req.stderr, [])?;
        Ok(supervise::Report {
            pid: Some(17),
            returncode: Some(exit),
            cleanup_verified: true,
            stdout_bytes: stdout.len() as u64,
            ..Default::default()
        })
    }
}

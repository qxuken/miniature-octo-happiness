#[cfg(all(test, target_os = "linux"))]
mod tests_local {
    use super::*;
    use CopyBarrier::*;
    use Space::*;

    #[test]
    fn barriers_distinguish_data_offsets_live_names_and_remount_outcomes() {
        // Barrier, selector, byte offset, live scratch, replacement after remount.
        for (barrier, name, offset, scratch, replacement) in [
            (Data, "data", Some(0), None, false),
            (Slot, "slot", Some(4096), None, false),
            (Witness, "witness", Some(12288), None, false),
            (FileMetadata, "file-metadata", None, None, false),
            (
                ExchangeDirectory,
                "exchange-directory",
                None,
                Some("original"),
                false,
            ),
            (
                ReplacementFile,
                "replacement-file",
                None,
                Some("original"),
                true,
            ),
            (
                CleanupDirectory,
                "cleanup-directory",
                None,
                Some("absent"),
                true,
            ),
            (CleanupFile, "cleanup-file", None, Some("absent"), true),
        ] {
            assert_eq!(barrier.name(), name);
            assert_eq!(barrier.offset(), offset);
            assert_eq!(barrier.live_scratch(), scratch);
            assert_eq!(barrier.remount_keeps_replacement(), replacement);
            let fault = Writeback(barrier);
            assert_eq!(fault.fault_journal(), offset.is_none());
            let profile = if name == "data" {
                "writeback".to_owned()
            } else {
                format!("writeback-{name}")
            };
            assert_eq!(fault.profile(), profile);
            assert_eq!((fault.errno(), fault.category()), (5, "Other"));
        }
        for (fault, profile, errno, category) in [
            (Quota, "quota", 122, "Quota"),
            (InodeQuota, "inode-quota", 122, "Quota"),
            (Enospc, "enospc", 28, "DiskFull"),
            (InodeEnospc, "inode-enospc", 28, "DiskFull"),
        ] {
            assert_eq!(
                (fault.profile(), fault.errno(), fault.category()),
                (profile, errno, category)
            );
        }
    }

    #[test]
    fn loop_inventory_requires_every_owner_in_order_and_exact_mount_identity() {
        let image = Path::new("/fixture/disk.ext4");
        let first = json!({"name":"/dev/loop9", "back-file":image});
        let second = json!({"name":"/dev/loop2", "back-file":image});
        let other = json!({"name":"/dev/loop5", "back-file":"/fixture/disk.ext4.copy"});
        let inventory = json!({"loopdevices":[first,second,other]});
        assert_eq!(
            owned_loops(&inventory.to_string(), image).ok(),
            Some(vec!["/dev/loop9".to_owned(), "/dev/loop2".to_owned()])
        );
        let malformed = json!({"loopdevices":[first,{"name":"/dev/loop1"}]});
        assert_eq!(
            owned_loops(&malformed.to_string(), image)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("loop backing path")
        );
        let point = Path::new("/fixture/mnt");
        let device = "/dev/loop9";
        let row = json!({"target":point,"source":device,"fstype":"ext4"});
        let mounts = json!({"filesystems":[row]});
        assert_eq!(
            exact_mount(&mounts.to_string(), point, device).ok(),
            Some(row.clone())
        );
        for invalid in [json!({"filesystems":[]}), json!({"filesystems":[row,row]})] {
            assert_eq!(
                exact_mount(&invalid.to_string(), point, device)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("one exact mount required")
            );
        }
    }

    #[test]
    fn identity_probe_needs_headroom_in_both_space_measurements() {
        let limit = 16 * 1024 * 1024;
        let good = json!({"mode":"identity","pid":7,"identity":identity(73),
            "global_free_bytes":limit+1,"available_bytes":limit+1});
        let verify = |row: &Value| verify_probe(row, 73, "identity", CHUNK, Quota);
        assert!(verify(&good).is_ok());
        for field in ["available_bytes", "global_free_bytes"] {
            let mut bad = good.clone();
            bad[field] = json!(limit);
            assert_eq!(
                verify(&bad).err().map(|e| e.to_string()).as_deref(),
                Some("global data headroom too low to isolate the limit")
            );
            bad[field] = Value::Null;
            assert_eq!(
                verify(&bad).err().map(|e| e.to_string()),
                Some(format!("non-integer or missing {field}"))
            );
        }
    }

    fn check(mode: &str, space: Space, row: Value) {
        let source = "test-build";
        let done = json!({"complete":true,"profile":mode,"source_id":source,"features":4,"abi":1,"format":2});
        let label = row["operation"].as_str().unwrap();
        let rows = [row.clone(), done];
        let verify = |pid| maintenance(&rows, mode, label, source, space, pid);
        assert_eq!(verify(17).ok(), Some(&row), "{space:?} {row}");
        assert_eq!(
            verify(18).err().map(|e| e.to_string()).as_deref(),
            Some("wrong maintenance status, disposition, PID or kernel classification")
        );
    }

    #[test]
    fn publish_requires_compaction_after_global_inode_exhaustion() {
        let row = json!({"stage":"publish","operation":"compact","pid":17,"before_bytes":66_154_496,
            "after_bytes":63_074_304,"matches_backup":true,"scratch_removed":true});
        check("space-publish", InodeEnospc, row.clone());
        let rows = [
            row,
            resource_oracle::completion("space-publish", "test-build"),
        ];
        for (space, op) in [(InodeQuota, "compact"), (InodeEnospc, "restore")] {
            assert_eq!(
                maintenance(&rows, "space-publish", op, "test-build", space, 17)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("unknown maintenance mode")
            );
        }
    }

    #[test]
    fn copy_errors_distinguish_creation_partial_writes_and_post_exchange_state() {
        check(
            "space-fail",
            Quota,
            json!({
                "stage":"fail","operation":"backup","pid":17,"raw":122,"category":"Quota","error":14,
                "native_operation":"Write","partial_bytes":1_048_576,"source_unchanged":true,"backup_unchanged":true
            }),
        );
        check(
            "space-fail",
            InodeQuota,
            json!({
                "stage":"fail","operation":"backup","pid":17,"raw":122,"category":"Quota","error":14,
                "native_operation":"Create","partial_bytes":0,"source_unchanged":true,
                "backup_unchanged":true,"inventory_unchanged":true
            }),
        );
        for (barrier, operation, error) in [
            (Data, "restore", 14),
            (Slot, "restore", 15),
            (Slot, "compact", 14),
        ] {
            check(
                "space-fail",
                Writeback(barrier),
                json!({
                    "stage":"fail","operation":operation,"pid":17,"raw":5,"category":"Other","error":error,
                    "native_operation":"Sync","partial_bytes":63_074_304,"source_unchanged":true,"backup_unchanged":true
                }),
            );
        }
        for (barrier, scratch) in [
            (ExchangeDirectory, "original"),
            (CleanupDirectory, "absent"),
        ] {
            check(
                "space-fail",
                Writeback(barrier),
                json!({
                    "stage":"fail","operation":"compact","pid":17,"raw":5,"category":"Other","error":15,
                    "native_operation":"Sync","source_matches_backup":true,"scratch":scratch,"backup_unchanged":true
                }),
            );
        }
    }

    #[test]
    fn retry_must_name_the_correct_partial_disposition() {
        for (space, key) in [
            (Writeback(Data), "partial_rejected"),
            (Writeback(Witness), "partial_verified_unwitnessed"),
            (Writeback(FileMetadata), "partial_verified_witnessed"),
        ] {
            check(
                "space-retry",
                space,
                json!({
                    "stage":"retry","operation":"compact","pid":17,(key):true,
                    "partial_preserved":true,"matches_backup":true,"existing_rejected":false
                }),
            );
        }
        for space in [InodeQuota, Writeback(CleanupFile)] {
            check(
                "space-retry",
                space,
                json!({
                    "stage":"retry","operation":"compact","pid":17,"no_partial":true,"matches_backup":true
                }),
            );
        }
        check(
            "space-retire",
            Enospc,
            json!({"stage":"retire","operation":"backup","pid":17,"owned_outputs_removed":true}),
        );
    }

    #[test]
    fn probe_receipts_must_match_the_requested_mode() {
        for (mode, space, mut row, expected_error) in [
            (
                "fill",
                Quota,
                json!({"errno":122,"written":1,"ceiling":CEILING}),
                None,
            ),
            (
                "inode-fill",
                InodeQuota,
                json!({"errno":122,"fsynced_bytes":4096,"global_free_inodes":20}),
                None,
            ),
            (
                "inode-exhaust",
                InodeEnospc,
                json!({"errno":28,"fsynced_bytes":4096,"global_free_inodes":0,"created":23}),
                None,
            ),
            (
                "fill-inode-ballast",
                Enospc,
                json!({"errno":28,"create_errno":28,"global_free_inodes":0,"written":32*MIB,"ceiling":CEILING}),
                None,
            ),
            (
                "inode-release",
                InodeEnospc,
                json!({"removed":true,"before_free_inodes":0,"global_free_inodes":1}),
                None,
            ),
            ("headroom", Quota, json!({"released_bytes":8*MIB}), None),
            ("remove", Quota, json!({"removed":true}), None),
            (
                "write-control",
                Quota,
                json!({"fsynced_bytes":4095}),
                Some("same-UID fsynced success required"),
            ),
            ("write-control", Quota, json!({"fsynced_bytes":4096}), None),
            ("identity", Quota, json!({}), None),
            ("install-seed", Quota, json!({}), None),
            (
                "unknown",
                Quota,
                json!({"errno":122,"written":1,"ceiling":CEILING}),
                Some("unknown guest probe mode"),
            ),
        ] {
            row["mode"] = json!(mode);
            row["pid"] = json!(7);
            row["identity"] = identity(73);
            row["global_free_bytes"] = json!(32 * MIB);
            row["available_bytes"] = if space == Enospc {
                json!(0)
            } else {
                json!(32 * MIB)
            };
            assert_eq!(
                verify_probe(&row, 73, mode, CEILING, space)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                expected_error,
                "{mode}"
            );
        }
    }
}

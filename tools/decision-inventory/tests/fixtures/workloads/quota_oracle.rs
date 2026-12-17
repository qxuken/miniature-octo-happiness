#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn copy_barriers_keep_their_distinct_publication_and_recovery_contracts() {
        use CopyBarrier::*;
        for (barrier, label, offset, scratch, synced, after_restart) in [
            (Data, "data", Some(0), None, false, false),
            (Slot, "slot", Some(4096), None, false, false),
            (Witness, "witness", Some(12288), None, false, false),
            (FileMetadata, "file-metadata", None, None, false, false),
            (
                ExchangeDirectory,
                "exchange-directory",
                None,
                Some("original"),
                false,
                false,
            ),
            (
                ReplacementFile,
                "replacement-file",
                None,
                Some("original"),
                true,
                true,
            ),
            (
                CleanupDirectory,
                "cleanup-directory",
                None,
                Some("absent"),
                false,
                true,
            ),
            (
                CleanupFile,
                "cleanup-file",
                None,
                Some("absent"),
                true,
                true,
            ),
        ] {
            let profile = Space::Writeback(barrier);
            assert_eq!(barrier.name(), label);
            assert_eq!(barrier.offset(), offset);
            assert_eq!(barrier.live_scratch(), scratch);
            assert_eq!(barrier.published_file_sync(), synced);
            assert_eq!(barrier.remount_keeps_replacement(), after_restart);
            assert_eq!(profile.fault_journal(), offset.is_none());
            let expected = if barrier == Data {
                "writeback".to_string()
            } else {
                format!("writeback-{label}")
            };
            assert_eq!(profile.profile(), expected);
            assert_eq!(profile.category(), "Other");
            assert_eq!(profile.errno(), 5);
        }
        for (profile, name, code, create) in [
            (Space::Quota, "quota", 122, false),
            (Space::Enospc, "enospc", 28, false),
            (Space::InodeQuota, "inode-quota", 122, true),
            (Space::InodeEnospc, "inode-enospc", 28, true),
        ] {
            assert_eq!(profile.errno(), code);
            assert_eq!(profile.profile(), name);
            assert_eq!(profile.fails_at_create(), create);
            assert_eq!(
                profile.category(),
                if code == 28 { "DiskFull" } else { "Quota" }
            );
        }
    }
}

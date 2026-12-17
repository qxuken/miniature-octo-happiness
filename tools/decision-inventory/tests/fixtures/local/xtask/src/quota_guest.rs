#[cfg(all(test, target_os = "linux"))]
mod tests_local {
    use super::*;

    const STATUS: &str = "\
Uid: 73 73 73 73
Gid: 73 73 73 73
Groups:
NoNewPrivs: 1
CapInh: 0000
CapPrm: 0000
CapEff: 0000
CapBnd: 0000
CapAmb: 0000
";

    fn accepted() {
        let expected = json!({
            "uid":73, "uids":[73,73,73,73], "gids":[73,73,73,73],
            "groups":[], "no_new_privs":1,
            "caps":{"CapInh":0,"CapPrm":0,"CapEff":0,"CapBnd":0,"CapAmb":0}
        });
        assert_eq!(
            identity(STATUS, 73).map_err(|e| e.to_string()),
            Ok(expected)
        );
    }

    #[test]
    fn identity_needs_both_credential_rows_and_all_four_ids() {
        accepted();
        for key in ["Gid", "Uid"] {
            let row = format!("{key}: 73 73 73 73");
            for values in ["73 73 73 74", "73 73 73"] {
                let bad = STATUS.replace(&row, &format!("{key}: {values}"));
                assert_eq!(
                    identity(&bad, 73).err().map(|e| e.to_string()).as_deref(),
                    Some("guest UID/GID mismatch")
                );
            }
            assert_eq!(
                identity(&STATUS.replace(&row, ""), 73)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("missing credentials")
            );
            assert!(identity(&STATUS.replace(&row, &format!("{key}: x")), 73).is_err());
        }
    }

    #[test]
    fn identity_checks_each_capability_and_requires_empty_groups() {
        accepted();
        for key in ["CapPrm", "CapInh", "CapEff", "CapBnd", "CapAmb"] {
            let row = format!("{key}: 0000");
            let bad = STATUS.replace(&row, &format!("{key}: 001f"));
            assert_eq!(
                identity(&bad, 73).err().map(|e| e.to_string()).as_deref(),
                Some("guest capabilities not empty")
            );
            assert_eq!(
                identity(&STATUS.replace(&row, ""), 73)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("missing guest capability")
            );
        }
        for bad in [
            STATUS.replace("Groups:", "Groups: 73"),
            STATUS.replace("NoNewPrivs: 1", "NoNewPrivs: 0"),
        ] {
            assert_eq!(
                identity(&bad, 73).err().map(|e| e.to_string()).as_deref(),
                Some("guest groups/no-new-privs boundary missing")
            );
        }
    }

    #[test]
    fn guest_mode_names_match_the_controller_protocol() {
        for (mode, expected) in [
            (Mode::Identity, "identity"),
            (Mode::Fill, "fill"),
            (Mode::InodeFill, "inode-fill"),
            (Mode::InodeExhaust, "inode-exhaust"),
            (Mode::FillInodeBallast, "fill-inode-ballast"),
            (Mode::InodeRelease, "inode-release"),
            (Mode::Remove, "remove"),
            (Mode::WriteControl, "write-control"),
            (Mode::Headroom, "headroom"),
            (Mode::InstallSeed, "install-seed"),
        ] {
            assert_eq!(mode.name(), expected);
            assert_eq!(Mode::from_str(expected, false), Ok(mode));
        }
    }
}

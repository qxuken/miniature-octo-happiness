#[cfg(all(test, target_os = "linux"))]
mod tests_local {
    use super::*;

    pub(super) const STATUS: &str = "\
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

    struct Mount {
        _temp: crate::support::Scratch,
        data: PathBuf,
        inodes: PathBuf,
    }
    impl Mount {
        fn new() -> Result<Self> {
            let temp = crate::support::Scratch::new(&std::env::temp_dir(), "quota-guest")?;
            let data = temp.path().join("data");
            let inodes = temp.path().join("inode-ballast");
            fs::create_dir(&data)?;
            fs::create_dir(&inodes)?;
            Ok(Self {
                _temp: temp,
                data,
                inodes,
            })
        }
        fn invoke(&self, mode: Mode, ceiling: u64, seed: Option<PathBuf>) -> Result<Value> {
            ROW.take();
            ACTIVE.set(true);
            let result = run(Options {
                mode,
                directory: self.data.clone(),
                uid: 73,
                ceiling,
                seed,
            });
            ACTIVE.set(false);
            result?;
            let row = ROW.take().context("guest result")?;
            assert_eq!(row["mode"], mode.name());
            assert_eq!(row["pid"], std::process::id());
            assert_eq!(row["identity"], quota_oracle::identity(73));
            Ok(row)
        }
        fn probe(&self, mode: Mode) -> Value {
            let row = self.invoke(mode, CHUNK, None);
            assert_eq!(
                row.as_ref().err().map(|e| format!("{e:#}")),
                None,
                "{mode:?}"
            );
            row.unwrap()
        }
    }

    #[test]
    fn offline_ballast_and_control_report_durable_private_files() -> Result<()> {
        let mount = Mount::new()?;
        let ballast = mount.data.join("ballast");
        for ceiling in [CHUNK - 1, CEILING + 1] {
            assert_eq!(
                mount
                    .invoke(Mode::Fill, ceiling, None)
                    .unwrap_err()
                    .to_string(),
                "ballast ceiling out of bounds"
            );
        }
        assert_eq!(mount.probe(Mode::Identity)["global_free_bytes"], 32 * MIB);
        let row = mount.probe(Mode::Fill);
        assert_eq!(row["written"], 4096);
        assert_eq!(row["errno"], libc::EDQUOT);
        assert_eq!(row["ceiling"], CHUNK);
        assert_eq!(fs::read(&ballast)?, vec![0x5a; 4096]);
        assert_eq!(
            mount
                .invoke(Mode::Headroom, CHUNK, None)
                .unwrap_err()
                .to_string(),
            "owned ballast too small"
        );
        OpenOptions::new()
            .write(true)
            .open(&ballast)?
            .set_len(CHUNK + 4096)?;
        assert_eq!(mount.probe(Mode::Headroom)["released_bytes"], CHUNK);
        assert_eq!(fs::metadata(&ballast)?.len(), 4096);
        assert_eq!(mount.probe(Mode::Remove)["removed"], true);
        assert!(!ballast.try_exists()?);
        assert_eq!(mount.probe(Mode::WriteControl)["fsynced_bytes"], 4096);
        assert!(!mount.data.join("calibration-control").try_exists()?);
        Ok(())
    }

    #[test]
    fn offline_inode_denials_and_release_are_distinct() -> Result<()> {
        let m = Mount::new()?;
        let row = m.probe(Mode::InodeFill);
        assert_eq!(row["errno"], libc::EDQUOT);
        assert_eq!(row["global_free_inodes"], 3);
        assert_eq!(row["fsynced_bytes"], 4096);
        assert_eq!(fs::read(m.data.join("ballast"))?, vec![0x5a; 4096]);
        let row = m.probe(Mode::InodeExhaust);
        assert_eq!(row["created"], 3);
        assert_eq!(row["global_free_inodes"], 0);
        assert_eq!(row["errno"], libc::ENOSPC);
        assert_eq!(row["fsynced_bytes"], 4096);
        assert_eq!(fs::read_dir(&m.inodes)?.count(), 3);
        assert_eq!(fs::read(m.inodes.join("slot"))?, vec![0x5a; 4096]);
        let released = m.probe(Mode::InodeRelease);
        assert_eq!(released["removed"], true);
        assert_eq!(released["before_free_inodes"], 0);
        assert_eq!(released["global_free_inodes"], 1);
        assert!(!m.inodes.join("slot").try_exists()?);
        Ok(())
    }

    #[test]
    fn offline_inode_tail_must_fit_an_existing_empty_file() -> Result<()> {
        for tail in [0, 4096, 65537] {
            let m = Mount::new()?;
            m.probe(Mode::InodeExhaust);
            fs::write(m.data.join("available"), tail.to_string())?;
            if tail > 65536 {
                assert_eq!(
                    m.invoke(Mode::FillInodeBallast, CHUNK, None)
                        .unwrap_err()
                        .to_string(),
                    "unexpected ballast headroom"
                );
                continue;
            }
            let row = m.probe(Mode::FillInodeBallast);
            assert_eq!(row["tail_bytes"], tail);
            assert_eq!(row["written"], 4096 + tail);
            assert_eq!(row["errno"], libc::ENOSPC);
            assert_eq!(row["create_errno"], libc::ENOSPC);
            assert_eq!(row["global_free_inodes"], 0);
            assert_eq!(row["available_bytes"], 0);
            assert_eq!(
                fs::read(m.inodes.join("ballast-1"))?,
                vec![0xa7; tail as usize]
            );
        }
        Ok(())
    }

    #[test]
    fn offline_seed_installation_binds_both_names_sizes_and_contents() -> Result<()> {
        let m = Mount::new()?;
        let mut expected = BTreeMap::new();
        for (name, bytes) in [("source.wdb", 60 * MIB + 1), ("backup.wdb", 64 * MIB)] {
            let path = m.inodes.join(name);
            let mut image = File::create(&path)?;
            image.write_all(name.as_bytes())?;
            image.set_len(bytes)?;
            drop(image);
            expected.insert(name, json!({"bytes":bytes,"sha256":sha(&path)?}));
        }
        let row = m.invoke(Mode::InstallSeed, CHUNK, Some(m.inodes.clone()))?;
        assert_eq!(row["installed"], json!(expected));
        for (name, entry) in expected {
            assert_eq!(entry["sha256"], sha(&m.data.join(name))?);
        }
        Ok(())
    }

    #[test]
    fn offline_inode_tail_rejects_an_unexpected_free_inode() -> Result<()> {
        let m = Mount::new()?;
        m.probe(Mode::InodeExhaust);
        fs::write(m.data.join("available"), "0")?;
        fs::write(m.inodes.join("allow-create"), [])?;
        let error = m.invoke(Mode::FillInodeBallast, CHUNK, None).unwrap_err();
        assert_eq!(error.to_string(), "exclusive create unexpectedly succeeded");
        assert!(m.inodes.join("calibration-inode").is_file());
        Ok(())
    }

    #[test]
    fn offline_unexpected_creates_retire_the_candidate_and_bad_seeds_stay_uninstalled() -> Result<()>
    {
        for mode in [Mode::InodeFill, Mode::InodeExhaust] {
            let m = Mount::new()?;
            for dir in [&m.data, &m.inodes] {
                fs::write(dir.join("allow-create"), [])?;
            }
            let error = m.invoke(mode, CHUNK, None).unwrap_err().to_string();
            assert!(
                error.ends_with("inode limit failed to reject file creation"),
                "{error}"
            );
            for dir in [&m.data, &m.inodes] {
                assert!(!dir.join("calibration-inode").try_exists()?);
            }
        }
        let m = Mount::new()?;
        assert_eq!(
            m.invoke(Mode::InstallSeed, CHUNK, None)
                .unwrap_err()
                .to_string(),
            "seed required"
        );
        File::create(m.inodes.join("source.wdb"))?.set_len(60 * MIB)?;
        assert_eq!(
            m.invoke(Mode::InstallSeed, CHUNK, Some(m.inodes.clone()))
                .unwrap_err()
                .to_string(),
            "unowned/bad seed"
        );
        assert!(!m.data.join("source.wdb").try_exists()?);
        Ok(())
    }
}

// Only the private trace copy calls these adapters. No account, filesystem
// limits or global process state are changed. Writes stop after one block.
thread_local! {
    static ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ROW: std::cell::RefCell<Option<Value>> = const { std::cell::RefCell::new(None) };
}
fn status(dir: &Path) -> Result<String> {
    ensure!(
        ACTIVE.get() && dir.ends_with("data"),
        "outside guest replay"
    );
    Ok(tests_local::STATUS.into())
}
trait GuestOwner {
    fn who(&self) -> u32;
}
impl GuestOwner for fs::Metadata {
    fn who(&self) -> u32 {
        if ACTIVE.get() { 73 } else { self.uid() }
    }
}
fn capture(value: Value) {
    assert!(ROW.replace(Some(value)).is_none());
}
struct Inodes {
    f_ffree: u64,
}
fn stats(data: &Path) -> Result<Inodes> {
    let dir = data.with_file_name("inode-ballast");
    Ok(Inodes {
        f_ffree: if dir.join("slot").try_exists()? {
            0
        } else if dir.join("ballast-1").try_exists()? {
            1
        } else {
            3
        },
    })
}
fn create(path: &Path) -> io::Result<File> {
    if path.ends_with("calibration-inode") && !path.with_file_name("allow-create").try_exists()? {
        return Err(io::Error::from_raw_os_error(
            if path.ends_with("data/calibration-inode") {
                libc::EDQUOT
            } else {
                libc::ENOSPC
            },
        ));
    }
    output(path)
}
fn feed(file: &mut File, ceiling: u64) -> Result<(u64, Option<i32>)> {
    let inode = file.metadata()?.len() != 0;
    let (written, err) = fill(file, ceiling.min(4096))?;
    ensure!(err.is_none(), "fixture write failed");
    Ok((
        written,
        Some(if inode { libc::ENOSPC } else { libc::EDQUOT }),
    ))
}
fn avail(data: &Path) -> Result<(u64, u64, u64)> {
    let input = data.join("available");
    let free = if input.try_exists()? {
        let used = fs::metadata(data.with_file_name("inode-ballast/ballast-1"))?.len();
        fs::read_to_string(input)?
            .parse::<u64>()?
            .checked_sub(used)
            .context("tail overrun")?
    } else {
        32 * MIB
    };
    Ok((64 * MIB, free, free))
}

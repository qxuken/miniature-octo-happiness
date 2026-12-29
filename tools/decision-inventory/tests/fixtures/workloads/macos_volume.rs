#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[test]
    fn private_image_geometry_has_inclusive_capacity_bounds_and_exact_blocks() {
        let mut volume = Volume {
            device: "fixture".into(),
            mount: "owned".into(),
            filesystem: "apfs".into(),
            capacity: SIZE,
            available: SIZE,
            block: BLOCK,
        };
        assert!(volume.admit_private().is_ok());
        assert_eq!(
            volume.evidence(),
            json!({"device":"fixture","mount":"owned","filesystem":"apfs","total_bytes":SIZE,"free_before":SIZE,"allocation_unit_bytes":4096})
        );
        volume.available = 0;
        volume.capacity = SIZE / 2;
        assert!(volume.admit_private().is_ok());
        for (capacity, free, unit, filesystem) in [
            (SIZE / 2 - 1, 0, BLOCK, "apfs"),
            (SIZE + 1, 0, BLOCK, "apfs"),
            (SIZE, SIZE + 1, BLOCK, "apfs"),
            (SIZE, 0, BLOCK * 2, "apfs"),
            (SIZE, 0, BLOCK, "other"),
        ] {
            volume.capacity = capacity;
            volume.available = free;
            volume.block = unit;
            volume.filesystem = filesystem.into();
            assert!(volume.admit_private().is_err());
        }
    }

    #[test]
    fn backing_stat_describes_the_host_separately_from_an_owned_image() {
        let root = Scratch::new(&std::env::temp_dir(), "host-stat").unwrap();
        let volume = stat(root.path()).unwrap();
        let evidence = host_volume(root.path()).unwrap();
        assert_eq!(evidence["device"], volume.device);
        assert_eq!(evidence["mount"], volume.mount);
        assert_eq!(evidence["filesystem"], "apfs");
        assert_eq!(evidence["total_bytes"], volume.capacity);
        assert_eq!(evidence["allocation_unit_bytes"], volume.block);
        // The host has at least twice the permitted private image size.
        assert!(space(root.path()).is_err());
    }
}
// Inputs to the real attachment, ownership, remount and cleanup logic.
// No device commands or native filesystem queries run here.
use crate::trace_process::Report;

fn stat(dir: &Path) -> Result<Volume> {
    ensure!(
        !dir.ends_with("refused-host/apfs-exhaustion"),
        "fixture host refused"
    );
    if !dir.ends_with("apfs-exhaustion") && !dir.components().any(|c| c.as_os_str() == "volume") {
        return real(dir);
    }
    let mount = if dir.ends_with("data") {
        dir.parent().unwrap()
    } else {
        dir
    };
    let attached = mount.ends_with("mount") && mount.with_file_name("attached").try_exists()?;
    let host = 4 * SIZE;
    Ok(Volume {
        device: if attached {
            "/dev/disk91s1"
        } else {
            "/dev/disk90s1"
        }
        .into(),
        mount: mount.to_string_lossy().into_owned(),
        filesystem: "apfs".into(),
        capacity: if attached { SIZE } else { host },
        available: if attached {
            if dir.join("full").exists() {
                0
            } else {
                SIZE / 2
            }
        } else {
            host
        },
        block: BLOCK,
    })
}

fn execute(
    argv: Vec<OsString>,
    cwd: &Path,
    label: &str,
    _: &BTreeMap<OsString, OsString>,
    _: &mut Vec<Value>,
    _: bool,
) -> Result<Report> {
    let root = cwd.parent().unwrap();
    ensure!(root.ends_with("volume"));
    match label {
        "images" => {
            ensure!(argv == cmd([HDIUTIL, "info", "-plist"]));
            fs::write(cwd.join("images.stdout"), "fixture")?;
        }
        "parse" => {
            ensure!(argv[0] == PLUTIL && fs::read(cwd.join("images.stdout"))? == b"fixture");
            let mut rows = vec![json!({"image-path":"unrelated"})];
            let fresh = root.join("first-query");
            let followup = root.join("changed-query");
            let second = followup.is_file() && fresh.is_file();
            if followup.is_file() && !second {
                fs::File::create_new(&fresh)?;
            }
            if second {
                ensure!(fs::read(&followup)? != b"error", "fixture inventory failed");
            } else if root.join("attached").try_exists()? {
                let wrong = root
                    .parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("geometry")
                    .exists();
                rows.push(
                    json!({"image-path":root.join("owned.dmg"),"blocksize":BLOCK,
                    "blockcount":if wrong {1}else{SIZE/BLOCK},"system-entities":[
                        {"content-hint":"GUID_partition_scheme","dev-entry":"/dev/disk91"},
                        {"mount-point":root.join("mount"),"dev-entry":"/dev/disk91s1"}]}),
                );
            }
            fs::write(
                cwd.join("parse.stdout"),
                serde_json::to_vec(&json!({"images":rows}))?,
            )?;
        }
        _ => anyhow::bail!("unknown inventory step"),
    }
    Ok(Report {
        exit: Some(0),
        cleanup_verified: true,
        ..Default::default()
    })
}
fn call(
    proof: &mut Value,
    output: &Path,
    argv: Vec<OsString>,
    cwd: &Path,
    label: &str,
    _: &BTreeMap<OsString, OsString>,
    _: bool,
) -> Result<Report> {
    ensure!(cwd == output.join("volume") && argv[0] == HDIUTIL);
    let image = cwd.join("owned.dmg");
    let active = cwd.join("attached");
    match argv[1].to_str().unwrap() {
        "create" => match proof["create_error"].as_str() {
            Some("absent") => anyhow::bail!("image creation refused"),
            Some("directory") => {
                fs::create_dir(image)?;
                anyhow::bail!("image path obstructed");
            }
            _ => {
                fs::File::create_new(image)?;
            }
        },
        "attach" => {
            ensure!(image.is_file() && argv.last().unwrap() == image.as_os_str());
            fs::File::create_new(active)?;
        }
        "detach" => {
            ensure!(argv[2] == "/dev/disk91");
            ensure!(
                !output.ends_with("failed-detach/apfs-exhaustion"),
                "fixture detach refused"
            );
            fs::remove_file(active)?;
        }
        _ => anyhow::bail!("unexpected image step"),
    }
    let history = if proof["simulation"].is_array() {
        "simulation"
    } else {
        "commands"
    };
    proof[history].as_array_mut().unwrap().push(json!(label));
    Ok(Report {
        exit: Some(0),
        cleanup_verified: true,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn offline_device_cleanup_distinguishes_missing_and_obstructed_images() -> Result<()> {
        for (case, reason, retired) in [
            ("absent", "image creation refused", true),
            ("directory", "image path obstructed", false),
        ] {
            let tmp = Scratch::new(&std::env::temp_dir(), "image-incomplete")?;
            let output = tmp.path();
            let mut proof = json!({"simulation":[],"create_error":case});
            let result = with_volume(&mut proof, output, &BTreeMap::new(), |_, _| {
                anyhow::bail!("unexpected workload")
            });
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), Some(reason));
            assert_eq!(proof["volume_cleanup"]["verified"], retired);
            let expected =
                (!retired).then(|| io::Error::from_raw_os_error(libc::EPERM).to_string());
            assert_eq!(proof["volume_cleanup"]["error"], json!(expected));
            assert_eq!(proof["simulation"], json!([]));
            assert_eq!(output.join("volume/owned.dmg").is_dir(), !retired);
        }
        Ok(())
    }

    #[test]
    fn offline_device_identity_must_still_be_present_before_the_first_detach() -> Result<()> {
        for (case, reason) in [
            ("error", "fixture inventory failed"),
            ("missing", "owned image disappeared during detach"),
        ] {
            let tmp = Scratch::new(&std::env::temp_dir(), "image-detach")?;
            let output = tmp.path();
            let volume = output.join("volume");
            fs::create_dir(&volume)?;
            fs::write(volume.join("changed-query"), case)?;
            fs::write(volume.join("attached"), b"owned")?;
            let mut proof = json!({"simulation":[]});
            let mut waits = 0;
            let result = detach_owned(&mut proof, output, &BTreeMap::new(), "detach", || {
                waits += 1
            });
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), Some(reason));
            assert_eq!(waits, 0);
            assert_eq!(proof["simulation"], json!([]));
            assert_eq!(fs::read(volume.join("attached"))?, b"owned");
        }
        Ok(())
    }

    #[test]
    fn offline_device_detach_retries_only_a_verified_busy_exit() {
        for (status, attempts, waits) in [(0, 1, vec![]), (16, 2, vec![250]), (1, 1, vec![])] {
            let mut calls = vec![];
            let mut pauses = vec![];
            let result = retry_detach(
                |n| {
                    calls.push(n);
                    Ok(Report {
                        exit: Some(if n == 0 { status } else { 0 }),
                        cleanup_verified: true,
                        ..Default::default()
                    })
                },
                |ms| pauses.push(ms),
            );
            assert_eq!(calls, (0..attempts).collect::<Vec<_>>());
            assert_eq!(pauses, waits);
            assert_eq!(result.is_ok(), status != 1);
            if status == 1 {
                let report = Report {
                    exit: Some(1),
                    cleanup_verified: true,
                    ..Default::default()
                };
                assert_eq!(
                    result.unwrap_err().to_string(),
                    format!("owned APFS detach failed on attempt 1: {report:?}")
                );
            }
        }
    }

    #[test]
    fn offline_disk_identity_requires_one_or_more_ascii_digits_and_no_partition() {
        for name in [
            "/dev/disk",
            "/dev/disk7s1",
            "/dev/diskA",
            "/dev/disk３",
            "disk11",
        ] {
            assert!(!whole_disk(name), "{name}");
        }
        assert!(whole_disk("/dev/disk11"));
    }

    #[test]
    fn offline_remount_rechecks_the_same_device_before_final_cleanup() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "image-replay")?;
        let output = tmp.path();
        let mut proof = json!({"simulation":[]});
        let env = BTreeMap::new();
        let result = with_volume(&mut proof, output, &env, |p, data| {
            fs::write(data.join("sentinel"), "before")?;
            let info = remount(p, output, &env)?;
            assert_eq!(info["whole_disk"], "/dev/disk91");
            assert_eq!(fs::read(data.join("sentinel"))?, b"before");
            Ok(())
        });
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(proof["volume_cleanup"]["verified"], true);
        assert_eq!(
            proof["simulation"],
            json!([
                "create",
                "attach",
                "detach-for-reopen-attempt-1",
                "attach-for-reopen",
                "detach-attempt-1"
            ])
        );
        assert!(!output.join("volume/owned.dmg").exists());
        Ok(())
    }
}

#[test]
fn host_statistics_require_a_successful_query() {
    let tmp = Scratch::new(&std::env::temp_dir(), "backing-query").unwrap();
    assert!(stat(&tmp.path().join("absent")).is_err());
    assert!(stat(tmp.path()).is_ok_and(|v| v.block > 0 && v.capacity >= v.available));
}

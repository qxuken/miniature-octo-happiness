#[cfg(all(test, target_os = "linux"))]
pub(super) mod tests_local {
    use super::*;
    use crate::{
        assurance::Campaign,
        support::{Run, Scratch as Temp},
    };

    #[test]
    fn geometry_reports_bind_one_complete_private_block() {
        let row = "1: 8.. 15: 80.. 87: 8: last,unwritten,eof";
        let other = "0: 0.. 7: 40.. 47: 8: last";
        let both = format!("{other}\n{row}");
        assert_eq!(mapped_block(&both, 8, 89, true).unwrap(), 80);
        for (bad, reason) in [
            (String::new(), "FIEMAP omitted the target data block"),
            (
                "heading\nunnumbered: skipped".into(),
                "FIEMAP omitted the target data block",
            ),
            ("1: 8.. 15:".into(), "incomplete FIEMAP row"),
            (row.replace("8..", "8"), "extent start"),
            (row.replace("15:", "15"), "extent end"),
            (row.replace("80..", "80"), "physical start"),
            (row.replace("87:", "87"), "physical end"),
            (row.replace("8: last", "8 last"), "extent length"),
            (
                format!("{row}\n{row}"),
                "target lacks an exact private data block",
            ),
        ] {
            assert_eq!(
                mapped_block(&bad, 8, 89, true).unwrap_err().to_string(),
                reason,
                "{bad}"
            );
        }
        let written = "0: 0.. 23: 24.. 47: 24:";
        assert_eq!(mapped_block(written, 8, 49, false).unwrap(), 32);
        assert_eq!(
            mapped_block(written, 9, 49, false).unwrap_err().to_string(),
            "target block alignment"
        );
        assert_eq!(
            mapped_block(row, 8, 8, true).unwrap_err().to_string(),
            "invalid mapper capacity"
        );
        for bad in [
            row.replace("last,", "shared,"),
            row.replace("80.. 87:", "0.. 7:"),
            row.replace("80.. 87:", "79.. 86:"),
        ] {
            assert_eq!(
                mapped_block(&bad, 8, 89, true).unwrap_err().to_string(),
                "target lacks an exact private data block"
            );
        }
    }

    #[test]
    fn journal_geometry_excludes_the_superblock_and_rejects_truncation() {
        let report = "Inode: 8 Size: 8192\nEXTENTS:\n(0-1):4-5";
        assert_eq!(journal_sectors(report, 49).unwrap(), (40, 48));
        for (bad, reason) in [
            (report.replace("EXTENTS:", ""), "missing journal extents"),
            (report.replace("):", ")"), "missing journal range"),
            (
                report.replace("0-1", "1-2"),
                "journal must start at block zero",
            ),
            (report.replace("4-5", "4"), "journal must be contiguous"),
            (report.replace("Size:", "Length:"), "missing journal size"),
            (
                report.replace("8192", "8191"),
                "journal extent and size disagree",
            ),
            (
                report.replace("4-5", "18446744073709551614-18446744073709551615"),
                "journal sector overflow",
            ),
        ] {
            assert_eq!(journal_sectors(&bad, 49).unwrap_err().to_string(), reason);
        }
        let tool = Path::new("format");
        let image = Path::new("test");
        assert_eq!(
            formatter(tool, image, true),
            cmd([
                "format",
                "-t",
                "ext4",
                "-q",
                "-F",
                "-O",
                "^quota,^fast_commit",
                "-b",
                "4096",
                "-E",
                "lazy_itable_init=0,lazy_journal_init=0",
                "test"
            ])
        );
        assert_eq!(
            formatter(tool, image, false),
            cmd([
                "format", "-t", "ext4", "-q", "-F", "-O", "^quota", "-b", "4096", "test"
            ])
        );
    }

    #[test]
    fn identities_and_publication_offsets_distinguish_slots_from_witnesses() {
        for (boundary, name, stage, offset) in [
            (Boundary::Append, "append", "fail-sync", 20480),
            (Boundary::RootSlot, "slot", "fail-slot-sync", 4096),
            (Boundary::Witness, "witness", "fail-witness-sync", 12288),
        ] {
            assert_eq!(boundary.name(), name);
            assert_eq!(boundary.stage(), stage);
            assert_eq!(boundary.offset(20480), offset);
        }
        for report in ["", "No devices found\n"] {
            assert_eq!(mapper_identity(report, "local", "unique").unwrap(), None);
        }
        assert_eq!(
            mapper_identity(" local : unique : 253 : 9 ", "local", "unique").unwrap(),
            Some((253, 9))
        );
        for (report, reason) in [
            ("local", "missing mapper UUID"),
            ("local:unique", "missing mapper major"),
            ("local:unique:253", "missing mapper minor"),
            ("local:unique:253:9:0", "foreign device mapper identity"),
            ("other:unique:253:9", "foreign device mapper identity"),
            ("local:other:253:9", "foreign device mapper identity"),
        ] {
            assert_eq!(
                mapper_identity(report, "local", "unique")
                    .unwrap_err()
                    .to_string(),
                reason
            );
        }
        let seed = vec![0; 20480];
        let mut next = seed.clone();
        next.push(7);
        assert!(verify_recovered_bytes(&seed, &next, Boundary::RootSlot).is_ok());
        assert!(verify_recovered_bytes(&seed, &next, Boundary::Witness).is_err());
        next[4096] = 1;
        assert!(verify_recovered_bytes(&seed, &next, Boundary::RootSlot).is_err());
        assert!(verify_recovered_bytes(&seed, &next, Boundary::Witness).is_ok());
    }

    #[test]
    fn bounded_image_and_scratch_check_distinguish_a_renamed_original_from_a_copy() -> Result<()> {
        let temp = Temp::new(&std::env::temp_dir(), "writeback-identity")?;
        let file = temp.path().join("source");
        let name = ".wdb-compact-0123456789abcdef0123456789abcdef.tmp";
        assert!(scratch_name(name));
        assert!(!scratch_name(&name.replace('f', "F")));
        assert!(!scratch_name(&name.replace("ef", "e")));
        let backup = temp.path().join(name);
        let bytes = vec![0x77; 2 * 1024 * 1024];
        fs::write(&file, &bytes)?;
        assert_eq!(bounded_image(&file)?, bytes);
        fs::OpenOptions::new()
            .write(true)
            .open(&file)?
            .set_len(bytes.len() as u64 + 1)?;
        assert_eq!(
            bounded_image(&file).unwrap_err().to_string(),
            "writeback image exceeds fixture bound"
        );
        fs::write(&file, b"old")?;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o640))?;
        let original = fs::metadata(&file)?;
        assert!(verify_published_scratch(&backup, original.dev(), &original, true).is_ok());
        fs::copy(&file, &backup)?;
        assert!(verify_published_scratch(&backup, original.dev(), &original, false).is_err());
        fs::rename(&file, &backup)?;
        assert!(verify_published_scratch(&backup, original.dev(), &original, false).is_ok());
        assert!(verify_published_scratch(&backup, original.dev(), &original, true).is_err());
        Ok(())
    }

    // Every controller command resolves to a private script. The transcripts
    // model the driver protocol, not kernel faults or durability.
    const DEVICE: &str = r#"
case "$1" in
  info) if test -f absent; then echo 'No devices found'; else echo fixture:uuid:253:9; fi ;;
  remove) echo removed >absent ;;
  create) /bin/mv absent created ;;
  table) /bin/cat table ;;
  load) printf '%s' "$4" >pending ;;
  suspend) : ;;
  resume) /bin/mv pending table ;;
  *) exit 9 ;;
esac"#;

    pub(in crate::quota_host) const FIXTURE: &str = r#"
stage=$2
db=$3
case "$stage" in
  seed)
    /usr/bin/truncate -s 20480 "$db"
    echo 3 >revision
    echo true >witnessed
    rev=3 ;;
  fail-*)
    echo "ready $stage $$"
    n=0
    while ! test -d "$4"; do
      n=$((n+1))
      test "$n" -lt 300 || exit 55
      /bin/sleep 0.01
    done
    /usr/bin/truncate -s 24576 "$db"
    rev=3
    if test "$stage" = fail-witness-sync; then
      printf S | /usr/bin/dd of="$db" bs=1 seek=4096 conv=notrunc status=none
      echo 4 >revision
      echo false >witnessed
    fi ;;
  media)
    read rev <revision
    read ack <witnessed
    size=20480
    if test "$rev" = 4; then size=24576; fi
    printf '{"stage":"media","source":"offline","features":0,"pid":%s,"revision":%s,"witnessed":%s,"retained_revision":2,"committed_bytes":%s,"physical_bytes":24576}\n' "$$" "$rev" "$ack" "$size"
    exit ;;
  inspect)
    read rev <revision
    test "$4" = "$rev"
    read ack <witnessed
    if test "$ack" = false; then
      printf W | /usr/bin/dd of="$db" bs=1 seek=12288 conv=notrunc status=none
      echo true >witnessed
    fi ;;
  retry)
    rev=4
    echo 4 >revision ;;
  *) exit 9 ;;
esac
/usr/bin/sed "s/\"pid\":12345/\"pid\":$$/" "$stage-$rev""#;

    pub(in crate::quota_host) fn append_rows(root: &Path, source: &str) -> Result<()> {
        for (stage, rev) in [
            ("seed", 3),
            ("inspect", 3),
            ("inspect", 4),
            ("retry", 4),
            ("fail-sync", 3),
            ("fail-slot-sync", 3),
            ("fail-witness-sync", 3),
        ] {
            let row = crate::quota_append::expected(source, stage, rev, 12345, 5);
            fs::write(root.join(format!("{stage}-{rev}")), row.to_string())?;
        }
        Ok(())
    }

    fn replay(
        case: impl FnOnce(Calls<'_, '_>, Scratch, Guest, Mapping) -> Result<()>,
    ) -> Result<()> {
        let temp = Temp::new(&std::env::temp_dir(), "writeback-transcript")?;
        let root = temp.path();
        let mut run = Run::new(root.to_owned());
        run.env.clear();
        run.env.insert("PATH".into(), path(root));
        let mut campaign = Campaign::detached(&run, Path::new("proof"), "offline transcripts")?;
        let mut calls = Calls {
            c: &mut campaign,
            tools: Default::default(),
            sequence: 0,
        };
        for (name, script) in [
            ("setpriv", FIXTURE),
            ("dmsetup", DEVICE),
            ("losetup", "/bin/cat loops.json"),
            (
                "findmnt",
                r#"read state <mounted; test "$state" = yes || exit 1; /bin/cat mount.json"#,
            ),
            ("mount", "echo yes >mounted"),
            ("mknod", ": >mock"),
            ("debugfs", "echo 'Inode: 8 Size: 8192\nEXTENTS:\n(0-1):4-5'"),
            ("env", "exit 99"),
            ("umount", "echo no >mounted"),
            ("fallocate", ":"),
            (
                "filefrag",
                "echo '0: 0.. 39: 80.. 119: 40:\n1: 40.. 47: 128.. 135: 8: unwritten,last'",
            ),
        ] {
            let executable = root.join(format!("driver-{name}"));
            fs::write(&executable, format!("#!/bin/sh\nset -eu\n{script}\n"))?;
            fs::set_permissions(&executable, fs::Permissions::from_mode(0o700))?;
            calls.tools.insert(name.into(), executable);
        }
        append_rows(root, "offline")?;
        let directory = root.join(format!("weekend-quota-{}-1", "a".repeat(32)));
        fs::create_dir(&directory)?;
        let scratch = Scratch {
            image: directory.join("image.ext4"),
            mount: directory.join("mount"),
            image_identity: None,
            directory,
        };
        let guest = Guest {
            uid: fs::metadata(root)?.uid(),
            runner: root.join("unused"),
            fixture: PathBuf::from("fixture"),
            data: root.to_owned(),
            env: run.env.clone(),
            drop: cmd(["setpriv"]),
        };
        let mapper = Mapping {
            name: "fixture".into(),
            uuid: "uuid".into(),
            loop_device: "/dev/loop7".into(),
            node: root.join("mock"),
            backing: "7:7".into(),
            sectors: 2048,
            fault: None,
        };
        fs::write(
            root.join("loops.json"),
            json!({"loopdevices":[{"name":"/dev/loop7","back-file":scratch.image}]}).to_string(),
        )?;
        fs::write(
            root.join("mount.json"),
            json!({"filesystems":[{"source":mapper.node,"target":scratch.mount,"fstype":"ext4"}]})
                .to_string(),
        )?;
        fs::write(root.join("table"), "0 2048 linear 7:7 0")?;
        fs::write(root.join("mounted"), "yes\n")?;
        case(calls, scratch, guest, mapper)
    }

    #[test]
    fn offline_publication_distinguishes_retry_from_witness_repair() -> Result<()> {
        replay(|mut calls, scratch, guest, mut mapper| {
            let root = &guest.data;
            assert_eq!(
                mapper
                    .qualify(&mut calls, &scratch, &guest, "offline")
                    .err()
                    .map(|e| format!("{e:#}")),
                None
            );
            let evidence = &calls.c.evidence;
            assert_eq!(evidence["writeback_extent"]["sector"], 128);
            // Detect a missing image before the fallible digest read.
            assert!(calls.c.output.join("retried.wdb").is_file());
            assert_eq!(evidence["writeback_images"]["prefix_verified"], true);
            assert_eq!(
                evidence["writeback_images"]["retried"],
                crate::support::sha(&calls.c.output.join("retried.wdb"))?
            );
            assert!(!calls.c.output.join("reconciled.wdb").exists());
            assert!(calls.c.output.join("slot/retried.wdb").is_file());
            assert!(calls.c.output.join("witness/reconciled.wdb").is_file());
            assert_eq!(
                evidence["commands"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|row| row["argv"][0] == json!(calls.tools["fallocate"]))
                    .count(),
                1
            );
            assert_eq!(evidence["results"][1]["commit_error"], 14);
            assert_eq!(evidence["results"][3]["stage"], "retry");
            let publication = &evidence["publication_writeback"];
            assert_eq!(publication.as_array().unwrap().len(), 2);
            let slot = &publication[0];
            let witness = &publication[1];
            assert_eq!(slot["extent"]["sector"], 88);
            assert_eq!(slot["media"][0]["revision"], 3);
            assert_eq!(slot["results"][3]["stage"], "retry");
            assert_eq!(witness["extent"]["sector"], 104);
            assert_eq!(witness["media"][0]["revision"], 4);
            assert_eq!(witness["media"][0]["witnessed"], false);
            assert_eq!(witness["media"][1]["witnessed"], true);
            assert_eq!(witness["results"].as_array().unwrap().len(), 4);
            let mut wanted = vec![0; 24576];
            wanted[4096] = b'S';
            assert_eq!(
                fs::read(calls.c.output.join("witness/reopened.wdb"))?,
                wanted
            );
            wanted[12288] = b'W';
            assert_eq!(
                fs::read(calls.c.output.join("witness/reconciled.wdb"))?,
                wanted
            );
            assert_eq!(
                fs::read_to_string(root.join("table"))?,
                "0 2048 linear 7:7 0"
            );
            Ok(())
        })
    }

    #[test]
    fn teardown_restores_linear_table_and_setup_rejects_regular_file() -> Result<()> {
        replay(|mut calls, scratch, guest, mut mapper| {
            let root = &guest.data;
            let fault = "0 8 linear 7:7 0\n8 8 error\n16 2032 linear 7:7 16";
            fs::write(root.join("table"), fault)?;
            mapper.fault = Some(fault.into());
            assert_eq!(
                mapper
                    .retire(&mut calls, &scratch)
                    .err()
                    .map(|e| format!("{e:#}")),
                None
            );
            assert_eq!(calls.c.evidence["mapper_absent"], true);
            assert_eq!(
                fs::read_to_string(root.join("table"))?,
                "0 2048 linear 7:7 0"
            );
            assert_eq!(fs::read_to_string(root.join("mounted"))?, "no\n");
            assert_eq!(
                mapper.create(&mut calls, &scratch).unwrap_err().to_string(),
                "wrong private block node"
            );
            assert!(mapper.node.is_file());
            assert!(
                !fs::symlink_metadata(&mapper.node)?
                    .file_type()
                    .is_block_device()
            );
            assert_eq!(fs::read_to_string(root.join("mounted"))?, "no\n");
            Ok(())
        })
    }

    #[test]
    fn missing_identity_at_maintenance_gate_cannot_arm_the_mapping() -> Result<()> {
        replay(|mut calls, scratch, guest, mut mapper| {
            let root = &guest.data;
            let source = root.join("source.wdb");
            fs::write(&source, b"original")?;
            let shim = root.join("placeholder");
            fs::write(&shim, b"offline")?;
            fs::write(
                &calls.tools["setpriv"],
                "#!/bin/sh\necho ready writeback-backup $$ 11 22\nexec /bin/sleep 5\n",
            )?;
            let mut case = MaintenanceFault {
                mapper: &mut mapper,
                scratch: &scratch,
                shim_hash: sha(&shim)?,
                shim,
                barrier: CopyBarrier::Slot,
            };
            let Err(error) = case.fail(&mut calls, &guest, &source, "backup") else {
                panic!("malformed gate accepted")
            };
            assert_eq!(error.to_string(), "missing maintenance target readiness");
            assert!(!scratch.directory.join("armed-backup").exists());
            assert!(mapper.fault.is_none());
            assert_eq!(fs::read(source)?, b"original");
            Ok(())
        })
    }

    #[test]
    fn retirement_of_an_absent_mapping_does_not_request_a_switch() -> Result<()> {
        replay(|mut calls, scratch, guest, mapper| {
            fs::write(guest.data.join("absent"), [])?;
            fs::write(guest.data.join("mounted"), "no\n")?;
            assert_eq!(
                mapper
                    .unmount(&mut calls, &scratch, true)
                    .err()
                    .map(|e| format!("{e:#}")),
                None
            );
            mapper.retire(&mut calls, &scratch)?;
            assert_eq!(calls.c.evidence["mapper_absent"], true);
            assert_eq!(calls.sequence, 4);
            assert!(!guest.data.join("pending").exists());
            Ok(())
        })
    }

    #[test]
    fn gate_staging_stops_at_occupied_build_directory() -> Result<()> {
        replay(|mut calls, scratch, guest, _| {
            let source = calls.c.output.join("frozen-source").join(GATE_SOURCE);
            fs::create_dir_all(source.parent().unwrap())?;
            fs::write(source, b"offline gate")?;
            fs::create_dir(scratch.directory.join("shim-build"))?;
            let Err(err) = publish_full(&mut calls, &scratch, &guest, "/dev/loop7") else {
                panic!("occupied staging directory was accepted")
            };
            assert_eq!(
                err.downcast_ref::<std::io::Error>().unwrap().kind(),
                std::io::ErrorKind::AlreadyExists
            );
            let staged = scratch.directory.join("writeback_gate.c");
            assert_eq!(fs::read(&staged)?, b"offline gate");
            assert_eq!(fs::metadata(staged)?.mode() & 0o777, 0o444);
            assert_eq!(calls.sequence, 0);
            Ok(())
        })
    }

    // This script consumes the controller arguments as text. It never runs
    // the requested environment, binary, or helper. Only sparse regular files
    // in the test directory model the target and exchanged original.
    const MAINTENANCE: &str = r#"
case "$7" in
  WDB_WRITEBACK_BARRIER=replacement-file)
    name=.wdb-compact-0123456789abcdef0123456789abcdef.tmp
    /bin/mv source.wdb "$name"
    /bin/mv replacement source.wdb
    file=source.wdb
    label=writeback-compact ;;
  WDB_WRITEBACK_BARRIER=data|WDB_WRITEBACK_BARRIER=slot)
    name=failed-backup.wdb
    file=$name
    : >"$file"
    if test "$7" = WDB_WRITEBACK_BARRIER=slot; then /usr/bin/truncate -s 63074304 "$file"; fi
    label=writeback-backup ;;
  *) exit 9 ;;
esac
echo "ready $label $$ $(/usr/bin/stat -c '%d %i' "$file") $name"
n=0
while ! test -d "${5#WDB_WRITEBACK_GATE=}"; do
  n=$((n+1))
  test "$n" -lt 300 || exit 55
  /bin/sleep 0.01
done
if test "$label" = writeback-compact; then
  test "$(/usr/bin/stat -c %a "$file")" = 740
  /bin/chmod 640 "$file"
  echo 'kernel replacement-file fsync: rc=-1 errno=5' >&2
else
  /usr/bin/truncate -s 63074304 "$file"
fi"#;

    fn maintenance(barrier: CopyBarrier, operation: &str) -> Result<()> {
        replay(|mut calls, scratch, guest, mut mapper| {
            let root = &guest.data;
            let source = root.join("source.wdb");
            fs::write(&source, b"old image")?;
            let script = &calls.tools["setpriv"];
            fs::write(script, format!("#!/bin/sh\nset -eu\n{MAINTENANCE}\n"))?;
            if barrier == CopyBarrier::ReplacementFile {
                let file = fs::File::create(root.join("replacement"))?;
                file.set_len(63_074_304)?;
                file.set_permissions(fs::Permissions::from_mode(0o640))?;
            } else if barrier == CopyBarrier::Data {
                fs::write(
                    &calls.tools["filefrag"],
                    "#!/bin/sh\necho '0: 0.. 7: 80.. 87: 8: unwritten,last'\n",
                )?;
            }
            let shim = root.join("placeholder");
            fs::write(&shim, b"offline")?;
            let mut case = MaintenanceFault {
                mapper: &mut mapper,
                scratch: &scratch,
                shim_hash: sha(&shim)?,
                shim,
                barrier,
            };
            let outcome = case.fail(&mut calls, &guest, &source, operation);
            assert_eq!(outcome.as_ref().err().map(|e| format!("{e:#}")), None);
            let (_, report, target) = outcome?;
            assert_eq!(report["barrier"], barrier.name());
            assert_eq!(
                report["target"],
                if barrier == CopyBarrier::ReplacementFile {
                    "source.wdb"
                } else {
                    "failed-backup.wdb"
                }
            );
            assert_eq!(report.get("scratch_mode_before"), None);
            assert_eq!(
                report.get("scratch_mode_remounted").is_some(),
                barrier == CopyBarrier::ReplacementFile
            );
            assert_eq!(report["remounted"], true);
            let target = target.unwrap();
            let copy = calls
                .c
                .output
                .join(format!("failed-images/{operation}.wdb"));
            assert_eq!(fs::metadata(copy)?.len(), 63_074_304);
            if barrier == CopyBarrier::ReplacementFile {
                assert_eq!(report["sector"], 40);
                assert_eq!(report["end_sector_exclusive"], 48);
                assert_eq!(report["scratch_present_after_remount"], true);
                assert_eq!(report["kernel_fsync"], json!({"return":-1,"errno":5}));
                assert_eq!(fs::read(target)?, b"old image");
                assert_eq!(
                    fs::read(calls.c.output.join("original-scratch.wdb"))?,
                    b"old image"
                );
            } else {
                assert_eq!(
                    report["sector"],
                    if barrier == CopyBarrier::Slot { 88 } else { 80 }
                );
                assert_eq!(report["failed_block_zero"], true);
                assert_eq!(
                    report.get("failed_header_zero").is_some(),
                    barrier == CopyBarrier::Data
                );
                if barrier == CopyBarrier::Data {
                    assert_eq!(report["failed_header_zero"], true);
                }
                assert_eq!(target, root.join("failed-backup.wdb"));
                assert_eq!(fs::read(source)?, b"old image");
            }
            Ok(())
        })
    }

    #[test]
    fn exchanged_original_survives_replacement_sync_error() -> Result<()> {
        maintenance(CopyBarrier::ReplacementFile, "compact")
    }
    #[test]
    fn backup_failure_leaves_zero_header_and_untouched_source() -> Result<()> {
        maintenance(CopyBarrier::Data, "backup")
    }
    #[test]
    fn failed_slot_is_distinct_from_a_zero_header() -> Result<()> {
        maintenance(CopyBarrier::Slot, "backup")
    }
}

// Only the two device stat calls are scripted in the disposable Linux build.
// Never stat a real device, create a block node or change a kernel mapping.
// The original identity, geometry, ownership and retirement checks still run.
struct DeviceReport(Option<u64>);
impl DeviceReport {
    fn file_type(&self) -> &Self {
        self
    }
    fn is_block_device(&self) -> bool {
        self.0.is_some()
    }
    fn rdev(&self) -> u64 {
        self.0.unwrap()
    }
}
fn loop_meta(scratch: &Scratch, device: &str) -> Result<DeviceReport> {
    let root = scratch.directory.parent().context("missing fixture root")?;
    ensure!(
        super::simulated::is_controller(root)
            && device == "/dev/loop7"
            && root.join("attached").is_file(),
        "unowned loop transcript"
    );
    Ok(DeviceReport(Some(libc::makedev(7, 7))))
}
fn node_meta(node: &Path) -> Result<DeviceReport> {
    let stat = fs::symlink_metadata(node)?;
    ensure!(stat.is_file(), "expected a private regular transcript");
    let root = node
        .parent()
        .and_then(Path::parent)
        .context("missing fixture root")?;
    let valid = super::simulated::is_controller(root)
        && node == super::scratch_path(root).join("block")
        && fs::read(node)? == b"253:9";
    Ok(DeviceReport(valid.then(|| libc::makedev(253, 9))))
}

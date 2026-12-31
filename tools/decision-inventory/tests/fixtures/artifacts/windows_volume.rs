// Disk handles and drive state are inert. Keep all scripts, files and
// callbacks below the fixture output regardless of the simulated drive.
#[cfg(unix)]
pub(crate) use offline::system_command;
#[cfg(unix)]
use offline::{
    Disk, Disk as OwnedHandle, attach, call, detach_disk, disk_path, drives, geometry, query_space,
    verify_extent,
};
#[cfg(unix)]
mod offline {
    use super::*;
    use std::cell::Cell;
    thread_local! {
        static PHASE:Cell<&'static str>=const{Cell::new("ok")};
        static SAMPLE:Cell<usize>=const{Cell::new(0)};
    }
    pub(super) fn configure(phase: &'static str) {
        PHASE.set(phase);
        SAMPLE.set(0);
    }
    pub(super) fn samples() -> usize {
        SAMPLE.get()
    }
    pub(super) fn drives() -> Result<u32> {
        let n = SAMPLE.get();
        SAMPLE.set(n + 1);
        Ok(match (PHASE.get(), n) {
            ("occupied", 0) => u32::MAX,
            ("claimed", 1) | ("lag", 2) => bit('Z'),
            _ => bit('C'),
        })
    }
    pub(super) fn query_space(root: &Path) -> Result<(u64, u64, u64)> {
        let root = if root.ends_with("weekend-test") {
            root.parent().unwrap()
        } else {
            root
        };
        let bytes = fs::read_to_string(root.join("capacity"))?.parse::<u64>()?;
        let free = match PHASE.get() {
            "small" => bytes / 2,
            "oversize" => bytes + 1,
            _ => bytes - 4096,
        };
        Ok((if PHASE.get() == "limited" { 0 } else { free }, bytes, free))
    }
    pub(super) struct Disk;
    impl Disk {
        pub(super) fn as_raw_handle(&self) -> &Self {
            self
        }
    }
    pub(super) fn create(path: &Path, bytes: u64) -> Result<Disk> {
        ensure!(PHASE.get() != "create", "image denied");
        let root = path.parent().unwrap().parent().unwrap().join("drive");
        fs::create_dir(&root)?;
        fs::write(root.join("capacity"), bytes.to_string())?;
        if PHASE.get() == "remove" {
            fs::create_dir(path)?;
        } else {
            fs::write(path, b"inert")?;
        }
        if PHASE.get() == "script" {
            fs::write(path.with_file_name("format.txt"), "occupied")?;
        }
        if PHASE.get() == "existing" {
            fs::write(root.join("weekend-test"), "occupied")?;
        }
        Ok(Disk)
    }
    pub(super) fn attach(_: &Disk) -> u32 {
        u32::from(PHASE.get() == "attach")
    }
    pub(super) fn detach_disk(handle: Option<&Disk>) -> u32 {
        u32::from(handle.is_none() || PHASE.get() == "detach")
    }
    pub(super) fn disk_path(_: &Disk, out: &mut [u16], bytes: &mut u32) -> u32 {
        assert_eq!(*bytes as usize, std::mem::size_of_val(out));
        match PHASE.get() {
            "locate" => return 1,
            "no-end" => out.fill(88),
            "bad-utf16" => out[0] = 0xd800,
            _ => {
                for (slot, unit) in out.iter_mut().zip(r"\\.\PhysicalDrive7".encode_utf16()) {
                    *slot = unit;
                }
            }
        }
        0
    }
    pub(super) fn verify_extent(letter: char, disk: u32, bytes: u64) -> Result<()> {
        ensure!(
            disk == 7 && letter == 'Z' && bytes > 0 && PHASE.get() != "extent",
            "wrong extent"
        );
        Ok(())
    }
    pub(super) fn geometry(sectors: &mut u32, sector_bytes: &mut u32) -> u32 {
        *sectors = 8;
        *sector_bytes = if PHASE.get() == "geometry" { 1024 } else { 512 };
        1
    }
    pub(crate) fn system_command(tool: &str) -> Result<PathBuf> {
        ensure!(
            matches!(tool, "diskpart.exe" | "icacls.exe" | "fsutil.exe"),
            "unknown tool"
        );
        Ok(PathBuf::from(tool))
    }
    pub(super) fn call(
        proof: &mut Value,
        output: &Path,
        args: Vec<OsString>,
        cwd: &Path,
        label: &str,
        _: &BTreeMap<OsString, OsString>,
        any: bool,
    ) -> Result<()> {
        ensure!(
            cwd == output.join("volume") && label == "format" && !any,
            "invalid dispatch"
        );
        ensure!(
            args == [
                path("diskpart.exe"),
                path("/s"),
                path(cwd.join("format.txt"))
            ],
            "formatter inputs"
        );
        let script = fs::read_to_string(&args[2])?;
        ensure!(
            script.starts_with("select disk 7\r\n") && script.ends_with("assign letter=Z\r\n"),
            "wrong selection"
        );
        ensure!(PHASE.get() != "format", "formatter failed");
        proof["offline_formatter"] = json!(true);
        Ok(())
    }
}
#[cfg(unix)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;
    fn trial(phase: &'static str, cap: Capacity) -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "volume")?;
        let mut proof = json!({});
        offline::configure(phase);
        let mut called = false;
        let result = with_volume(
            &mut proof,
            tmp.path(),
            &BTreeMap::new(),
            cap,
            |proof, data| {
                called = true;
                assert_eq!(proof["private_volume"]["virtual_bytes"], cap.bytes());
                assert_eq!(proof["private_volume"]["physical_disk"], 7);
                assert_eq!(proof["private_volume"]["allocation_unit_bytes"], 4096);
                assert_eq!(proof["offline_formatter"], true);
                assert!(data.is_dir() && data.starts_with(tmp.path()));
                ensure!(phase != "test", "simulated test error");
                Ok(())
            },
        );
        assert_eq!(
            result.is_ok(),
            matches!(phase, "ok" | "lag"),
            "{phase}: {result:?}"
        );
        // Ignoring the create status would still return the fixture's
        // missing-handle error. Require the controller's operation context.
        if phase == "create" {
            assert_eq!(
                result.as_ref().err().map(ToString::to_string).as_deref(),
                Some("create private fixed VHD")
            );
        }
        assert_eq!(
            called,
            matches!(phase, "ok" | "lag" | "test" | "detach" | "remove")
        );
        if phase != "occupied" {
            assert_eq!(
                proof["volume_cleanup"]["verified"],
                !matches!(phase, "detach" | "remove")
            );
        }
        // One initial sample, one after attach and at least one after
        // detach. The lagging transcript requires a final clear sample.
        if matches!(phase, "ok" | "lag") {
            assert_eq!(offline::samples(), if phase == "lag" { 4 } else { 3 });
        }
        let image = tmp.path().join("volume/owned.vhd");
        if phase == "remove" {
            assert!(image.is_dir());
            assert!(proof["volume_cleanup"]["remove_error"].is_string());
            assert!(proof["volume_cleanup"]["verify_error"].is_string());
            assert_eq!(
                proof["volume_cleanup"]["verify_error"],
                "VHD image still present"
            );
            assert_eq!(
                result.as_ref().err().map(ToString::to_string).as_deref(),
                proof["volume_cleanup"]["remove_error"].as_str()
            );
        } else {
            assert!(!image.try_exists()?);
        }
        if phase == "script" {
            assert_eq!(
                fs::read_to_string(tmp.path().join("volume/format.txt"))?,
                "occupied"
            );
        }
        if phase == "existing" {
            assert_eq!(
                fs::read_to_string(tmp.path().join("drive/weekend-test"))?,
                "occupied"
            );
        }
        Ok(())
    }
    #[test]
    fn offline_failed_removal_preserves_the_first_cleanup_error() -> Result<()> {
        // The inert image is a directory. Removal and verification both
        // fail, and the original removal error must reach the caller.
        trial("remove", Capacity::Append)
    }

    #[test]
    fn offline_volume_lifecycle() -> Result<()> {
        for cap in [Capacity::Append, Capacity::Maintenance] {
            trial("ok", cap)?;
        }
        trial("lag", Capacity::Append)
    }
    #[test]
    fn offline_failures_preserve_ownership_and_retirement() -> Result<()> {
        for phase in [
            "occupied",
            "create",
            "attach",
            "locate",
            "no-end",
            "bad-utf16",
            "claimed",
            "extent",
            "geometry",
            "small",
            "test",
            "detach",
        ] {
            trial(phase, Capacity::Append)?;
        }
        Ok(())
    }
    #[test]
    fn offline_existing_inputs_and_failed_retirement_are_never_accepted() -> Result<()> {
        for phase in ["script", "format", "existing", "remove"] {
            let result = trial(phase, Capacity::Append);
            assert!(result.is_ok(), "{phase}: {result:?}");
        }
        Ok(())
    }
    #[test]
    fn offline_space_distinguishes_user_quota_and_physical_capacity() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "volume")?;
        let cap = Capacity::Append;
        fs::write(tmp.path().join("capacity"), cap.bytes().to_string())?;
        offline::configure("limited");
        assert!(space(tmp.path(), cap).is_err());
        assert_eq!(physical_space(tmp.path(), cap)?, cap.bytes() - 4096);
        offline::configure("oversize");
        assert!(physical_space(tmp.path(), cap).is_err());
        assert!(space(tmp.path(), cap).is_err());
        Ok(())
    }
}

#[test]
fn capacity_selects_exact_append_and_maintenance_image_sizes() {
    assert_eq!(Capacity::Append.bytes(), 67_108_864);
    assert_eq!(Capacity::Maintenance.bytes(), 268_435_456);
}

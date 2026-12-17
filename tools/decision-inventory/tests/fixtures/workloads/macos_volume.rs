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

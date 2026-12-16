#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[test]
    fn recovered_prefix_changes_only_at_the_published_slot() {
        let seed = vec![0; 16384];
        let mut image = seed.clone();
        image.push(1);
        for (boundary, label, stage, offset) in [
            (Boundary::Append, "append", "fail-sync", seed.len()),
            (Boundary::RootSlot, "slot", "fail-slot-sync", 4096),
            (Boundary::Witness, "witness", "fail-witness-sync", 12288),
        ] {
            assert_eq!(boundary.name(), label);
            assert_eq!(boundary.stage(), stage);
            assert_eq!(boundary.offset(seed.len()), offset);
            assert!(verify_recovered_bytes(&seed, &seed, boundary).is_err());
            assert_eq!(
                verify_recovered_bytes(&seed, &image, boundary).is_ok(),
                boundary != Boundary::Witness
            );
            let mut slot = image.clone();
            slot[4096] = 1;
            assert_eq!(
                verify_recovered_bytes(&seed, &slot, boundary).is_ok(),
                boundary == Boundary::Witness
            );
            for i in [0, 4095, 8192, 16383] {
                let mut damaged = slot.clone();
                damaged[i] = 1;
                assert!(verify_recovered_bytes(&seed, &damaged, boundary).is_err());
            }
        }
    }

    #[test]
    fn exact_recovery_input_size_and_scratch_identity_are_bounded() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "writeback-read").unwrap();
        let file = tmp.path().join("image");
        fs::write(&file, b"image").unwrap();
        assert_eq!(bounded_image(&file).unwrap(), b"image");
        fs::OpenOptions::new()
            .write(true)
            .open(&file)
            .unwrap()
            .set_len(2 * 1024 * 1024 + 1)
            .unwrap();
        assert!(bounded_image(&file).is_err());
        let name = format!(".wdb-compact-{}.tmp", "a9".repeat(16));
        assert!(scratch_name(&name));
        for other in [
            name.to_uppercase(),
            name.replace('9', "z"),
            name.replace(".tmp", ""),
            name.replace("a9", "a"),
        ] {
            assert!(!scratch_name(&other));
        }
        let parse = |row| mapper_identity(row, "test", "id");
        assert_eq!(parse("test:id:3:42").unwrap(), Some((3, 42)));
        assert_eq!(parse("No devices found").unwrap(), None);
        assert_eq!(parse("").unwrap(), None);
        for invalid in [
            "test:other:3:42",
            "test:id:3",
            "test:id:3:42:0",
            "other:id:3:42",
            "test:id:3:x",
        ] {
            assert!(parse(invalid).is_err());
        }
    }
}

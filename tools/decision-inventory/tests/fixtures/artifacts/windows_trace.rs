#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn loader_aliases_stay_within_the_selected_drive_or_unc_share() {
        for (raw, expected) in [
            (
                r"\\?\UNC\host\share\folder\.\..\..\A.DLL",
                r"\\host\share\a.dll",
            ),
            (r"\\host\share\..\..\B.DLL", r"\\host\share\b.dll"),
            (r"\\?\D:\folder\..\a.dll", r"d:\a.dll"),
            ("D:/./../A.dll", r"d:\a.dll"),
            ("X:/", r"x:\"),
        ] {
            let normalized = canonical_windows(raw);
            assert_eq!(normalized.as_deref().ok(), Some(expected), "{raw}");
        }
        for bad in [r"\\host", "relative.dll", "X:", "1:/root", "X:/a\0b"] {
            assert!(canonical_windows(bad).is_err(), "{bad}");
        }
        assert!(hash("0a9f", 4));
        assert!(!hash("0a9f", 3));
        assert!(!hash("0G9f", 4));
        assert!(!hash("A", 1));
        assert!(!hash("g", 1));
    }

    #[test]
    fn only_declared_features_and_all_three_payloads_can_pass() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-feature-matrix")?;
        let root = tmp.path();
        let payloads = ["weekend_db.dll", "weekend_db.dll.lib", "weekend_db.h"];
        for name in payloads {
            fs::write(root.join(name), name)?;
        }
        let pin = root.join("manifest.json");
        let authority = delivery::inventory(root)?;
        let mut manifest = json!({"verified":true,"candidate_eligible":true,"dirty_status":"",
            "source":"e".repeat(40),"source_id":"e".repeat(40),"sha256":authority,
            "toolchain":"host: x86_64-pc-windows-msvc"});
        let check = |data: &Value| -> Result<u32> {
            fs::write(&pin, serde_json::to_vec(data)?)?;
            Ok(verified(root, &sha(&pin)?)?.1)
        };
        for (features, mask) in [
            ("", 0),
            ("replication", 1),
            ("crdt", 2),
            ("crdt,replication", 3),
        ] {
            manifest["features"] = json!(features);
            assert_eq!(check(&manifest).ok(), Some(mask));
        }
        for count in 0..3 {
            let mut missing = manifest.clone();
            for name in &payloads[count..] {
                missing["sha256"].as_object_mut().unwrap().remove(*name);
                fs::remove_file(root.join(name))?;
            }
            let err = check(&missing).unwrap_err();
            assert!(
                err.to_string().contains(if count == 0 {
                    "empty package inventory"
                } else {
                    "missing DLL/import library/header"
                }),
                "{err}"
            );
            for name in &payloads[count..] {
                fs::write(root.join(name), name)?;
            }
        }
        assert_eq!(check(&manifest)?, 3);
        Ok(())
    }
}

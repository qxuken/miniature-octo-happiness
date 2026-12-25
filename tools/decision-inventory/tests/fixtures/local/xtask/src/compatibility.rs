#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn each_profile_has_a_distinct_pair_of_drivers_and_revision() {
        for (profile, name, revision, drivers) in [
            (
                Profile::Storage,
                "storage",
                "a7dc343",
                ["tools/compatibility-driver.rs"; 2],
            ),
            (
                Profile::Snapshot,
                "snapshot",
                "dcd2402",
                ["tools/compatibility-snapshot.rs"; 2],
            ),
            (
                Profile::Typed,
                "typed",
                "1ca5e5a",
                [
                    "tools/compatibility-typed-v1.rs",
                    "tools/compatibility-typed-v2.rs",
                ],
            ),
        ] {
            assert_eq!(profile.name(), name);
            assert_eq!(profile.historical(), revision);
            assert_eq!(profile.fixtures(), drivers);
        }
    }

    #[test]
    fn snapshot_overlay_alone_requires_replication() -> Result<()> {
        for snapshot in [true, false] {
            let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "compat")?;
            let source = tmp.path();
            fs::create_dir(source.join("tools"))?;
            fs::create_dir(source.join("src"))?;
            fs::write(source.join("src/version.rs"), b"")?;
            let manifest = source.join("Cargo.toml");
            fs::write(&manifest, "[package]\npublish=false\n")?;
            let profile = if snapshot {
                Profile::Snapshot
            } else {
                Profile::Storage
            };
            assert!(overlay(source, b"fixture", profile)?);
            let parsed: toml::Value = toml::from_str(&fs::read_to_string(&manifest)?)?;
            let fixture = &parsed["example"][0];
            assert_eq!(fixture["name"].as_str(), Some("qualification_fixture"));
            assert_eq!(
                fixture.get("required-features").map(|v| v[0].as_str()),
                snapshot.then_some(Some("replication"))
            );
        }
        Ok(())
    }
}

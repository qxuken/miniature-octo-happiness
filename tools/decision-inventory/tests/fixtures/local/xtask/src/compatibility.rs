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
}

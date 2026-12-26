#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn build_command_keeps_requested_flags_and_order() {
        for (release, features, all_features, target, expected) in [
            (
                true,
                Some("schema,replication"),
                false,
                Some("aarch64-apple-darwin"),
                &[
                    "--release",
                    "--features",
                    "schema,replication",
                    "--target",
                    "aarch64-apple-darwin",
                ][..],
            ),
            (false, None, true, None, &["--all-features"]),
            (false, None, false, None, &[]),
        ] {
            let flags = Build {
                release,
                features: features.map(String::from),
                all_features,
                target: target.map(String::from),
            }
            .command();
            let mut command = cmd(["cargo", "build", "--offline", "--locked", "--workspace"]);
            command.extend(expected.iter().map(OsString::from));
            assert_eq!(flags, command);
        }
    }
}

#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn terminal_receipt_keeps_both_failures_but_returns_the_primary_error() -> Result<()> {
        let tmp = Scratch::new(&env::temp_dir(), "fault-status")?;
        for (label, failed, lost, remaining, expected) in [
            ("both", true, true, false, Some("check failed")),
            ("cleanup", false, true, false, Some("absence unknown")),
            ("trial", true, false, false, Some("check failed")),
            (
                "remaining",
                false,
                false,
                true,
                Some("owned fault-test resources remain"),
            ),
            ("clean", false, false, false, None),
        ] {
            let dir = fresh(&tmp.path().join(label))?;
            let campaign = Campaign::new(tmp.path(), dir.clone())?;
            let result = finish(
                campaign,
                if failed {
                    Err(anyhow::anyhow!("check failed"))
                } else {
                    Ok(())
                },
                if lost {
                    Err(anyhow::anyhow!("absence unknown"))
                } else {
                    Ok(!remaining)
                },
            );
            let receipt = crate::delivery::read_json(&dir.join("evidence.json"))?;
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), expected);
            assert_eq!(receipt["failure"], json!(failed.then_some("check failed")));
            assert_eq!(
                receipt["cleanup_failure"],
                json!(lost.then_some("absence unknown"))
            );
            assert_eq!(receipt["owned_resources_absent"], !lost && !remaining);
            assert_eq!(receipt["verified"], expected.is_none());
            assert_eq!(receipt["commands"], json!([]));
        }
        Ok(())
    }

    #[test]
    fn source_lists_bind_the_language_and_share_only_the_shim() {
        assert_eq!(
            fixture_sources(true),
            ["consumer.odin", "consumer_posix.odin", "faults.c"]
        );
        assert_eq!(fixture_sources(false), ["consumer.c", "faults.c"]);
    }
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    use crate::support::Scratch;

    #[test]
    fn missing_cleanup_report_rejects_even_when_both_absence_queries_pass() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "missing-retirement")?;
        let root = tmp.path();
        let run = fixture(root)?;
        script(&root.join("bin/docker"), "exit 0")?;
        let mut c = Campaign::detached(&run, &root.join("proof"), "offline cleanup")?;
        // Private outputs are create-new. A collision prevents the first
        // command from starting without hiding the second command's result.
        let log = c.output.join("cleanup-0.stdout.log");
        fs::write(&log, b"original")?;
        let result = docker_retire(
            &mut c,
            "trace",
            "data",
            [
                cmd(["/bin/sh", "-c", "exit 0"]),
                cmd(["/bin/sh", "-c", "exit 0"]),
            ],
        );
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("Docker cleanup command supervision failed")
        );
        assert_eq!(fs::read(log)?, b"original");
        assert!(c.evidence["cleanup-0"]["error"].is_string());
        assert_eq!(c.evidence["cleanup-1"]["returncode"], 0);
        assert_eq!(c.evidence["cleanup-1"]["cleanup_verified"], true);
        Ok(())
    }
}

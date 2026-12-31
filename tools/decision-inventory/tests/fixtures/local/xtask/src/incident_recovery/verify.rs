#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::support::{Scratch, sha};
    #[test]
    fn windows_streams_require_both_files_and_each_recorded_digest() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "windows-streams")?;
        let root = tmp.path();
        let out = root.join("backup.stdout");
        let err = root.join("backup.stderr");
        fs::write(&out, b"copy")?;
        fs::write(&err, b"retry")?;
        let (a, b) = (sha(&out)?, sha(&err)?);
        let evidence = json!({"artifact_sha256":{"backup.stdout":a,"backup.stderr":b}});
        let row = json!({"stdout_sha256":a,"stderr_sha256":b});
        let verify = |r: &Value| verify_streams(root, &evidence, r, "backup", true);
        assert!(verify(&row).is_ok());
        for stream in ["stdout", "stderr"] {
            let mut wrong = row.clone();
            wrong[format!("{stream}_sha256")] = json!("mismatch");
            let result = verify(&wrong);
            assert_eq!(
                result.err().map(|e| e.to_string()),
                Some(format!("wrong backup.{stream}"))
            );
        }
        fs::remove_file(err)?;
        let result = verify(&row);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("wrong backup.stderr")
        );
        Ok(())
    }
}

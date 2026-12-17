#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use std::os::unix::ffi::OsStringExt;
    #[test]
    fn bounded_capture_rejects_invalid_environment_and_output_at_distinct_boundaries() -> Result<()>
    {
        let tmp = Scratch::new(&env::temp_dir(), "bounded-encoding")?;
        let mut run = Run::new(tmp.path().into());
        run.log_dir = Some(tmp.path().into());
        let log = tmp.path().join("checks.log");
        let bad = OsString::from_vec(vec![0xff]);
        let command = cmd(["/bin/sh", "-c", r#"printf '\377'"#]);
        for (name, value, expected) in [
            (bad.clone(), path("ok"), "UTF-8 env name"),
            (path("key"), bad, "UTF-8 env value"),
        ] {
            run.env = BTreeMap::from([(name, value)]);
            assert_eq!(
                run.bounded_capture(&command, 5.).unwrap_err().to_string(),
                expected
            );
            assert!(!log.exists());
        }
        run.env.clear();
        let err = run.bounded_capture(&command, 5.).unwrap_err();
        assert!(err.is::<std::string::FromUtf8Error>());
        assert_eq!(fs::read(log)?, [0xff]);
        Ok(())
    }
    #[test]
    fn empty_scratch_cleanup_and_explicit_retention_are_idempotent() -> Result<()> {
        let tmp = Scratch::new(&env::temp_dir(), "scratch-contract")?;
        let mut inner = Scratch::new(tmp.path(), "inner")?;
        inner.close()?;
        inner.close()?;
        assert!(!inner.path().exists());
        let mut kept = Scratch::new(tmp.path(), "keep")?;
        let dir = kept.path().to_owned();
        kept.keep();
        kept.close()?;
        drop(kept);
        assert!(dir.is_dir());
        let file = tmp.path().join("file");
        fs::write(&file, "untouched")?;
        assert!(Scratch::new(&file, "invalid").is_err());
        assert_eq!(fs::read_to_string(file)?, "untouched");
        Ok(())
    }
}

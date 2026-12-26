#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn missing_partial_and_invalid_readiness_paths_are_distinct() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "file-readiness")?;
        let p = tmp.path().join("reply");
        assert_eq!(ready_line(&p).ok(), Some(None));
        fs::write(&p, "ready 127.0.0.1:9907")?;
        assert_eq!(ready_line(&p).ok(), Some(None));
        let err = ready_line(&p.join("child"));
        assert_eq!(
            err.err()
                .and_then(|e| e.downcast::<std::io::Error>().ok())
                .map(|e| e.kind()),
            Some(std::io::ErrorKind::NotADirectory)
        );
        fs::write(&p, "ready 127.0.0.1:9907\r\n")?;
        let result = ready_line(&p);
        assert_eq!(
            result.ok().flatten().as_deref(),
            Some("ready 127.0.0.1:9907")
        );
        Ok(())
    }
}

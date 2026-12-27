#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn a_sealed_set_includes_the_last_archive_in_its_verified_byte_count() -> Result<()> {
        let scratch = Scratch::new(&std::env::temp_dir(), "proof-pair")?;
        let source = scratch.path().join("pool");
        fs::create_dir(&source)?;
        let output = scratch.path().join("copy");
        fs::write(source.join("a.zip"), b"abc")?;
        fs::write(source.join("b.zip"), b"defg")?;
        let manifest = format!(
            "{:x}  a.zip\n{:x}  b.zip\n",
            Sha256::digest(b"abc"),
            Sha256::digest(b"defg")
        );
        let files = entries(&manifest)?;
        let result = transfer(&source, &output, &manifest, &files, std::io::copy, |_| {
            Ok(())
        });
        assert_eq!(result.ok(), Some(7));
        assert_eq!(fs::read_to_string(output.join(MARKER))?, manifest);
        assert_eq!(verify_files(&output, &files, true).ok(), Some(7));
        fs::write(output.join("b.zip"), b"defX")?;
        assert_eq!(
            verify_files(&output, &files, true)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("digest mismatch for b.zip")
        );
        Ok(())
    }
}

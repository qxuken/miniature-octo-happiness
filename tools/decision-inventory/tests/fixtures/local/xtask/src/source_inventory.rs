#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn source_and_seed_snapshots_hash_different_scopes() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "scope").unwrap();
        let root = tmp.path();
        assert_eq!(snapshot(root).unwrap(), BTreeMap::new());
        assert_eq!(seeds(root).unwrap(), BTreeMap::new());
        let pin = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let sources = [
            "Cargo.toml",
            "Cargo.lock",
            "crates/lib/Cargo.toml",
            "crates/lib/mod.rs",
            "xtask/tests/raw.bin",
            "probe/tool.odin",
            "fuzz/seeds/input.json",
        ];
        let ignored = [
            "crates/lib/README",
            "probe/build/generated.rs",
            "xtask/target/output.rs",
            "fuzz/corpus/sample.json",
            "apps/artifacts/meta.json",
            "tests/.git/log.rs",
            "fuzz/seeds/raw.bin",
        ];
        let expected = |items: &[&str]| {
            items
                .iter()
                .map(|item| (item.to_string(), pin.to_owned()))
                .collect::<BTreeMap<_, _>>()
        };
        for name in sources.into_iter().chain(ignored) {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"abc").unwrap();
        }
        assert_eq!(snapshot(root).unwrap(), expected(&sources));
        assert_eq!(
            seeds(root).unwrap(),
            expected(&["fuzz/seeds/input.json", "fuzz/seeds/raw.bin"])
        );
        #[cfg(unix)]
        {
            let link = root.join("crates/lib/alias.rs");
            std::os::unix::fs::symlink(root.join("crates/lib/mod.rs"), &link).unwrap();
            assert_eq!(
                snapshot(root).unwrap_err().to_string(),
                format!("source symlink: {}", link.display())
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_nonregular_entry_with_a_source_extension_is_never_hashed() -> Result<()> {
        // Keep the path below the Unix socket limit even in a deeply nested checkout.
        let owner = crate::support::Scratch::new(Path::new("/tmp"), "kinds")?;
        let root = owner.path();
        let dir = root.join("src");
        fs::create_dir(&dir)?;
        let _socket = std::os::unix::net::UnixDatagram::bind(dir.join("socket.rs"))?;
        let source = dir.join("file.rs");
        fs::write(&source, b"abc")?;
        let found = snapshot(root);
        assert_eq!(
            found.ok(),
            Some(BTreeMap::from([("src/file.rs".to_owned(), sha(&source)?)]))
        );
        Ok(())
    }
}

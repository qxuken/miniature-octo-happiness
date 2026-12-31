#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn source_copy_omits_build_metadata_by_component_only() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "source-skip")?;
        let root = temp.path();
        let destination = root.join("copied");
        for file in FILES {
            let name = root.join(file);
            fs::create_dir_all(name.parent().unwrap())?;
            fs::write(name, "[package]\npublish=false")?;
        }
        fs::write(root.join("target.rs"), "module")?;
        let tracked = [
            "target/debug/program",
            "src/.git/version",
            "tools/__pycache__/entry",
            "target.rs",
        ]
        .map(String::from);
        let copied = copy_sources(root, &destination, &tracked);
        assert!(copied.is_ok(), "{copied:?}");
        let files = copied?;
        assert_eq!(files.len(), 4);
        assert_eq!(files.get("target.rs"), Some(&sha(&root.join("target.rs"))?));
        assert_eq!(fs::read_to_string(destination.join("target.rs"))?, "module");
        Ok(())
    }
}

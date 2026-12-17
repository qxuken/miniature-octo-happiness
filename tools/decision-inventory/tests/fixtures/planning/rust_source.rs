#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn depfile_enumeration_matches_exact_extension_and_visits_nested_outputs() {
        let tmp = Scratch::new(&std::env::temp_dir(), "source-deps").unwrap();
        let root = tmp.path();
        assert!(files(root, "d").unwrap().is_empty());
        fs::create_dir(root.join("nested.d")).unwrap();
        for p in ["a.d", "nested.d/b.d", "c.d.tmp", "README"] {
            fs::write(root.join(p), "").unwrap();
        }
        let mut found = files(root, "d").unwrap();
        found.sort();
        assert_eq!(found, [root.join("a.d"), root.join("nested.d/b.d")]);
        assert!(files(&root.join("missing"), "d").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn compile_only_the_delivered_private_consumer_offline() {
        let tmp = Scratch::new(&std::env::temp_dir(), "source-native").unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let consumer = root.join("examples/rust_package");
        fs::create_dir_all(consumer.join("src")).unwrap();
        fs::write(
            root.join(CONSUMER),
            r#"[package]
name="private-rust-consumer"
version="1.0.0"
edition="2024"
publish=false
license="MIT OR Apache-2.0"
[workspace]
"#,
        )
        .unwrap();
        fs::write(
            consumer.join("Cargo.lock"),
            "version = 4\n\n[[package]]\nname = \"private-rust-consumer\"\nversion = \"1.0.0\"\n",
        )
        .unwrap();
        fs::write(consumer.join("src/main.rs"),r#"fn main() { assert_eq!(std::env::args().nth(1).as_deref(),Some("fixture-source")); }"#).unwrap();
        let licenses = ["LICENSE-MIT".to_owned(), "LICENSE-APACHE".to_owned()];
        for name in &licenses {
            fs::write(root.join(name), name).unwrap();
        }
        let mut run = Run::new(root.clone());
        run.env.insert(path("CARGO_NET_OFFLINE"), path("true"));
        run.env
            .insert(path("CARGO_HOME"), path(root.join("offline")));
        let output = root.join("package");
        let p = qualify(&mut run, &output, &licenses, "fixture-source", None).unwrap();
        assert_eq!(run.root, root);
        assert_eq!(p.packages.len(), 1);
        assert_eq!(p.info["local_manifests"], json!([CONSUMER]));
        assert_eq!(p.info["native_compile_verified"], true);
        assert_eq!(p.info["linux_isolation_verified"], false);
        assert_eq!(p.info["consumer_sha256"].as_str().unwrap().len(), 64);
        for name in &licenses {
            let file = format!("examples/rust_package/{name}");
            assert_eq!(
                p.info["added_project_license_copies"][&file],
                sha(&root.join(name)).unwrap()
            );
            assert_eq!(
                fs::read_to_string(output.join("rust-source").join(file)).unwrap(),
                *name
            );
        }
        assert!(
            call(
                &mut run,
                &cmd(["cargo", "metadata", "--offline", "--locked"]),
                &root,
                10.
            )
            .is_err()
        );
        assert_eq!(run.root, root);
    }
}

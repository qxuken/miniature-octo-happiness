#[cfg(all(test, unix))]
pub(crate) mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::{fixture, script};
    // Commands resolve only in the scratch bin. No Docker service or toolchain is used.
    fn transcript(root: &Path, mode: &str) -> Result<Run> {
        let mut driver = fixture(root)?;
        let bin = root.join("bin");
        for name in FILES {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(
                file,
                if name == CONSUMER {
                    "[package]\npublish=false"
                } else {
                    "fixture"
                },
            )?;
        }
        fs::create_dir_all(root.join("other-registry"))?;
        fs::write(root.join("other-registry/Cargo.toml"), "other")?;
        fs::create_dir_all(root.join("registry"))?;
        fs::write(root.join("registry/Cargo.toml"), "registry")?;
        driver.env.insert(path("MODE"), path(mode));
        script(&bin.join("consumer"), r#"test "$1" = fixture-id"#)?;
        script(
            &bin.join("cargo"),
            r#"test "$2 $3" = '--offline --locked'
case "$1" in
metadata)
  if [ "$MODE" = multiple ]; then
    printf '{"packages":[{"manifest_path":"%s/registry/Cargo.toml","source":"registry+fixture"},{"manifest_path":"%s","publish":[],"license":"MIT OR Apache-2.0"},{"manifest_path":"%s/other-registry/Cargo.toml","source":"registry+other"}]}\n' "$FIXTURE" "$6" "$FIXTURE"
    exit 0
  fi
  printf '{"packages":[{"manifest_path":"%s","publish":[]},{"manifest_path":"%s/registry/Cargo.toml","source":"registry+fixture"}]}\n' "$6" "$FIXTURE" ;;
build)
  test "$8" = --target-dir
  /bin/cp "$FIXTURE/bin/consumer" "$9/consumer"
  printf 'consumer: %s %s/registry/Cargo.toml\n' "$7" "$FIXTURE" > "$9/consumer.d"
  if [ "$MODE" = multiple ]; then
    printf 'other: %s/other-registry/Cargo.toml\n' "$FIXTURE" >> "$9/consumer.d"
    printf 'test: %s/registry/Cargo.toml\n' "$FIXTURE" > "$9/tests.d"
    if [ -n "${BAD_DEP:-}" ]; then
      printf 'test: %s/src/lib.rs\n' "$FIXTURE" >> "$9/$BAD_DEP"
    fi
  fi
  printf '{"reason":"compiler-artifact","package_id":"registry","target":{"name":"helper"}}\n'
  printf '{"reason":"compiler-artifact","package_id":"fixture","target":{"name":"private-rust-consumer"},"executable":"%s/consumer"}\n' "$9" ;;
*) exit 3 ;;
esac"#,
        )?;
        container_transcript(&mut driver)?;
        Ok(driver)
    }

    pub(crate) fn container_transcript(driver: &mut Run) -> Result<()> {
        driver
            .env
            .insert(path("IMAGE"), path(format!("sha256:{}", "a".repeat(64))));
        script(
            &driver.root.join("bin/docker"),
            r#"case "$1" in
image) test "$4" = fixture-image;printf '%s' "$IMAGE" ;;
run)
  test "$2 $3" = '--rm --name'
  test "${16}" = "$IMAGE"
  printf '%s' "$4" > "$FIXTURE/created" ;;
rm) test "$2" = -f;printf '%s' "$3" > "$FIXTURE/retired" ;;
ps)
  test "$2" = -a
  printf 'unrelated\n'
  if [ "$MODE" = retained ]; then /bin/cat "$FIXTURE/created";fi ;;
*) exit 9 ;;
esac"#,
        )
    }

    #[test]
    fn delivered_local_license_is_preserved_while_its_missing_peer_is_copied() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "source-licenses")?;
        let root = tmp.path();
        let mut driver = transcript(root, "multiple")?;
        let existing = "examples/rust_package/LICENSE-MIT";
        let missing = "examples/rust_package/LICENSE-APACHE";
        let tracked = ["LICENSE-MIT", "LICENSE-APACHE", existing];
        for name in tracked {
            fs::write(root.join(name), name)?;
        }
        let out = root.join("out");
        let result = qualify(
            &mut driver,
            &out,
            &tracked.map(str::to_owned),
            "fixture-id",
            None,
        );
        assert!(result.is_ok(), "{:?}", result.as_ref().err());
        let copies = &result?.info["added_project_license_copies"];
        assert_eq!(copies.as_object().unwrap().len(), 1);
        assert_eq!(copies[missing], sha(&root.join("LICENSE-APACHE"))?);
        assert_eq!(
            fs::read_to_string(out.join("rust-source").join(existing))?,
            existing
        );
        Ok(())
    }

    #[test]
    fn all_registry_roots_are_allowed_without_admitting_the_checkout() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "source-registry")?;
        let root = tmp.path();
        let mut driver = transcript(root, "multiple")?;
        let licenses = ["LICENSE-MIT", "LICENSE-APACHE"];
        for name in licenses {
            fs::write(root.join(name), name)?;
        }
        let out = root.join("out");
        let result = qualify(
            &mut driver,
            &out,
            &licenses.map(str::to_owned),
            "fixture-id",
            None,
        );
        assert_eq!(result.as_ref().err().map(|e| e.to_string()), None);
        let profile = result?;
        assert_eq!(profile.info["native_compile_verified"], true);
        assert_eq!(profile.info["linux_isolation_verified"], false);
        assert_eq!(profile.info["local_manifests"], json!([CONSUMER]));
        assert!(!root.join("created").exists());
        for name in licenses {
            let key = format!("examples/rust_package/{name}");
            assert_eq!(
                profile.info["added_project_license_copies"][&key],
                sha(&root.join(name))?
            );
            assert_eq!(fs::read_to_string(out.join("rust-source").join(key))?, name);
        }
        for file in ["consumer.d", "tests.d"] {
            driver.env.insert(path("BAD_DEP"), path(file));
            let rejected = qualify(
                &mut driver,
                &root.join(file),
                &licenses.map(str::to_owned),
                "fixture-id",
                None,
            );
            assert!(
                matches!(rejected, Err(e) if e.to_string().starts_with("compiler dependency references original source: ") && e.to_string().ends_with(file))
            );
        }
        Ok(())
    }

    #[test]
    fn delivered_source_requires_the_inspected_image_and_tracked_container_absence() -> Result<()> {
        for mode in ["absent", "retained"] {
            let tmp = Scratch::new(&std::env::temp_dir(), "source-transcript")?;
            let root = dunce::canonicalize(tmp.path())?;
            let mut driver = transcript(&root, mode)?;
            let result = qualify(
                &mut driver,
                &root.join("out"),
                &[],
                "fixture-id",
                Some("fixture-image"),
            );
            assert_eq!(driver.root, root);
            assert!(root.join("created").is_file() && root.join("retired").is_file());
            let name = fs::read_to_string(root.join("created"))?;
            assert!(name.starts_with("weekend-source-"));
            assert_eq!(fs::read_to_string(root.join("retired"))?, name);
            assert_eq!(
                driver.commands.last().unwrap(),
                &json!(["docker", "ps", "-a", "--format={{.Names}}"])
            );
            if mode == "retained" {
                assert_eq!(
                    result.err().unwrap().to_string(),
                    "source isolation container remains"
                );
            } else {
                assert!(
                    matches!(&result, Ok(profile) if profile.info["owned_container_absent"] == true)
                );
                let profile = result?;
                assert_eq!(
                    profile.packages,
                    BTreeSet::from(["fixture".into(), "registry".into()])
                );
                assert_eq!(
                    profile.info["docker_image"],
                    format!("sha256:{}", "a".repeat(64))
                );
                for name in [
                    "native_compile_verified",
                    "linux_isolation_verified",
                    "owned_container_absent",
                ] {
                    assert_eq!(profile.info[name], true);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn all_dependency_files_are_collected_before_matching_their_contents() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "source-dependencies")?;
        let root = tmp.path();
        let expected = ["first.d", "second.d", "third.d"].map(|file| root.join(file));
        for path in &expected {
            fs::write(path, "dependency")?;
        }
        let mut actual = files(root, "d")?;
        actual.sort();
        assert_eq!(actual, expected);
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests_artifacts {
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
        fs::create_dir_all(root.join("registry"))?;
        fs::write(root.join("registry/Cargo.toml"), "registry")?;
        driver.env.insert(path("MODE"), path(mode));
        driver
            .env
            .insert(path("IMAGE"), path(format!("sha256:{}", "a".repeat(64))));
        script(&bin.join("consumer"), r#"test "$1" = fixture-id"#)?;
        script(
            &bin.join("cargo"),
            r#"test "$2 $3" = '--offline --locked'
case "$1" in
metadata)
  printf '{"packages":[{"manifest_path":"%s","publish":[]},{"manifest_path":"%s/registry/Cargo.toml","source":"registry+fixture"}]}\n' "$6" "$FIXTURE" ;;
build)
  test "$8" = --target-dir
  /bin/cp "$FIXTURE/bin/consumer" "$9/consumer"
  printf 'consumer: %s %s/registry/Cargo.toml\n' "$7" "$FIXTURE" > "$9/consumer.d"
  printf '{"reason":"compiler-artifact","package_id":"registry","target":{"name":"helper"}}\n'
  printf '{"reason":"compiler-artifact","package_id":"fixture","target":{"name":"private-rust-consumer"},"executable":"%s/consumer"}\n' "$9" ;;
*) exit 3 ;;
esac"#,
        )?;
        script(
            &bin.join("docker"),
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
        )?;
        Ok(driver)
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
}

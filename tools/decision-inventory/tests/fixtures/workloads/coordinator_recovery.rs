#[cfg(all(test, unix))]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};
    use serde_json::Value;

    #[test]
    fn interleaved_non_executables_cannot_replace_the_recovery_driver() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "coordinator-mixed")?;
        let source = tmp.path();
        let target = source.join("target");
        let app = source.join("apps/write-coordinator");
        fs::create_dir(&target)?;
        fs::create_dir_all(app.join("src"))?;
        fs::create_dir(app.join("tests"))?;
        fs::write(app.join("Cargo.toml"), "package")?;
        let mut rows = vec![];
        let mut expected = BTreeMap::new();
        for (name, file, kind, test) in [
            ("write-coordinator", "src/main.rs", "bin", false),
            ("writers", "tests/writers.rs", "test", true),
        ] {
            let binary = target.join(name);
            fs::write(&binary, name)?;
            fs::write(app.join(file), name)?;
            let mut row = json!({"reason":"compiler-artifact","manifest_path":app.join("Cargo.toml"),
                "target":{"name":name,"kind":[kind],"src_path":app.join(file)},"profile":{"test":test},"executable":binary});
            rows.push(row.clone());
            expected.insert(name.to_owned(), binary);
            row["executable"] = Value::Null;
            rows.push(row);
        }
        rows.push(json!({"reason":"build-finished","success":true}));
        let check = |rows: &[Value]| {
            artifacts(
                &rows
                    .iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>()
                    .join("\n"),
                source,
                &target,
            )
        };
        assert_eq!(check(&rows).ok(), Some(expected));
        rows[2]["target"]["name"] = json!("another-driver");
        assert_eq!(
            check(&rows).unwrap_err().to_string(),
            "unexpected executable target"
        );
        rows.remove(2);
        assert_eq!(
            check(&rows).unwrap_err().to_string(),
            "missing coordinator or recovery driver"
        );
        Ok(())
    }

    #[test]
    fn replay_moves_both_products_out_of_each_build_and_refuses_incomplete_schedules() {
        let temp =
            crate::support::Scratch::new(&std::env::temp_dir(), "coordinator-replay").unwrap();
        let root = temp.path();
        let context = setup(
            root,
            r#"
if test "$1" = -V;then echo 'cargo fixture';exit 0;fi
test "$1" = test
while test "$1" != --target-dir;do shift;done
target=$2
mkdir -p "$target"
directory="$PWD/apps/write-coordinator"
for name in write-coordinator writers; do
  case "$name" in
    write-coordinator) kind=bin; unit=false; src=src/main.rs ;;
    writers) kind=test; unit=true; src=tests/writers.rs ;;
  esac
  cp "$FIXTURES/$name" "$target/$name"
  printf '{"reason":"compiler-artifact","manifest_path":"%s/Cargo.toml","target":{"name":"%s","kind":["%s"],"src_path":"%s/%s"},"profile":{"test":%s},"executable":"%s/%s"}\n' "$directory" "$name" "$kind" "$directory" "$src" "$unit" "$target" "$name"
done
"#,
        );
        let bin = root.join("transcripts");
        script(&bin.join("write-coordinator"), "exit 2");
        script(
            &bin.join("writers"),
            r#"
name=pending_restore::restored_pending_pairs_replay_once_and_preserve_retained_roots
test -f "$WEEKEND_PENDING_RESTORE_BINARY"
test "$TMPDIR" = "$PWD"
test "$TMP" = "$PWD"
test "$TEMP" = "$PWD"
case "$1" in
  --list) test "$4" = "$name";echo "$name: test";exit 0 ;;
  --exact) test "$2" = "$name"; test "$3" = --nocapture ;;
  *) exit 2 ;;
esac
echo 'running 1 test'
for prefix in 0 1;do
  case "$prefix" in
    0) revision=5;value=42;sequence=1 ;;
    1) revision=6;value=99;sequence=2 ;;
  esac
  for forwarded in 0 1;do
    if test -e "$FIXTURES/incomplete" && test "$prefix$forwarded" = 11;then continue;fi
    echo "pending-restore prefix=$prefix forwarded=$forwarded revision=$revision value=$value receipt_sequence=$sequence second_reply_lost=true local_replay_stable=true retained_roots=2 originals_preserved=true"
  done
done
echo "test $name ... ok"
echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.2s'
"#,
        );
        let package = root.join("input");
        let source = package.join("rust-source");
        for (file, data) in FIXTURES {
            let target = source.join(file);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, data).unwrap();
        }
        let app = source.join("apps/write-coordinator");
        fs::create_dir(app.join("src")).unwrap();
        fs::write(app.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(app.join("Cargo.toml"), "fixture").unwrap();
        let id = "a".repeat(40);
        let manifest = json!({"verified":true,"source":id,"source_id":id,"rust_source":{"native_compile_verified":true},"sha256":delivery::inventory(&package).unwrap()});
        fs::write(package.join("manifest.json"), manifest.to_string()).unwrap();
        let replay = |output: &Path| {
            run(
                &context,
                Options {
                    package: package.clone(),
                    output: output.into(),
                    expected_source: id.clone(),
                },
            )
        };
        let result = root.join("positive");
        let success = replay(&result);
        assert!(success.is_ok(), "{success:?}");
        let record = delivery::read_json(&result.join("evidence.json")).unwrap();
        assert_eq!(record["passed"], true);
        assert_eq!(record["package_unchanged"], true);
        assert_eq!(record["commands"].as_array().unwrap().len(), 10);
        for profile in ["debug", "release"] {
            let build = record["commands"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["name"] == format!("{profile}-build"))
                .unwrap();
            let args = build["argv"].as_array().unwrap();
            assert_eq!(
                args.iter().filter(|arg| *arg == "--release").count(),
                usize::from(profile == "release")
            );
            let evidence = &record["profiles"][profile];
            assert_eq!(evidence["verified"], true);
            assert_eq!(evidence["build_paths_retired"], true);
            for (role, name) in [("driver", "writers"), ("cli", "write-coordinator")] {
                assert!(!result.join("cargo-target").join(name).exists());
                assert_eq!(
                    evidence[format!("{role}_sha256")],
                    sha(&result.join("binaries").join(profile).join(name)).unwrap()
                );
            }
            assert_eq!(
                fs::read_dir(result.join(format!("runtime-{profile}")))
                    .unwrap()
                    .count(),
                0
            );
        }
        fs::write(bin.join("incomplete"), "").unwrap();
        let rejected = root.join("incomplete");
        assert_eq!(
            replay(&rejected).unwrap_err().to_string(),
            "unexpected recovery test output"
        );
        let receipt = delivery::read_json(&rejected.join("evidence.json")).unwrap();
        assert_eq!(receipt["passed"], false);
        assert_eq!(receipt["profiles"]["debug"]["verified"], false);
        assert!(receipt["profiles"].get("release").is_none());
        assert_eq!(delivery::verified(&package).unwrap(), manifest);
        // The outer manifest still agrees with the package. The second
        // source must independently agree with the compiled-in fixture.
        let changed = FIXTURES[1].0;
        fs::write(source.join(changed), "stale").unwrap();
        let mut updated = manifest;
        updated["sha256"][format!("rust-source/{changed}")] =
            json!(sha(&source.join(changed)).unwrap());
        fs::write(package.join("manifest.json"), updated.to_string()).unwrap();
        let failure = replay(&root.join("stale")).err().map(|e| e.to_string());
        assert_eq!(
            failure,
            Some(format!(
                "delivered recovery fixture differs from compiled oracle: {changed}"
            ))
        );
        // Keep the row count, earlier prefix and completion intact. The last
        // schedule must independently attest the revision after recovery.
        let transcript = fs::read_to_string(result.join("debug-recover.stdout.log")).unwrap();
        let wrong = transcript.replacen(
            "prefix=1 forwarded=1 revision=6",
            "prefix=1 forwarded=1 revision=5",
            1,
        );
        assert_ne!(wrong, transcript);
        assert_eq!(
            validate(&wrong, b"")
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("missing, reordered or incorrect recovery schedule")
        );
    }
}

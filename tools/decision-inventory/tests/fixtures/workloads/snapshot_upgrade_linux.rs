#[cfg(test)]
mod tests_workloads {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn offline_follower_checks_the_reopened_slot_and_both_oracles() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "offline-follower").unwrap();
        let root = tmp.path();
        let mut context = setup(root, "exit 1");
        let file = root.join("export");
        fs::write(&file, b"image").unwrap();
        let digest = sha(&file).unwrap();
        context.env.insert("DIGEST".into(), digest.clone().into());
        context.env.insert("STREAM".into(), STREAM.into());
        script(
            &root.join("transcripts/docker"),
            r#"
case "$1" in
cp) case "$2" in
    *:/data/follower) mkdir "$3"; printf image >"$3/replica-1.wdb" ;;
    *:/data/source/*) mkdir "$3" ;;
    *) exit 0 ;;
    esac ;;
exec) case "$3" in
    sha256sum) printf '%s  %s\n' "$DIGEST" "$4" ;;
    *-weekend-replicate) case "$4" in
        status) echo "follower durable_revision=7 stream=$STREAM digest=$DIGEST";echo 'selected_slot=Some(1)' ;;
        follower-init) exit 0 ;;
        *) exit 2 ;;
    esac ;;
    *-fixture) test "$4" = check && test "$5" = /data/follower/replica-1.wdb && test "$6" = 7 ;;
    *) exit 3 ;;
esac ;;
*) exit 4 ;;
esac
"#,
        );
        let mut c = Campaign::detached(&context, &root.join("result"), "offline follower").unwrap();
        let receiver = Follower::new(&format!("sha256:{}", "a".repeat(64))).unwrap();
        let identity = "7".repeat(32);
        receiver.initialize(&mut c, &identity).unwrap();
        receiver
            .credentials(&mut c, &root.join("server"), &root.join("client"))
            .unwrap();
        let expected = Receipt {
            revision: 7,
            stream: STREAM.into(),
            digest: digest.clone(),
        };
        receiver
            .offline(&mut c, 1, &identity, &expected, &file, "current")
            .unwrap();
        let mirror = root.join("mirror");
        fs::create_dir(&mirror).unwrap();
        fs::write(mirror.join("stale"), "old").unwrap();
        receiver.copy_follower(&mut c, &mirror, "current").unwrap();
        assert_eq!(fs::read(mirror.join("replica-1.wdb")).unwrap(), b"image");
        assert!(!mirror.join("stale").exists());
        fs::write(&file, b"different").unwrap();
        let err = receiver
            .offline(&mut c, 0, &identity, &expected, &file, "stale")
            .unwrap_err();
        assert_eq!(err.to_string(), "Linux selected image differs from export");
        let endpoint = Endpoint {
            cli: file.clone(),
            fixture: file,
            source: root.to_owned(),
            inventory: Default::default(),
            cli_hash: digest.clone(),
            fixture_hash: digest.clone(),
        };
        for label in ["current", "historical"] {
            c.evidence["linux_binaries"][label] = json!({"cli":digest,"fixture":digest});
        }
        fs::create_dir(c.output.join("linux-seed")).unwrap();
        c.evidence["linux_seed_sha256"] = json!({});
        assert!(receiver.verify(&mut c, [&endpoint, &endpoint]).is_ok());
    }
}

#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};

    #[test]
    fn preparation_tracks_both_copied_executables_and_the_archived_lock() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "snapshot-seeds").unwrap();
        let root = tmp.path();
        let context = setup(root, "exit 1");
        let mut c =
            Campaign::detached(&context, &root.join("out"), "snapshot preparation").unwrap();
        let archive = c.output.join("historical.tar");
        let fixture = root.join("fixture.rs");
        let lock = root.join("Cargo.lock");
        for (file, bytes) in [(&archive, "archive"), (&fixture, "driver"), (&lock, "lock")] {
            fs::write(file, bytes).unwrap();
        }
        fs::copy(&archive, c.output.join("current.tar")).unwrap();
        let exe = root.join("app");
        fs::write(&exe, "app").unwrap();
        for (name, file) in [
            ("ARCHIVE", &archive),
            ("FIXTURE", &fixture),
            ("LOCK", &lock),
            ("APP", &exe),
        ] {
            c.env.insert(name.into(), sha(file).unwrap().into());
        }
        c.env.insert("OLD".into(), "a".repeat(40).into());
        c.env.insert("NEW".into(), "b".repeat(40).into());
        script(
            &root.join("transcripts/docker"),
            r#"
case "$1" in
image) echo "$4" ;;
volume|run) exit 0 ;;
cp) printf app > "$3" ;;
exec)
 case "$2" in
 --workdir) echo '{"reason":"compiler-artifact","target":{"name":"weekend_db"},"filenames":["/data/build/weekend_db.rlib"]}' ;;
 *) case "$3" in
    findmnt) echo 'ext4 fixture /data' ;;
    sha256sum)
        case "$4" in
        /seed/*.tar) value=$ARCHIVE ;;
        /seed/fixture.rs) value=$FIXTURE ;;
        */Cargo.lock) value=$LOCK ;;
        *) value=$APP ;;
        esac
        printf '%s  %s\n' "$value" "$4" ;;
    */historical-fixture) echo "$OLD" ;;
    */current-fixture) echo "$NEW" ;;
    *) echo fixture ;;
    esac ;;
 esac ;;
*) exit 1 ;;
esac
"#,
        );
        let image = format!("sha256:{}", "1".repeat(64));
        let follower = Follower::new(&image).unwrap();
        let endpoint = Endpoint {
            cli: exe.clone(),
            fixture: fixture.clone(),
            source: root.to_owned(),
            inventory: Default::default(),
            cli_hash: sha(&exe).unwrap(),
            fixture_hash: sha(&fixture).unwrap(),
        };
        for (name, commit) in [("historical", "a".repeat(40)), ("current", "b".repeat(40))] {
            c.evidence["sources"][name]["commit"] = json!(commit);
        }
        let result = follower.prepare(&mut c, [&endpoint, &endpoint], &fixture);
        assert!(result.is_ok(), "{result:?}");
        for name in ["historical", "current"] {
            let record = &c.evidence["linux_binaries"][name];
            assert_eq!(
                record["runtime_source_id"],
                c.evidence["sources"][name]["commit"]
            );
            assert_eq!(record["lock_sha256"], sha(&lock).unwrap());
            for kind in ["cli", "fixture"] {
                assert_eq!(record[kind], sha(&exe).unwrap());
                assert_eq!(
                    fs::read(c.output.join(format!("linux-binaries/{name}-{kind}"))).unwrap(),
                    b"app"
                );
            }
        }
    }
}

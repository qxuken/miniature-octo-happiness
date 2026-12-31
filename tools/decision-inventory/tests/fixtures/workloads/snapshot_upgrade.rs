#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn independent_endpoint_drift_and_distinct_local_and_durable_revisions() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "offline-upgrade").unwrap();
        let source = temp.path().join("src");
        fs::create_dir(&source).unwrap();
        let paths = [
            temp.path().join("cli"),
            temp.path().join("fixture"),
            source.join("entry.rs"),
        ];
        for file in &paths {
            fs::write(file, "original").unwrap();
        }
        let endpoint = Endpoint {
            source: source.clone(),
            inventory: inventory(&source, &[]).unwrap(),
            cli: paths[0].clone(),
            fixture: paths[1].clone(),
            cli_hash: sha(&paths[0]).unwrap(),
            fixture_hash: sha(&paths[1]).unwrap(),
        };
        assert!(endpoint.unchanged().unwrap());
        for path in &paths {
            fs::write(path, "changed").unwrap();
            assert!(!endpoint.unchanged().unwrap());
            fs::write(path, "original").unwrap();
        }
        let ack = Receipt {
            revision: 7,
            stream: STREAM.into(),
            digest: "d".repeat(64),
        };
        let output = format!(
            "local verified_revision=11\nfollower durable_revision=7 stream={STREAM} digest={}",
            ack.digest
        );
        assert!(check_poll(&output, 11, &ack).is_ok());
        assert!(check_poll(&output, 7, &ack).is_err());
        assert!(
            check_poll(
                &output.replace("durable_revision=7", "durable_revision=11"),
                11,
                &ack
            )
            .is_err()
        );
        assert!(check_poll(&format!("{output}\nlocal verified_revision=11"), 11, &ack).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn shipment_receipts_must_match_the_selected_reopened_image() {
        // The shell only reads scripts from the owned campaign directory.
        // The example address is a CLI argument. No socket is opened.
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "offline-shipment").unwrap();
        let root = temp.path();
        let run = Run::new(root.to_owned());
        let mut c = Campaign::detached(&run, &root.join("output"), "offline transfer").unwrap();
        let cli = PathBuf::from("/bin/sh");
        let source = c.output.join("primary.wdb");
        fs::write(&source, "one").unwrap();
        let digest = sha(&source).unwrap();
        let row = format!("follower durable_revision=3 stream={STREAM} digest={digest}");
        let ship = |body: &str| fs::write(root.join("ship"), body).unwrap();
        let send = format!(
            r#"echo "local captured_revision=3 stream=$2"
case "$6" in */wrong/cert.der) echo 'transfer not confirmed' >&2; exit 1;; esac
printf one > "$3"
echo '{row}'"#
        );
        ship(&send);
        fs::write(
            root.join("poll"),
            format!("echo 'local verified_revision=4'\necho '{row}'"),
        )
        .unwrap();
        fs::write(
            root.join("status"),
            format!("echo 'selected_slot=Some(1)'\necho '{row}'"),
        )
        .unwrap();
        fs::write(root.join("check"), r#"[ "$2" = 3 ] && [ -f "$1" ]"#).unwrap();
        fs::write(root.join("keygen"), r#"printf prepared > "$1""#).unwrap();
        let endpoint = Endpoint {
            source: root.into(),
            cli: cli.clone(),
            fixture: cli,
            inventory: Default::default(),
            cli_hash: String::new(),
            fixture_hash: String::new(),
        };
        let scenario = Scenario {
            endpoints: [&endpoint, &endpoint],
            source,
            follower: c.output.join("replica"),
            identity: "a".repeat(32),
            client: c.output.join("client"),
            server: c.output.join("server"),
            wrong: c.output.join("wrong"),
            linux: None,
        };
        scenario.prepare_credentials(&mut c).unwrap();
        for p in [&scenario.client, &scenario.server, &scenario.wrong] {
            assert_eq!(fs::read(p).unwrap(), b"prepared");
        }
        let address = "127.0.0.1:12345".parse().unwrap();
        assert!(
            scenario
                .ship(&mut c, 0, address, 3, true)
                .unwrap()
                .is_none()
        );
        assert!(!c.output.join("unconfirmed-export").exists());
        let shipment = c.evidence["commands"].as_array().unwrap().last().unwrap();
        assert_eq!(shipment["name"], "ship-3-wrong-pin");
        assert_eq!(
            shipment["argv"][4],
            json!(c.output.join("unconfirmed-export"))
        );
        let (ack, export) = scenario
            .ship(&mut c, 0, address, 3, false)
            .unwrap()
            .unwrap();
        assert_eq!(ack.digest, digest);
        let (repeat, second) = scenario
            .ship_export(&mut c, 1, address, 3, false, true)
            .unwrap()
            .unwrap();
        assert_eq!(repeat, ack);
        assert_ne!(second, export);
        assert_eq!(fs::read(second).unwrap(), b"one");
        scenario
            .poll(&mut c, 1, address, 4, &ack, "recheck")
            .unwrap();
        assert!(scenario.poll(&mut c, 0, address, 3, &ack, "stale").is_err());
        fs::create_dir(&scenario.follower).unwrap();
        let selected = scenario.follower.join("replica-1.wdb");
        fs::write(scenario.follower.join("replica-0.wdb"), "ignored").unwrap();
        fs::write(&selected, "one").unwrap();
        scenario
            .offline(&mut c, 1, &ack, &export, "reopen")
            .unwrap();
        fs::write(&selected, "two").unwrap();
        let err = scenario
            .offline(&mut c, 0, &ack, &export, "damaged")
            .unwrap_err();
        assert!(
            err.to_string().contains("reopened follower image differs"),
            "{err}"
        );
        ship(
            &send
                .replace("printf one", "printf two")
                .replace("revision=3", "revision=5"),
        );
        let err = scenario.ship(&mut c, 0, address, 5, false).unwrap_err();
        assert!(
            err.to_string()
                .contains("export and durable receipt mismatch"),
            "{err}"
        );
    }
    #[cfg(unix)]
    #[test]
    fn endpoint_binds_the_frozen_commit_lock_and_linked_library() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "snapshot-build").unwrap();
        let root = temp.path();
        let (run, head) = crate::source_archive::tests_workloads::frozen(root);
        let mut campaign =
            Campaign::detached(&run, &root.join("proof"), "snapshot archive").unwrap();
        let fixture = root.join("fixture.rs");
        fs::write(&fixture,r#"fn main(){assert_eq!(std::env::args().nth(1).unwrap(),"identity"); println!("{}",weekend_db::version::SOURCE_ID);}"#).unwrap();
        let endpoint = endpoint(&mut campaign, "old", "HEAD", &fixture).unwrap();
        assert!(endpoint.unchanged().unwrap());
        let build = &campaign.evidence["binaries"]["old"];
        assert_eq!(campaign.evidence["sources"]["old"]["commit"], head);
        assert_eq!(build["runtime_source_id"], head);
        assert_eq!(
            build["lock_sha256"],
            sha(&campaign.output.join("old-Cargo.lock")).unwrap()
        );
        assert_eq!(build["cli"], sha(&endpoint.cli).unwrap());
        assert_eq!(build["fixture"], sha(&endpoint.fixture).unwrap());
        let output = campaign
            .command(vec![path(&endpoint.cli)], "runtime-source", None, 10.)
            .unwrap();
        assert_eq!(output, head);
        fs::write(endpoint.source.join("src/lib.rs"), "changed").unwrap();
        assert!(!endpoint.unchanged().unwrap());
    }
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use crate::serialization_scale::offline_tools::{script, setup};
    fn prepare(root: &Path) -> Run {
        let context = setup(
            root,
            r#"
if test "$1" = -V;then echo cargo-fixture;exit 0;fi
while test "$1" != --target-dir;do shift;done
mkdir -p "$2/release"
cp "$FIXTURES/cli" "$2/release/weekend-replicate"
if test -f "$FIXTURES/credential"; then
    cp "$FIXTURES/credential" "$2/librcgen.rlib"
    printf '{"reason":"compiler-artifact","target":{"name":"rcgen"},"filenames":["%s/librcgen.rlib"]}\n' "$2"
fi
printf library > "$2/libcore.rlib"
printf '{"reason":"compiler-artifact","target":{"name":"weekend_db"},"filenames":["%s/libcore.rlib"]}\n' "$2"
"#,
        );
        let bin = root.join("transcripts");
        script(
            &bin.join("rustc"),
            r#"
if test "$1" = -Vv;then echo compiler-fixture;exit 0;fi
while test "$1" != -o;do shift;done
cp "$FIXTURES/driver" "$2"
"#,
        );
        script(
            &bin.join("driver"),
            r#"
case "$1" in
identity) echo "$WEEKEND_DB_SOURCE_ID" ;;
create) echo 3 > "$2" ;;
advance) echo "$3" > "$2" ;;
check) read revision < "$2"; test "$revision" = "$3" ;;
*) exit 1 ;;
esac
"#,
        );
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::write(root.join(FIXTURE), "fn main() {}").unwrap();
        context
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn preparation_and_retirement_failures_keep_their_distinct_diagnostics() {
        for still_present in [false, true] {
            let tmp =
                crate::support::Scratch::new(&std::env::temp_dir(), "upgrade-cleanup").unwrap();
            let root = tmp.path();
            let context = prepare(root);
            let bin = root.join("transcripts");
            script(
                &bin.join("cli"),
                r#"test "$1" = describe;echo "file_identity=22222222222222222222222222222222""#,
            );
            script(
                &bin.join("docker"),
                r#"
case "$1 $2" in
   "image inspect") echo different ;;
   "rm -f") echo "$3" > "$FIXTURES/removed" ;;
   "volume rm"|"volume ls") exit 0 ;;
   "ps -a") if test -e "$FIXTURES/still-present";then cat "$FIXTURES/removed";fi ;;
   *) exit 2 ;;
esac
"#,
            );
            if still_present {
                fs::write(bin.join("still-present"), "").unwrap();
            }
            let output = root.join("result");
            let result = run(
                &context,
                Options {
                    output: output.clone(),
                    historical: "HEAD".into(),
                    current: "HEAD".into(),
                    docker_image: Some(format!("sha256:{}", "b".repeat(64))),
                },
            );
            let message = if still_present {
                "local Docker image identity mismatch; private Docker resource still exists"
            } else {
                "local Docker image identity mismatch"
            };
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some(message)
            );
            let proof = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
            assert_eq!(proof["docker"]["cleanup_verified"], !still_present);
            assert_eq!(proof["verified"], false);
            assert_eq!(proof["private_credentials_retained"], false);
        }
    }
    #[test]
    fn duplicated_identity_blocks_the_upgrade_before_the_follower_is_initialized() {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "mixed-identity").unwrap();
        let root = tmp.path();
        let context = prepare(root);
        let bin = root.join("transcripts");
        script(
            &bin.join("cli"),
            r#"
test "$1" = describe
echo "file_identity=$3 file_identity=$3"
"#,
        );
        let output = root.join("result");
        let err = run(
            &context,
            Options {
                output: output.clone(),
                historical: "HEAD".into(),
                current: "HEAD".into(),
                docker_image: None,
            },
        )
        .unwrap_err();
        assert_eq!(err.to_string(), "invalid or duplicate CLI file identity");
        let report = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        for name in ["historical", "current"] {
            assert_eq!(
                report["binaries"][name]["lock_sha256"],
                sha(&output.join(format!("{name}-Cargo.lock"))).unwrap()
            );
        }
        assert_eq!(report["verified"], false);
        assert_eq!(
            fs::read_dir(output.join("work/follower")).unwrap().count(),
            0
        );
    }
    #[test]
    fn retries_reopen_the_old_durable_revision_before_advancing_the_follower() {
        verify_retry(false);
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn offline_upgrade_mirrors_each_reopened_image_and_repeats_only_revision_five() {
        verify_retry(true);
    }

    #[test]
    fn windows_controller_checks_credential_libraries_and_reopened_revisions() {
        crate::support::windows_controller(|| verify_retry(false));
    }

    fn verify_retry(remote: bool) {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "snapshot-retry").unwrap();
        let root = tmp.path();
        let mut context = prepare(root);
        let bin = root.join("transcripts");
        if win() {
            fs::write(bin.join("credential"), b"fixture").unwrap();
        }
        if remote {
            context
                .env
                .insert("WDB_FIXTURE_REMOTE".into(), path(bin.join("remote")));
            script(
                &bin.join("docker"),
                r#"
case "$1 $2" in
   "rm -f"|"volume rm"|"volume ls"|"ps -a") exit 0 ;;
   *) exit 1 ;;
esac
"#,
            );
            fs::write(bin.join("app"), "retained fixture").unwrap();
        }
        let expected = [3, 4, 5].map(|revision| {
            let image = bin.join("example");
            fs::write(&image, format!("{revision}\n")).unwrap();
            let digest = sha(&image).unwrap();
            fs::write(
                bin.join(format!("receipt-{revision}")),
                format!("follower durable_revision={revision} stream={STREAM} digest={digest}\n"),
            )
            .unwrap();
            digest
        });
        // No network. The ready line exercises the supervisor protocol, and
        // the stand-in process exits independently even if a trial aborts.
        script(
            &bin.join("cli"),
            r#"
case "$1" in
describe) echo "file_identity=22222222222222222222222222222222" ;;
follower-init) test -d "$2" ;;
keygen) mkdir "$2"; echo discard > "$2/key.der" ;;
serve) echo "ready 127.0.0.1:12345"; exec /bin/sleep 5 ;;
ship)
    read revision < "$2"
    echo "local captured_revision=$revision stream=$3"
    case "$7" in */wrong/cert.der) echo 'transfer not confirmed' >&2;exit 1;;esac
    echo "$revision" > "$4"
    echo "$revision" > "${2%/*}/follower/replica-1.wdb"
    cat "$FIXTURES/receipt-$revision"
    ;;
poll)
    read local < "$2"
    read durable < "${2%/*}/follower/replica-1.wdb"
    echo "local verified_revision=$local"
    cat "$FIXTURES/receipt-$durable"
    ;;
status)
    read revision < "$2/replica-1.wdb"
    echo 'selected_slot=Some(1)'
    cat "$FIXTURES/receipt-$revision"
    ;;
*) exit 2 ;;
esac
"#,
        );
        let output = root.join("results");
        let result = run(
            &context,
            Options {
                output: output.clone(),
                historical: "HEAD".into(),
                current: "HEAD".into(),
                docker_image: remote.then(|| format!("sha256:{}", "b".repeat(64))),
            },
        );
        assert_eq!(result.as_ref().err().map(|err| format!("{err:#}")), None);
        let proof = crate::delivery::read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(proof["verified"], true);
        if win() {
            for name in ["historical", "current"] {
                assert_eq!(
                    proof["binaries"][name]["credential_rlib"],
                    sha(&bin.join("credential")).unwrap()
                );
            }
        }
        if remote {
            assert_eq!(proof["docker"]["cleanup_verified"], true);
            assert_eq!(proof["linux_sources_and_binaries_unchanged"], true);
            assert_eq!(proof["offline_servers"], json!([2, 3, 1, 2, 3]));
            assert_eq!(
                proof["repeat_ship"],
                json!({"revision":5,"same_receipt_and_export":true})
            );
            assert_eq!(
                sha(&output.join("work/repeat-export-5.wdb")).unwrap(),
                expected[2]
            );
            assert_eq!(sha(&bin.join("remote/replica-1.wdb")).unwrap(), expected[2]);
        } else {
            assert!(proof["repeat_ship"].is_null());
        }
        assert_eq!(
            proof["wrong_pin"],
            json!({"local_capture":4,"follower_durable_before_and_after":3,"follower_files_unchanged":true})
        );
        assert_eq!(proof["repeat_poll_files_unchanged"], true);
        assert_eq!(proof["retained_revision"], 2);
        assert_eq!(proof["private_credentials_retained"], false);
        assert_eq!(proof["receipts"].as_array().unwrap().len(), 3);
        for (i, digest) in expected.iter().enumerate() {
            let rev = i + 3;
            assert_eq!(
                proof["receipts"][i],
                json!({"revision":rev,"stream":STREAM,"digest":digest})
            );
            assert_eq!(
                &sha(&output.join(format!("work/export-{rev}.wdb"))).unwrap(),
                digest
            );
        }
        assert_eq!(
            sha(&output.join("work/follower/replica-1.wdb")).unwrap(),
            expected[2]
        );
        let log = fs::read_to_string(output.join("poll-after-wrong-pin.stdout.log")).unwrap();
        assert!(log.contains("local verified_revision=4"));
        assert!(log.contains("follower durable_revision=3"));
        assert_endpoint_logs(&output);
    }

    fn assert_endpoint_logs(dir: &Path) {
        for endpoint in [0, 1] {
            for phase in [
                "new-reopens-3",
                "old-reopens-3",
                "new-reopens-4",
                "old-reopens-5",
                "new-reopens-5",
            ] {
                let name = format!("{phase}-oracle-{endpoint}.stdout.log");
                assert!(dir.join(&name).is_file());
            }
            assert!(
                dir.join(format!("final-primary-{endpoint}.stdout.log"))
                    .is_file()
            );
        }
    }

    #[cfg(target_os = "macos")]
    impl Campaign<'_> {
        // Record the directory-policy input only. No ACLs or real keys.
        pub(super) fn record_directories(&mut self, entries: &[(&str, &Path)]) -> Result<()> {
            assert!(self.evidence["commands"].as_array().unwrap().is_empty());
            for &(label, dir) in entries {
                assert_eq!(dir, self.run.root.join(label));
                assert!(dir.is_dir());
                self.evidence["directories"][label] = json!(dir);
            }
            Ok(())
        }

        pub(super) fn shipper(
            &mut self,
            args: Vec<OsString>,
            label: &str,
            expected: Option<&str>,
            timeout: f64,
        ) -> Result<String> {
            let bin = self.run.root.join("transcripts");
            let remote = bin.join("remote");
            if self.env.get(std::ffi::OsStr::new("WDB_FIXTURE_REMOTE")) != Some(&path(&remote)) {
                return self.command(args, label, expected, timeout);
            }
            let argv = args.iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>();
            let replica = remote.join("replica-1.wdb");
            let receipt = || -> Result<String> {
                let revision = fs::read_to_string(&replica)?;
                Ok(fs::read_to_string(
                    bin.join(format!("receipt-{}", revision.trim())),
                )?)
            };
            let out = match argv.as_slice() {
                [_, "keygen", dir] => {
                    fs::create_dir(dir)?;
                    fs::write(Path::new(dir).join("key.der"), "discard")?;
                    fs::write(Path::new(dir).join("cert.der"), "public")?;
                    String::new()
                }
                [_, "advance", file, rev] => {
                    fs::write(file, format!("{rev}\n"))?;
                    String::new()
                }
                [
                    _,
                    "ship",
                    file,
                    STREAM,
                    dest,
                    _,
                    _,
                    certificate,
                    "--attempts",
                    "1",
                ] => {
                    let bytes = fs::read_to_string(file)?;
                    let mut out =
                        format!("local captured_revision={} stream={STREAM}\n", bytes.trim());
                    let wrong = certificate.ends_with("/wrong/cert.der");
                    ensure!(wrong == expected.is_some());
                    if !wrong {
                        fs::write(dest, &bytes)?;
                        fs::write(&replica, &bytes)?;
                        out.push_str(&receipt()?);
                    }
                    out
                }
                [_, "poll", file, STREAM, _, _, _] => format!(
                    "local verified_revision={}\n{}",
                    fs::read_to_string(file)?.trim(),
                    receipt()?
                ),
                [_, "status", dir, STREAM, _] => {
                    ensure!(fs::read(Path::new(dir).join("replica-1.wdb"))? == fs::read(&replica)?);
                    format!("selected_slot=Some(1)\n{}", receipt()?)
                }
                [_, "check", file, rev] => {
                    ensure!(fs::read_to_string(file)?.trim() == *rev);
                    String::new()
                }
                _ => anyhow::bail!("unexpected client operation {label}"),
            };
            fs::write(self.output.join(format!("{label}.stdout.log")), &out)?;
            Ok(out)
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn offline_credential_setup_stages_all_three_directories_before_generation() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "credential-order")?;
        let root = tmp.path();
        let context = setup(root, "exit 1");
        let fixture = root.join("transcripts/keygen");
        script(
            &fixture,
            r#"
test "$1" = keygen
test -d "$2"
printf '%s' "$2" > "$2/request"
"#,
        );
        let endpoint = Endpoint {
            cli: root.join("unavailable"),
            fixture,
            source: root.to_owned(),
            inventory: Default::default(),
            cli_hash: String::new(),
            fixture_hash: String::new(),
        };
        let scenario = Scenario {
            endpoints: [&endpoint, &endpoint],
            source: root.join("unused"),
            follower: root.join("follower"),
            identity: "a".repeat(32),
            client: root.join("client"),
            server: root.join("server"),
            wrong: root.join("wrong"),
            linux: None,
        };
        let mut c =
            Campaign::detached(&context, &root.join("proof"), "offline directory ordering")?;
        let result = scenario.fixture_credentials(&mut c);
        assert!(result.is_ok(), "{result:?}");
        for name in ["client", "server", "wrong"] {
            let dir = root.join(name);
            assert_eq!(c.evidence["directories"][name], json!(dir));
            assert_eq!(
                fs::read_to_string(dir.join("request")).ok().as_deref(),
                dir.to_str()
            );
        }
        assert_eq!(c.evidence["commands"].as_array().unwrap().len(), 3);
        assert!(scenario.fixture_credentials(&mut c).is_err());
        assert_eq!(c.evidence["commands"].as_array().unwrap().len(), 3);
        Ok(())
    }

    #[cfg(target_os = "macos")]
    // Direct execution keeps repeated mutations independent of archive setup.
    #[test]
    fn offline_finite_follower_requires_reopened_slots_and_stable_retry() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "upgrade-execute")?;
        let root = tmp.path();
        let mut run = Run::new(root.into());
        let bin = root.join("transcripts");
        fs::create_dir(&bin)?;
        run.env
            .insert("WDB_FIXTURE_REMOTE".into(), path(bin.join("remote")));
        let mut c = Campaign::detached(&run, &root.join("result"), "scripted follower")?;
        let receiver = linux::Follower::new(&format!("sha256:{}", "e".repeat(64)))?;
        let endpoint = Endpoint {
            cli: bin.join("cli"),
            fixture: bin.join("driver"),
            source: root.to_owned(),
            inventory: Default::default(),
            cli_hash: String::new(),
            fixture_hash: String::new(),
        };
        let scenario = Scenario {
            endpoints: [&endpoint, &endpoint],
            source: root.join("primary.wdb"),
            follower: root.join("mirror"),
            identity: "e".repeat(32),
            client: root.join("client"),
            server: root.join("server"),
            wrong: root.join("wrong"),
            linux: Some(&receiver),
        };
        fs::create_dir(&scenario.follower)?;
        for revision in 3..=5 {
            let file = bin.join("template");
            fs::write(&file, format!("{revision}\n"))?;
            fs::write(
                bin.join(format!("receipt-{revision}")),
                format!(
                    "follower durable_revision={revision} stream={STREAM} digest={}\n",
                    sha(&file)?
                ),
            )?;
        }
        fs::write(&scenario.source, "3\n")?;
        let result = scenario.execute(&mut c);
        assert!(result.is_ok(), "{result:?}");
        assert_endpoint_logs(&c.output);
        assert_eq!(
            c.evidence["offline_config"],
            json!({
                "linux-server-credentials":scenario.server,
                "linux-client-certificate":scenario.client.join("cert.der"),
            })
        );
        assert_eq!(c.evidence["offline_servers"], json!([2, 3, 1, 2, 3]));
        assert_eq!(
            c.evidence["wrong_pin"]["follower_durable_before_and_after"],
            3
        );
        assert_eq!(c.evidence["repeat_ship"]["revision"], 5);
        assert_eq!(fs::read(root.join("repeat-export-5.wdb"))?, b"5\n");
        assert_eq!(fs::read(root.join("mirror/replica-1.wdb"))?, b"5\n");
        Ok(())
    }
}

#[cfg(all(test, unix))]
use crate::support::win;

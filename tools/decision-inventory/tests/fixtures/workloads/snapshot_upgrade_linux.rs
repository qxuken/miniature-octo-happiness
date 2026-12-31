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
        let commands = c.evidence["commands"].as_array().unwrap();
        for name in [
            "linux-server-credentials",
            "linux-client-certificate",
            "linux-current-oracle-0",
            "linux-current-oracle-1",
            "linux-current-copy-source",
            "linux-historical-copy-source",
            "linux-current-cli-final",
            "linux-current-fixture-final",
            "linux-historical-cli-final",
            "linux-historical-fixture-final",
        ] {
            assert_eq!(
                commands
                    .iter()
                    .filter(|row| row["name"] == name && row["passed"] == true)
                    .count(),
                1,
                "{name}"
            );
        }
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

    #[cfg(target_os = "macos")]
    #[test]
    fn finite_server_budget_matches_each_mixed_version_stage() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "finite-stages")?;
        let context = setup(tmp.path(), "exit 1");
        let mut c = Campaign::detached(&context, &tmp.path().join("result"), "offline stages")?;
        let receiver = Follower {
            container: "fixture".into(),
            volume: "unused".into(),
            image: "unused".into(),
            port: 41111,
        };
        let identity = "1".repeat(32);
        for (endpoint, stage) in [
            (0, "old-server"),
            (0, "old-server-new-client"),
            (0, "retry-new-to-old"),
            (1, "new-server-old-client"),
            (1, "both-new"),
        ] {
            let address = receiver.serve(&mut c, endpoint, stage, &identity, |_, addr| Ok(addr));
            assert_eq!(
                address.ok(),
                Some(SocketAddr::from(([127, 0, 0, 1], 41111)))
            );
        }
        let error = receiver.serve(&mut c, 1, "unknown", &identity, |_, addr| Ok(addr));
        assert_eq!(
            error.err().map(|e| e.to_string()).as_deref(),
            Some("unknown Linux upgrade stage")
        );
        assert_eq!(c.evidence["offline_servers"], json!([2, 3, 1, 2, 3]));
        Ok(())
    }
}

// Only the remote upgrade fixture opts into these replies. Reuse the original
// command runner for the existing single-stage transcripts.
#[cfg(all(test, target_os = "macos"))]
impl Campaign<'_> {
    fn replica(
        &mut self,
        args: Vec<OsString>,
        label: &str,
        expected: Option<&str>,
        timeout: f64,
    ) -> Result<String> {
        let bin = self.run.root.join("transcripts");
        let follower = bin.join("remote");
        if self.env.get(std::ffi::OsStr::new("WDB_FIXTURE_REMOTE")) != Some(&path(&follower)) {
            return self.command(args, label, expected, timeout);
        }
        let argv = args.iter().map(|v| v.to_str().unwrap()).collect::<Vec<_>>();
        let sources = self.output.join("source");
        let slot = follower.join("replica-1.wdb");
        let payload = bin.join("app");
        match argv.as_slice(){
            ["uname",..]|["df",..]=>return Ok("fixture client".into()),
            ["docker","image","inspect",_,id]=>return Ok((*id).into()),
            ["docker","volume","create",_]|["docker","run","--pull=never",..]=>{},
            ["docker","cp",from,to]=>{
                if let Some((_,file))=from.split_once(":/data/"){
                    match file {
                        "follower"=>crate::support::copy_qualification_tree(&follower,Path::new(to))?,
                        "source/current"|"source/historical"=>crate::support::copy_qualification_tree(&self.output.join(file),Path::new(to))?,
                        _ if file.starts_with("bin/")=>{fs::copy(&payload,to)?;},
                        _=>anyhow::bail!("unexpected copy {file}"),
                    }
                }else{
                    ensure!(Path::new(from).exists());
                    if to.ends_with(":/data/server") || to.ends_with(":/data/client-cert.der") {
                        self.evidence["offline_config"][label]=json!(from);
                    }
                }
            }
            ["docker","exec","--workdir",..]=>return Ok(json!({"reason":"compiler-artifact","target":{"name":"weekend_db"},"filenames":["/data/core.rlib"]}).to_string()),
            ["docker","exec",_,op,tail @ ..]=>match *op{
                "findmnt"=>return Ok("ext4 private fixture".into()),
                "sha256sum"=>{
                    let file=tail[0];
                    let local=match file{
                        "/seed/fixture.rs"|"/seed/historical.tar"|"/seed/current.tar"=>self.output.join("linux-seed").join(file.strip_prefix("/seed/").unwrap()),
                        "/data/source/current/Cargo.lock"=>sources.join("current/Cargo.lock"),
                        "/data/source/historical/Cargo.lock"=>sources.join("historical/Cargo.lock"),
                        "/data/follower/replica-1.wdb"=>slot,
                        "/data/core.rlib"=>payload,
                        _ if file.starts_with("/data/bin/")=>payload,
                        _=>anyhow::bail!("unexpected digest {file}"),
                    };
                    return Ok(format!("{}  {file}",sha(&local)?));
                }
                "uname"|"rustc"|"cargo"=>return Ok("fixture linux".into()),
                "tar"|"cp"|"mkdir"=>{},
                executable if executable.ends_with("-fixture")=>match tail{
                    ["identity"]=>{
                        let name=if executable.ends_with("historical-fixture"){"historical"}else{"current"};
                        return Ok(self.evidence["sources"][name]["commit"].as_str().unwrap().into());
                    }
                    ["check","/data/follower/replica-1.wdb",rev]=>ensure!(fs::read_to_string(slot)?.trim()==*rev),
                    _=>anyhow::bail!("unexpected fixture command"),
                }
                executable if executable.ends_with("-weekend-replicate")=>match tail{
                    ["follower-init","/data/follower",STREAM,_]=>fs::create_dir(follower)?,
                    ["status","/data/follower",STREAM,_]=>{
                        let rev=fs::read_to_string(slot)?;
                        let receipt=fs::read_to_string(bin.join(format!("receipt-{}",rev.trim())))?;
                        return Ok(format!("selected_slot=Some(1)\n{receipt}"));
                    }
                    _=>anyhow::bail!("unexpected follower command"),
                }
                _=>anyhow::bail!("unexpected command {op}"),
            },
            _=>anyhow::bail!("unexpected upgrade request {label}"),
        }
        Ok(String::new())
    }

    fn finite_reply<T, R>(
        &mut self,
        args: Vec<OsString>,
        _label: &str,
        _limits: (Duration, f64),
        wait: bool,
        parse: impl FnOnce(&str) -> Result<R>,
        action: impl FnOnce(&mut Self, R) -> Result<T>,
    ) -> Result<T> {
        ensure!(
            wait && args[4] == "serve"
                && args[5] == "/data/follower"
                && args[6] == STREAM
                && args[8] == "0.0.0.0:43179"
        );
        let exchanges = args.last().unwrap().to_str().unwrap().parse::<usize>()?;
        if self.evidence["offline_servers"].is_null() {
            self.evidence["offline_servers"] = json!([]);
        }
        self.evidence["offline_servers"]
            .as_array_mut()
            .unwrap()
            .push(json!(exchanges));
        action(self, parse("ready 0.0.0.0:43179")?)
    }
}

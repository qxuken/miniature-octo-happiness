#[cfg(test)]
mod tests_workloads {
    use super::*;
    use crate::support::{Scratch, sha};

    // No program is launched by this fixture. Each transcript row includes
    // independently measured stream lengths and its own process report.
    fn save_step(
        dir: &Path,
        name: &str,
        expected: &str,
        program: &str,
        out: &str,
        err: &str,
    ) -> Value {
        let stdout = format!("{name}.stdout.log");
        let stderr = format!("{name}.stderr.log");
        fs::write(dir.join(&stdout), out).unwrap();
        fs::write(dir.join(&stderr), err).unwrap();
        let code = if expected == "stop" {
            -9
        } else {
            expected.parse::<i32>().unwrap()
        };
        let report = json!({"returncode":code,"cancelled":false,"cleanup_failure":null,
            "stopped":expected=="stop","timed_out":false,"cleanup_verified":true,
            "failure":(code>0).then(||format!("child exit Some({code})")),
            "stdout_bytes":out.len(),"stderr_bytes":err.len()});
        fs::write(dir.join(format!("{name}.process.json")), report.to_string()).unwrap();
        json!({"name":name,"passed":true,"exit_code":code,"supervision":report,
            "expected_exit":(code>0).then_some(code),"invocation_error":null,
            "argv":[program],"stdout":stdout,"stderr":stderr})
    }

    #[test]
    fn incident_replay_binds_all_commands_and_preserved_restart_evidence() {
        let temp = Scratch::new(&std::env::temp_dir(), "offline-incident").unwrap();
        let dir = temp.path();
        let source = "b".repeat(40);
        let artifact = "a".repeat(40);
        let host = "aarch64-apple-darwin";
        let rustc = format!("host: {host}");
        let id = "f".repeat(32);
        let j0 = format!("journal {id} 0\nreceipt 1 3 42 4");
        let j1 = format!("journal {id} 1023\nreceipt 1 4 77 5");
        let mut backups = vec![];
        for member in ["server", "0", "1023"] {
            let path = dir.join(format!("handoff-backup-{member}.wdb"));
            fs::write(&path, member).unwrap();
            backups.push(json!({"member":member,"sha256":sha(&path).unwrap()}));
        }
        let checkpoint = json!({"revision":5,"value":77,"slots":[0,1023],"backups":backups,
            "journal_statuses":[j0,j1]});
        fs::write(dir.join("handoff-checkpoint.json"), checkpoint.to_string()).unwrap();
        for file in ["fixture.logical", "restored.logical"] {
            fs::write(dir.join(file), super::super::FIXTURE).unwrap();
        }
        let mut e = json!({"passed":true,"dirty":false,"git_identity_available":true,"selected_binaries_unchanged":true,
            "source":source,"declared_artifact_source":artifact,"consumer_rustc":rustc,
            "coordinator_reconciliation":{"continued_write":"aligned 5 99","coordinated_restore":"aligned 4 42",
                "stale_restore":"behind 3 0","local_acknowledgment":"committed 4","local_acknowledgment_preserved_both_images":true,
                "old_endpoint_stopped":true,"original_pair_preserved":true,"stale_restore_and_original_journal_unchanged":true,
                "checkpoint_status":"journal verified"},
            "coordinator_handoff":{"checkpoint":checkpoint,"continued":{"receipts":[[2,5,99,6],[2,6,111,7]],"revision":7,"value":111},
                "offline_local_acknowledgments":[6,7],"mixed_journal_set_rejected":true,"old_credential_rejected":true,
                "old_owned_endpoint_retired":true,"originals_and_backups_preserved":true,"read_only_checks_preserve_images":true,"stale_server_rejected":true},
            "physical":{"current":{"key_0":21,"revision":4},"retained":{"id":1,"key_0":11,"revision":2},
                "damage_rejected_before_destination":true,"existing_destination_preserved":true,"logical_fixture_exact_replay":true,
                "original_preserved":true,"read_only_inspection":true}});
        fs::create_dir(dir.join("binaries")).unwrap();
        for (role, stub) in [
            ("admin", "release/weekend-admin"),
            ("coordinator", "release/write-coordinator"),
            ("consumer", "debug/incident-recovery-consumer"),
        ] {
            let file = dir.join("binaries").join(role);
            fs::write(&file, stub).unwrap();
            e[role] = json!({"path":format!("/recorded/{stub}"),"sha256":sha(&file).unwrap()});
        }
        let mut rows = vec![];
        for line in STEPS.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            let (name, expected, role) = (parts[0], parts[1], parts[2]);
            let output = match name {
                "source" => source.as_str(),
                "consumer-rustc" => rustc.as_str(),
                "checkpoint-status" | "restored-status" => "journal verified",
                "handoff-status-0" | "handoff-restored-status-0" => j0.as_str(),
                "handoff-status-1" | "handoff-restored-status-1" => j1.as_str(),
                "fresh-core-consumer" => "current 4 21 retained 1 2 11",
                "restored-journal-check" => "aligned 4 42",
                "restored-local-acknowledgment" => "committed 4",
                "continued-check" => "aligned 5 99",
                "handoff-checkpoint-observer" => "coordinator 5 77 journals 2 slots 0 1023",
                "handoff-continue-0" | "handoff-offline-ack-0" => "committed 6",
                "handoff-stale-precondition" => "conflict 6 99",
                "handoff-continue-1023" | "handoff-offline-ack-1" => "committed 7",
                "handoff-final-check-0" | "handoff-final-check-1" => "aligned 7 111",
                "handoff-final-observer" => "coordinator 7 111 journals 2 slots 0 1023",
                _ => "",
            };
            let stderr = match name {
                "damaged-check" | "damaged-restore" => "UnsupportedFormat",
                "existing-destination" => "AlreadyExists",
                "damaged-logical-import" => "Corrupt",
                "stale-journal-check" | "handoff-stale-check-0" => {
                    "behind 3 0: journal requires revision 4"
                }
                "handoff-stale-check-1" => "behind 3 0: journal requires revision 5",
                "handoff-mixed-set" => "receipt-mismatch 5 77",
                "handoff-old-credential-0" | "handoff-old-credential-1" => {
                    "journal check failed: error Unauthorized"
                }
                "handoff-observer-mixed-set" => {
                    "assertion `left == right` failed: journal revision mismatch"
                }
                _ => "",
            };
            let program = e[role]["path"].as_str().unwrap_or(role);
            rows.push(save_step(dir, name, expected, program, output, stderr));
        }
        assert_eq!(rows.len(), 85);
        e["commands"] = json!(rows);
        e["artifact_sha256"] = json!(qualification_inventory(dir, &[]).unwrap());
        let replay = |doc: &Value| {
            let file = dir.join("evidence.json");
            fs::write(&file, doc.to_string()).unwrap();
            run(Options {
                input: dir.to_owned(),
                evidence_sha256: sha(&file).unwrap(),
                revision: source.clone(),
                artifact_source: artifact.clone(),
                profile: "release".into(),
                host: host.into(),
            })
        };
        let baseline = replay(&e);
        assert!(baseline.is_ok(), "{baseline:?}");

        // Semantic changes keep every unrelated receipt valid. These
        // checks also detect a validator that skips one member of a set.
        let mut wrong = e.clone();
        wrong["commands"][1]["argv"][0] = json!("other");
        let error = steps(dir, &wrong, false).err().map(|e| e.to_string());
        assert_eq!(error.as_deref(), Some("wrong program at dirty"));
        let mut wrong = e.clone();
        wrong["artifact_sha256"]["handoff-backup-0.wdb"] = json!("wrong");
        assert_eq!(
            handoff(&wrong, &checkpoint)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("wrong backup 0")
        );
        let mut wrong = e.clone();
        wrong["coordinator_handoff"]["old_credential_rejected"] = json!(false);
        assert_eq!(
            handoff(&wrong, &checkpoint)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("unverified handoff old_credential_rejected")
        );
        for (file, reason) in [
            ("consumer-rustc.stdout.log", "inconsistent consumer-rustc"),
            (
                "restored-journal-check.stdout.log",
                "wrong observation at restored-journal-check",
            ),
            (
                "damaged-restore.stderr.log",
                "wrong rejection at damaged-restore",
            ),
        ] {
            let path = dir.join(file);
            let saved = fs::read(&path).unwrap();
            fs::write(&path, "unrelated").unwrap();
            let result = observations(dir, false, &e, &checkpoint);
            fs::write(&path, saved).unwrap();
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), Some(reason));
        }
        let invalid_source = "short";
        let failure = run(Options {
            input: dir.to_owned(),
            evidence_sha256: sha(&dir.join("evidence.json")).unwrap(),
            revision: source.clone(),
            artifact_source: invalid_source.into(),
            profile: "release".into(),
            host: host.into(),
        });
        assert_eq!(
            failure.err().map(|e| e.to_string()).as_deref(),
            Some("full source SHA required")
        );
        for (pointer, value, reason) in [
            (
                "/coordinator/sha256",
                json!("wrong"),
                "wrong coordinator binary",
            ),
            ("/commands/84/argv/0", json!("unrelated"), "wrong program"),
            (
                "/commands/0/supervision/stdout_bytes",
                json!(0),
                "process report mismatch",
            ),
            (
                "/physical/retained/revision",
                json!(4),
                "physical or logical",
            ),
            (
                "/coordinator_handoff/continued/revision",
                json!(6),
                "wrong continued receipts",
            ),
            (
                "/coordinator_reconciliation/old_endpoint_stopped",
                json!(false),
                "wrong coordinated restore",
            ),
            ("/consumer/sha256", json!("wrong"), "wrong consumer binary"),
        ] {
            let mut bad = e.clone();
            *bad.pointer_mut(pointer).unwrap() = value;
            let rejected = replay(&bad);
            assert!(rejected.is_err());
            let error = rejected.unwrap_err();
            assert!(
                format!("{error:#}").contains(reason),
                "{pointer}: {error:#}"
            );
        }

        // Replay equivalent Windows streams, with independently pinned
        // stream digests and the Windows stop code.
        let copy = Scratch::new(&std::env::temp_dir(), "incident-streams").unwrap();
        let mut win = e.clone();
        for row in win["commands"].as_array_mut().unwrap() {
            let label = row["name"].as_str().unwrap();
            let stopped = row["supervision"]["stopped"] == true;
            let code = if stopped {
                238
            } else {
                row["exit_code"].as_i64().unwrap()
            };
            let mut command = json!({"label":label,"passed":true,"argv":row["argv"],"cleanup_verified":true,
                 "exit_code":code,"expected_exit_code":(!stopped).then_some(code),
                 "report":{"exit":code,"stopped":stopped,"cleanup_verified":true,"timed_out":false,
                           "output_exceeded":false,"failure":null}});
            for stream in ["stdout", "stderr"] {
                let file = format!("{label}.{stream}");
                let saved = copy.path().join(&file);
                fs::copy(dir.join(format!("{file}.log")), &saved).unwrap();
                command[format!("{stream}_sha256")] = json!(sha(&saved).unwrap());
            }
            *row = command;
        }
        win["artifact_sha256"] = json!(qualification_inventory(copy.path(), &[]).unwrap());
        assert!(steps(copy.path(), &win, true).is_ok());
        assert!(observations(copy.path(), true, &win, &checkpoint).is_ok());
        // Bind the stream-only checks to the Windows file layout, including
        // the debug consumer in an otherwise release-mode package.
        let host = "x86_64-pc-windows-msvc";
        win["consumer_rustc"] = json!(format!("host: {host}"));
        let home = copy.path();
        fs::create_dir(home.join("binaries")).unwrap();
        for name in [
            "fixture.logical",
            "restored.logical",
            "handoff-checkpoint.json",
            "handoff-backup-0.wdb",
            "handoff-backup-1023.wdb",
            "handoff-backup-server.wdb",
        ] {
            fs::copy(dir.join(name), home.join(name)).unwrap();
        }
        for role in ["admin", "coordinator", "consumer"] {
            fs::copy(
                dir.join("binaries").join(role),
                home.join(format!("binaries/{role}.exe")),
            )
            .unwrap();
            let original = e[role]["path"].as_str().unwrap();
            let binary = json!(format!("C:{}.exe", original.replace('/', "\\")));
            win[role]["path"] = binary.clone();
            for row in win["commands"].as_array_mut().unwrap() {
                if row["argv"][0] == original {
                    row["argv"][0] = binary.clone();
                }
            }
        }
        let compiler = home.join("consumer-rustc.stdout");
        fs::write(&compiler, win["consumer_rustc"].as_str().unwrap()).unwrap();
        for row in win["commands"].as_array_mut().unwrap() {
            if row["label"] == "consumer-rustc" {
                row["stdout_sha256"] = json!(sha(&compiler).unwrap());
            }
        }
        win["artifact_sha256"] = json!(qualification_inventory(home, &[]).unwrap());
        let file = home.join("evidence.json");
        fs::write(&file, win.to_string()).unwrap();
        let status = run(Options {
            input: home.to_owned(),
            evidence_sha256: sha(&file).unwrap(),
            revision: source.clone(),
            artifact_source: artifact.clone(),
            profile: "release".into(),
            host: host.into(),
        });
        assert!(status.is_ok(), "{status:#?}");
        fs::write(
            dir.join("handoff-final-observer.stdout.log"),
            "coordinator 7 999 journals 2 slots 0 1023",
        )
        .unwrap();
        assert!(
            replay(&e)
                .unwrap_err()
                .to_string()
                .contains("inventory mismatch")
        );
    }
}

#[cfg(test)]
mod tests_local {
    use super::*;
    use weekend_db::{Database, Limits};

    // Encode the bytes independently of the observer's receipt builder.
    fn bytes(fields: Fields) -> Vec<u8> {
        [1].into_iter()
            .chain(fields.into_iter().flat_map(u64::to_le_bytes))
            .collect()
    }
    #[test]
    fn server_and_journals_at_checkpoint_and_after_handoff() {
        let base = std::env::temp_dir().join(format!("handoff-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let file = base.join("server");
        let slots = [0u16, 1023];
        let files = slots.map(|slot| base.join(format!("client-{slot}")));
        let db = Database::create_file(&file, Limits::default()).unwrap();
        let id = db.storage_identity().unwrap();
        let protocol = db.create_collection().unwrap();
        let data = db.create_collection().unwrap();
        let mut init = db.begin();
        init.put(
            protocol,
            b"protocol",
            &db.bytes(b"coordinator-sequenced-v1").unwrap(),
        )
        .unwrap();
        assert_eq!(init.commit(), Ok(3));
        drop(init);
        drop(db);
        for (path, slot) in files.iter().zip(slots) {
            let db = Database::create_file(path, Limits::default()).unwrap();
            let c = db.create_collection().unwrap();
            let mut initial = vec![0; 76];
            initial[..8].copy_from_slice(b"WDBJRN01");
            initial[8..24].copy_from_slice(&id);
            initial[24..26].copy_from_slice(&slot.to_le_bytes());
            let mut tx = db.begin();
            tx.put(c, b"coordinator-journal", &db.bytes(&initial).unwrap())
                .unwrap();
            assert_eq!(tx.commit(), Ok(2));
            let local = db.storage_identity().unwrap();
            drop(tx);
            drop(db);
            assert_eq!(journal(path, id, slot, 2, None), local);
        }
        for (continued, rows) in [(false, CHECKPOINT), (true, CONTINUED)] {
            let db = Database::open_file(&file, Limits::default()).unwrap();
            for (i, fields) in rows.into_iter().enumerate() {
                let mut tx = db.begin();
                let key = [b"seq/".as_slice(), &slots[i].to_be_bytes()].concat();
                tx.put(
                    db.collection_id(data.as_u64()),
                    &key,
                    &db.bytes(&bytes(fields)).unwrap(),
                )
                .unwrap();
                tx.put(
                    db.collection_id(2),
                    b"counter",
                    &db.unsigned(fields[2]).unwrap(),
                )
                .unwrap();
                assert_eq!(tx.commit(), Ok(fields[3]));
                let client = Database::open_file(&files[i], Limits::default()).unwrap();
                for complete in [false, true] {
                    let mut record = vec![0; 76];
                    record[..8].copy_from_slice(b"WDBJRN01");
                    record[8..24].copy_from_slice(&id);
                    record[24..26].copy_from_slice(&slots[i].to_le_bytes());
                    if complete {
                        record[26] = 1;
                        record[27..60].copy_from_slice(&bytes(fields));
                    }
                    let mut tx = client.begin();
                    tx.put(
                        client.collection_id(1),
                        b"coordinator-journal",
                        &client.bytes(&record).unwrap(),
                    )
                    .unwrap();
                    tx.commit().unwrap();
                }
            }
            drop(db);
            journals(&file, [&files[0], &files[1]], continued);
            let hex = id
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            let [seq, expected, value, rev] = rows[0];
            let name = if continued {
                "later.stdout.log"
            } else {
                "early.stdout"
            };
            std::fs::write(
                base.join(name),
                format!("journal {hex} 0\nreceipt {seq} {expected} {value} {rev}\n"),
            )
            .unwrap();
            if !continued {
                std::fs::write(base.join("early.stdout.log"), "stale fallback").unwrap();
            }
            status(
                &base,
                if continued { "later" } else { "early" },
                id,
                0,
                rows[0],
            );
        }
        std::fs::remove_dir_all(base).unwrap();
    }

    #[cfg(unix)]
    thread_local! {
        static ARGS: std::cell::RefCell<Vec<std::ffi::OsString>>=const{std::cell::RefCell::new(Vec::new())};
    }
    #[cfg(unix)]
    pub(super) fn fixture_args() -> std::vec::IntoIter<std::ffi::OsString> {
        ARGS.take().into_iter()
    }
    #[cfg(unix)]
    fn invoke(args: &[&Path]) {
        ARGS.replace(
            std::iter::once("observer".into())
                .chain(args.iter().map(|p| p.as_os_str().to_owned()))
                .collect(),
        );
        main();
    }

    // Write each family once and take physical copies after the initial
    // state and the checkpoint. A restore continues its own original ID.
    #[cfg(unix)]
    fn family(dir: &Path, pair: bool) {
        let slots = [0u16, 1023];
        let file = |name: &str| dir.join(format!("{name}.wdb"));
        let prefix = if pair { "handoff-" } else { "" };
        let checkpoint = if pair {
            "handoff-original"
        } else {
            "coordinator"
        };
        let backup = if pair {
            "handoff-backup-server"
        } else {
            "coordinator-backup"
        };
        let restored = if pair {
            "handoff-restored"
        } else {
            "coordinator-restored"
        };
        let number = if pair { 2 } else { 1 };
        let seed = file(&format!("{prefix}stale-backup"));
        let db = Database::create_file(&seed, Limits::default()).unwrap();
        let id = db.storage_identity().unwrap();
        let protocol = db.create_collection().unwrap();
        let data = db.create_collection().unwrap();
        let mut init = db.begin();
        init.put(
            protocol,
            b"protocol",
            &db.bytes(b"coordinator-sequenced-v1").unwrap(),
        )
        .unwrap();
        init.put(data, b"counter", &db.unsigned(0).unwrap())
            .unwrap();
        assert_eq!(init.commit(), Ok(3));
        drop(init);
        drop(db);
        std::fs::copy(&seed, file(&format!("{prefix}stale-restored"))).unwrap();
        std::fs::copy(&seed, file(checkpoint)).unwrap();

        let hex: String = id.iter().map(|byte| format!("{byte:02x}")).collect();
        for (i, &slot) in slots[..number].iter().enumerate() {
            let status = if pair {
                format!("handoff-status-{i}.stdout.log")
            } else {
                "checkpoint-status.stdout".into()
            };
            let [seq, expected, value, rev] = CHECKPOINT[i];
            std::fs::write(
                dir.join(status),
                format!("journal {hex} {slot}\nreceipt {seq} {expected} {value} {rev}\n"),
            )
            .unwrap();
            let journal = if pair {
                file(&format!("handoff-journal-{slot}"))
            } else {
                file("journal")
            };
            let snapshot = if pair {
                file(&format!("handoff-backup-{slot}"))
            } else {
                file("journal-backup")
            };
            let next = if pair {
                file(&format!("handoff-restored-{slot}"))
            } else {
                file("journal-restored")
            };
            let client = Database::create_file(&journal, Limits::default()).unwrap();
            let c = client.create_collection().unwrap();
            let mut data = vec![0; 76];
            data[..8].copy_from_slice(b"WDBJRN01");
            data[8..24].copy_from_slice(&id);
            data[24..26].copy_from_slice(&slot.to_le_bytes());
            let record = |database: &Database, contents: &[u8], revision| {
                let mut tx = database.begin();
                tx.put(
                    database.collection_id(c.as_u64()),
                    b"coordinator-journal",
                    &database.bytes(contents).unwrap(),
                )
                .unwrap();
                assert_eq!(tx.commit(), Ok(revision));
            };
            record(&client, &data, 2);
            drop(client);
            if slot == 1023 {
                std::fs::copy(&journal, file("handoff-stale-journal-backup")).unwrap();
            }
            let client = Database::open_file(&journal, Limits::default()).unwrap();
            record(&client, &data, 3);
            data[26] = 1;
            data[27..60].copy_from_slice(&bytes(CHECKPOINT[i]));
            record(&client, &data, 4);
            drop(client);
            std::fs::copy(&journal, &snapshot).unwrap();
            std::fs::copy(&snapshot, &next).unwrap();
            let client = Database::open_file(&next, Limits::default()).unwrap();
            record(&client, &data, 5);
            data[27..60].copy_from_slice(&bytes(if pair { CONTINUED[i] } else { [2, 4, 99, 5] }));
            record(&client, &data, 6);
        }
        let apply = |name: &str, rows: &[Fields]| {
            let db = Database::open_file(file(name), Limits::default()).unwrap();
            let c = db.collection_id(2);
            for (fields, slot) in rows.iter().zip(slots) {
                let mut tx = db.begin();
                let key = [b"seq/".as_slice(), &slot.to_be_bytes()].concat();
                tx.put(c, &key, &db.bytes(&bytes(*fields)).unwrap())
                    .unwrap();
                tx.put(c, b"counter", &db.unsigned(fields[2]).unwrap())
                    .unwrap();
                assert_eq!(tx.commit(), Ok(fields[3]));
            }
        };
        apply(checkpoint, &CHECKPOINT[..number]);
        std::fs::copy(file(checkpoint), file(backup)).unwrap();
        std::fs::copy(file(backup), file(restored)).unwrap();
        apply(restored, if pair { &CONTINUED } else { &[[2, 4, 99, 5]] });
    }

    #[cfg(unix)]
    struct Files(std::path::PathBuf);
    #[cfg(unix)]
    impl Drop for Files {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    #[cfg(unix)]
    fn receipts(label: &str) -> Files {
        let root = std::env::temp_dir().join(format!("receipt-{label}-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let files = Files(root);
        let dir = &files.0;
        let original = dir.join("original.wdb");
        let db = Database::create_file(&original, Limits::default()).unwrap();
        let c = db.create_collection().unwrap();
        for n in [11, 21] {
            let mut tx = db.begin();
            tx.put(c, &[0], &db.integer(n).unwrap()).unwrap();
            tx.commit().unwrap();
            if n == 11 {
                db.retain_snapshot(&db.snapshot()).unwrap();
            }
        }
        drop(db);
        std::fs::copy(&original, dir.join("backup.wdb")).unwrap();
        std::fs::copy(&original, dir.join("restored.wdb")).unwrap();
        let mut damage = std::fs::read(&original).unwrap();
        damage[0] ^= 1;
        std::fs::write(dir.join("damaged.wdb"), damage).unwrap();

        family(dir, false);
        family(dir, true);
        files
    }
    #[test]
    #[cfg(unix)]
    fn observer_reopens_every_member_of_both_families_and_rejects_damaged_header() {
        let files = receipts("set");
        let dir = &files.0;
        let original = dir.join("original.wdb");
        let checks = v::collect(|| invoke(&[Path::new("reopen"), dir]));
        checks.expect("retained.revision()", 3);
        // Three single-server and three handoff checkpoints, plus four
        // stale servers. Journals include both slots and one stale copy.
        checks.expect("protocol.len()", 10);
        checks.expect("row.as_bytes().unwrap(),receipt(", 3 + 6);
        checks.expect("rows[0].0", 10);
        checks.expect("text.trim_end()", 3);
        checks.expect("ReadOnlyDatabase::open_file(", 1);
        let checks = v::collect(|| invoke(&[&original]));
        checks.expect("retained.revision()", 1);
        let checks = v::collect(|| {
            invoke(&[
                Path::new("journals"),
                Path::new("continued"),
                &dir.join("handoff-restored.wdb"),
                &dir.join("handoff-restored-0.wdb"),
                &dir.join("handoff-restored-1023.wdb"),
            ])
        });
        checks.expect("rows[0].0", 2);
        checks.expect("row.as_bytes().unwrap(),receipt(", 2);
    }

    #[test]
    #[cfg(unix)]
    fn observer_rejects_unknown_directory_action() {
        let files = receipts("bad-action");
        let failure = std::panic::catch_unwind(|| invoke(&[Path::new("inspect"), &files.0])).err();
        assert_eq!(
            failure.as_ref().and_then(|e| e.downcast_ref::<&str>()),
            Some(&"expected a fixture, a journal set, or reopen DIRECTORY")
        );
    }
    #[test]
    #[cfg(unix)]
    fn observer_rejects_unknown_handoff_action() {
        let files = receipts("bad-handoff");
        let dir = &files.0;
        let failure = std::panic::catch_unwind(|| {
            invoke(&[
                Path::new("inspect"),
                Path::new("continued"),
                &dir.join("handoff-restored.wdb"),
                &dir.join("handoff-restored-0.wdb"),
                &dir.join("handoff-restored-1023.wdb"),
            ])
        })
        .err();
        assert_eq!(
            failure
                .as_ref()
                .and_then(|error| error.downcast_ref::<&str>()),
            Some(&"expected a fixture, a journal set, or reopen DIRECTORY")
        );
    }
}
#[cfg(all(test, unix))]
use tests_local::fixture_args;

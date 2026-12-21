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
}

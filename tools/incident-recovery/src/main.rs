//! An independent observer of fixed version-1 coordinator wire rows.
use std::path::Path;
use weekend_db::{DatabaseOptions, Error, ReadOnlyDatabase};

type Identity = [u8; 16];
type Fields = [u64; 4];
const FIRST: Fields = [1, 3, 42, 4];
const SECOND: Fields = [1, 4, 77, 5];
const CHECKPOINT: [Fields; 2] = [FIRST, SECOND];
const CONTINUED: [Fields; 2] = [[2, 5, 99, 6], [2, 6, 111, 7]];

fn open(path: &Path) -> ReadOnlyDatabase {
    let db = ReadOnlyDatabase::open_file(path, DatabaseOptions::default())
        .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
    db.check()
        .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
    db
}

fn receipt(fields: Fields) -> Vec<u8> {
    let mut bytes = vec![1];
    for field in fields {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes
}

fn server(path: &Path, revision: u64, value: u64, receipts: &[Fields]) -> Identity {
    let db = open(path);
    let head = db.snapshot();
    assert_eq!(head.revision(), revision, "coordinator revision mismatch");
    assert!(db.retained_ids().unwrap().is_empty());
    let protocol = head.scan(db.collection_id(1)).unwrap();
    assert_eq!(protocol.len(), 1);
    assert_eq!(protocol[0].0, b"protocol");
    assert_eq!(
        protocol[0].1.as_bytes().unwrap(),
        b"coordinator-sequenced-v1"
    );
    let data = db.collection_id(2);
    assert_eq!(head.count(data).unwrap(), 1 + receipts.len());
    assert_eq!(
        head.get(data, b"counter").unwrap().unwrap().as_u64(),
        Ok(value)
    );
    for (slot, fields) in [0u16, 1023].into_iter().zip(receipts) {
        let mut key = b"seq/".to_vec();
        key.extend_from_slice(&slot.to_be_bytes());
        let row = head.get(data, &key).unwrap().unwrap();
        assert_eq!(row.as_bytes().unwrap(), receipt(*fields));
    }
    db.storage_identity()
}

fn journal(
    path: &Path,
    identity: Identity,
    slot: u16,
    revision: u64,
    fields: Option<Fields>,
) -> Identity {
    let db = open(path);
    assert!(db.retained_ids().unwrap().is_empty());
    let snapshot = db.snapshot();
    assert_eq!(snapshot.revision(), revision, "journal revision mismatch");
    let rows = snapshot.scan(db.collection_id(1)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, b"coordinator-journal");
    let mut expected = [0; 76];
    expected[..8].copy_from_slice(b"WDBJRN01");
    expected[8..24].copy_from_slice(&identity);
    expected[24..26].copy_from_slice(&slot.to_le_bytes());
    if let Some(fields) = fields {
        expected[26] = 1;
        expected[27..60].copy_from_slice(&receipt(fields));
    }
    assert_eq!(
        rows[0].1.as_bytes().unwrap(),
        expected,
        "journal receipt mismatch"
    );
    db.storage_identity()
}

fn journals(path: &Path, paths: [&Path; 2], continued: bool) {
    let (revision, value, receipts, journal_revision) = if continued {
        (7, 111, CONTINUED, 6)
    } else {
        (5, 77, CHECKPOINT, 4)
    };
    let id = server(path, revision, value, &receipts);
    for (index, slot) in [0u16, 1023].into_iter().enumerate() {
        journal(
            paths[index],
            id,
            slot,
            journal_revision,
            Some(receipts[index]),
        );
    }
    println!("coordinator {revision} {value} journals 2 slots 0 1023");
}

fn physical(path: &Path) -> Identity {
    let db = open(path);
    let collection = db.collection_id(1);
    let current = db.snapshot();
    assert_eq!(db.retained_ids().unwrap(), [1]);
    let retained = db.retained_snapshot(1).unwrap();
    assert_eq!(current.revision(), 4);
    assert_eq!(retained.revision(), 2);
    assert_eq!(
        current.get(collection, &[0]).unwrap().unwrap().as_i64(),
        Ok(21)
    );
    assert_eq!(
        retained.get(collection, &[0]).unwrap().unwrap().as_i64(),
        Ok(11)
    );
    db.storage_identity()
}

fn status(dir: &Path, name: &str, id: Identity, slot: u16, fields: Fields) {
    // A set of files from another drill can be internally consistent. Bind
    // the server identity to the separately verified checkpoint transcript.
    let base = dir.join(format!("{name}.stdout"));
    let path = if base.exists() {
        base
    } else {
        base.with_extension("stdout.log")
    };
    let text = std::fs::read_to_string(path).unwrap();
    let hex: String = id.iter().map(|b| format!("{b:02x}")).collect();
    let [seq, expected, value, revision] = fields;
    assert_eq!(
        text.trim_end(),
        format!("journal {hex} {slot}\nreceipt {seq} {expected} {value} {revision}"),
        "server and journal status mismatch"
    );
}

// Read all images directly from the extracted artifact. The current checkout
// supplies the observer. No downloaded executable or writable lease is needed.
fn reopen(dir: &Path) {
    let file = |name: &str| dir.join(format!("{name}.wdb"));
    let original = physical(&file("original"));
    for name in ["backup", "restored"] {
        assert_eq!(physical(&file(name)), original);
    }
    assert_eq!(
        ReadOnlyDatabase::open_file(file("damaged"), DatabaseOptions::default()).err(),
        Some(Error::UnsupportedFormat)
    );

    let single = server(&file("coordinator"), 4, 42, &[FIRST]);
    status(dir, "checkpoint-status", single, 0, FIRST);
    assert_eq!(server(&file("coordinator-backup"), 4, 42, &[FIRST]), single);
    let single_next = [2, 4, 99, 5];
    assert_eq!(
        server(&file("coordinator-restored"), 5, 99, &[single_next]),
        single
    );
    let local = journal(&file("journal"), single, 0, 4, Some(FIRST));
    assert_eq!(
        journal(&file("journal-backup"), single, 0, 4, Some(FIRST)),
        local
    );
    assert_eq!(
        journal(&file("journal-restored"), single, 0, 6, Some(single_next)),
        local
    );

    let pair = server(&file("handoff-original"), 5, 77, &CHECKPOINT);
    assert_ne!(single, pair);
    assert_eq!(
        server(&file("handoff-backup-server"), 5, 77, &CHECKPOINT),
        pair
    );
    assert_eq!(server(&file("handoff-restored"), 7, 111, &CONTINUED), pair);
    for (index, slot) in [0u16, 1023].into_iter().enumerate() {
        status(
            dir,
            &format!("handoff-status-{index}"),
            pair,
            slot,
            CHECKPOINT[index],
        );
        let id = journal(
            &file(&format!("handoff-journal-{slot}")),
            pair,
            slot,
            4,
            Some(CHECKPOINT[index]),
        );
        assert_eq!(
            journal(
                &file(&format!("handoff-backup-{slot}")),
                pair,
                slot,
                4,
                Some(CHECKPOINT[index])
            ),
            id
        );
        assert_eq!(
            journal(
                &file(&format!("handoff-restored-{slot}")),
                pair,
                slot,
                6,
                Some(CONTINUED[index])
            ),
            id
        );
        if slot == 1023 {
            assert_eq!(
                journal(&file("handoff-stale-journal-backup"), pair, slot, 2, None),
                id
            );
        }
    }
    for (prefix, id) in [("", single), ("handoff-", pair)] {
        for step in ["backup", "restored"] {
            assert_eq!(
                server(&file(&format!("{prefix}stale-{step}")), 3, 0, &[]),
                id
            );
        }
    }
    println!("verified 23 images and rejected damaged header");
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [action, dir] if action == "reopen" => reopen(Path::new(dir)),
        [action, phase, path, first, second] if action == "journals" => {
            assert!(phase == "checkpoint" || phase == "continued");
            journals(
                Path::new(path),
                [Path::new(first), Path::new(second)],
                phase == "continued",
            );
        }
        [path] => {
            physical(Path::new(path));
            println!("current 4 21 retained 1 2 11");
        }
        _ => panic!("expected a fixture, a journal set, or reopen DIRECTORY"),
    }
}

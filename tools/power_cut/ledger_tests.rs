use super::ledger;
use std::{fmt::Write, fs, path::PathBuf};

struct TrialFile(PathBuf);

impl TrialFile {
    fn new(label: &str) -> Self {
        Self(std::env::temp_dir().join(format!("wdb-ledger-{label}-{}", std::process::id())))
    }

    fn write(&self, data: &str) {
        fs::write(&self.0, data).unwrap();
    }
}

impl Drop for TrialFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn header_and_identity_are_required_before_accepting_any_receipts() {
    let path = TrialFile::new("header");
    assert_eq!(
        ledger(&path.0)
            .unwrap_err()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    for mode in ["native", "write-through"] {
        path.write(&format!("WDB-CUT-1 51\nREADY 51 {mode}\n"));
        assert_eq!(ledger(&path.0).unwrap(), (51, 0, 0, None));
    }
    for (data, expected) in [
        ("WDB-CUT-1 51\nREADY 51 native", "truncated ledger"),
        ("WDB-CUT-2 51\nREADY 51 native\n", "invalid header"),
        ("WDB-CUT-1 51\n", "missing worker identity"),
        ("WDB-CUT-1 51\nREADY 50 native\n", "invalid worker identity"),
        ("WDB-CUT-1 51\nREADY 51 other\n", "invalid worker identity"),
    ] {
        path.write(data);
        assert_eq!(ledger(&path.0).unwrap_err().to_string(), expected);
    }
    path.write("WDB-CUT-1 bad\nREADY 51 native\n");
    assert!(ledger(&path.0).unwrap_err().is::<std::num::ParseIntError>());
}

#[test]
fn sends_and_receipts_are_sequential_with_only_one_in_flight_and_a_4096_step_cap() {
    let path = TrialFile::new("sequence");
    let mut data = String::from("WDB-CUT-1 51\nREADY 51 write-through\n");
    for (entries, reason) in [
        ("SEND 2\n", "SEND 2"),
        ("SEND 1\nSEND 2\n", "SEND 2"),
        ("SEND 1\nACK 1 4 0\n", "ACK 1 4 0"),
        ("SEND 1\nACK 1 3 0\nACK 1 3 0\n", "ACK 1 3 0"),
    ] {
        path.write(&format!("{data}{entries}"));
        assert_eq!(
            ledger(&path.0).unwrap_err().to_string(),
            format!("invalid ledger entry: {reason}")
        );
    }
    for n in 1u64..=4096 {
        let id = match n % 4 {
            2 => n / 4 + 1,
            0 => n / 4,
            _ => 0,
        };
        writeln!(data, "SEND {n}\nACK {n} {} {id}", n + 2).unwrap();
    }
    path.write(&data);
    assert_eq!(ledger(&path.0).unwrap(), (51, 4096, 4096, None));
    data.push_str("SEND 4097\n");
    path.write(&data);
    assert_eq!(
        ledger(&path.0).unwrap_err().to_string(),
        "invalid ledger entry: SEND 4097"
    );
}

#[test]
fn verification_checks_current_and_retained_payloads_independently() {
    use super::{Database, ReadOnlyDatabase, check_root, init, options, payload, verify};

    let log = TrialFile::new("payload-receipts");
    log.write(
        "WDB-CUT-1 51\nREADY 51 native\nSEND 1\nACK 1 3 0\nSEND 2\nACK 2 4 1\nSEND 3\nACK 3 5 0\n",
    );
    for (damage_current, damage_retained) in [(false, false), (true, false), (false, true)] {
        let image = TrialFile::new("payload-image");
        init(&image.0, 51).unwrap();
        let db = Database::open_file_with_options(&image.0, options()).unwrap();
        let c = db.collection_id(1);
        for (step, damage) in [(1u64, damage_retained), (3, damage_current)] {
            let mut bytes = payload(51, step);
            if damage {
                bytes[16_384] ^= 1;
            }
            let mut tx = db.begin();
            tx.put(c, &step.to_be_bytes(), &db.unsigned(step).unwrap())
                .unwrap();
            tx.put(c, b"current", &db.bytes(&bytes).unwrap()).unwrap();
            tx.commit().unwrap();
            if step == 1 {
                assert_eq!(db.retain_snapshot(&db.snapshot()).unwrap(), 1);
            }
        }
        drop(db);
        let view = ReadOnlyDatabase::open_file(&image.0, options()).unwrap();
        view.check().unwrap();
        for (snapshot, step, damaged) in [
            (view.snapshot(), 3, damage_current),
            (view.retained_snapshot(1).unwrap(), 1, damage_retained),
        ] {
            let result = check_root(&view, snapshot, 51, step);
            if damaged {
                assert_eq!(result.unwrap_err().to_string(), "payload mismatch");
            } else {
                result.unwrap();
            }
        }
        drop(view);
        let verified = verify(&log.0, &image.0);
        if damage_current || damage_retained {
            assert_eq!(verified.unwrap_err().to_string(), "payload mismatch");
        } else {
            verified.unwrap();
        }
    }
}

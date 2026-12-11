use super::ledger;
use std::{fmt::Write, fs, path::PathBuf};

struct TrialLog(PathBuf);

impl TrialLog {
    fn new(label: &str) -> Self {
        Self(std::env::temp_dir().join(format!("wdb-ledger-{label}-{}", std::process::id())))
    }

    fn write(&self, data: &str) {
        fs::write(&self.0, data).unwrap();
    }
}

impl Drop for TrialLog {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn header_and_identity_are_required_before_accepting_any_receipts() {
    let path = TrialLog::new("header");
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
    let path = TrialLog::new("sequence");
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

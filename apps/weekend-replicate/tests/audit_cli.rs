#![cfg(any(target_os = "macos", target_os = "linux", windows))]
#[allow(dead_code)]
#[path = "../../../tests/support/service_diagnostics.rs"]
mod fixture;
use fixture::coverage_child::Capture;
use std::process::Command;
const BIN: &str = env!("CARGO_BIN_EXE_weekend-replicate");
#[test]
fn cli_help_and_wrong_dispatch_shapes_have_controls() {
    for help in ["--help", "-h"] {
        let output = Command::new(BIN).arg(help).captured().unwrap();
        assert!(output.status.success(), "{help}");
        assert!(output.stderr.is_empty(), "{help}");
        assert!(
            output
                .stdout
                .starts_with(b"weekend-replicate keygen <new-credentials-dir>"),
            "{help}"
        );
    }
    for args in [
        vec![],
        vec!["unknown"],
        vec!["wrong", "path"],
        vec!["wrong", "source", "stream"],
        vec!["wrong", "dir", "stream", "identity"],
        vec!["wrong", "source", "stream", "address", "credentials", "pin"],
        vec![
            "wrong",
            "dir",
            "stream",
            "identity",
            "address",
            "credentials",
            "pin",
        ],
    ] {
        let output = Command::new(BIN).args(args).captured().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("weekend-replicate keygen"));
    }
}

#[test]
fn local_capture_preserves_both_roots_without_advancing_follower_status() {
    use sha2::{Digest, Sha256};
    use std::fs;
    use weekend_db::{
        Database, Limits, ReadOnlyDatabase,
        replication::{Follower, Primary},
    };

    let root = fixture::Root::new("capture");
    let source = root.0.join("primary");
    let image = root.0.join("capture");
    let descriptor = root.0.join("descriptor");
    let follower = root.0.join("follower");
    fs::create_dir(&follower).unwrap();
    let limits = Limits::default();
    let (enrollment, retained) = {
        let db = Database::create_file(&source, limits).unwrap();
        let collection = db.create_collection().unwrap();
        let put = |n| {
            let mut tx = db.begin();
            tx.put(collection, b"key", &db.unsigned(n).unwrap())
                .unwrap();
            tx.commit().unwrap()
        };
        assert_eq!(put(41), 2);
        let retained = db.retain_snapshot(&db.snapshot()).unwrap();
        assert_eq!(put(42), 4);
        (
            Primary::new(&db, [0x11; 16]).unwrap().enrollment(),
            retained,
        )
    };
    let identity = format!("{:032x}", u128::from_be_bytes(enrollment.file_identity));
    let status = |verb| {
        let out = Command::new(BIN)
            .arg(verb)
            .arg(&follower)
            .args([fixture::ID, &identity])
            .captured()
            .unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(status("follower-init"), "follower empty\n");
    let capture = Command::new(BIN)
        .arg("capture")
        .arg(&source)
        .arg(fixture::ID)
        .arg(&image)
        .arg(&descriptor)
        .captured()
        .unwrap();
    assert!(capture.status.success() && capture.stderr.is_empty());
    let bytes = fs::read(&image).unwrap();
    let digest = Sha256::digest(&bytes);
    assert_eq!(
        String::from_utf8(capture.stdout).unwrap(),
        format!(
            "local captured_revision=4 stream={} file_identity={identity}\nlocal export_length={} export_digest={digest:x}\n",
            fixture::ID,
            bytes.len()
        )
    );
    for file in [&source, &image] {
        let db = ReadOnlyDatabase::open_file(file, Default::default()).unwrap();
        db.check().unwrap();
        assert_eq!(db.retained_ids().unwrap(), [retained]);
        for (snap, revision, n) in [
            (db.snapshot(), 4, 42),
            (db.retained_snapshot(retained).unwrap(), 2, 41),
        ] {
            assert_eq!(snap.revision(), revision);
            assert_eq!(
                snap.get(db.collection_id(1), b"key")
                    .unwrap()
                    .unwrap()
                    .as_u64(),
                Ok(n)
            );
        }
    }
    let report = status("status");
    assert!(report.starts_with("follower empty\nstatus requires_recovery=false "));
    assert!(!report.contains("durable_revision="));
    let reopened = Follower::open(&follower, enrollment, limits).unwrap();
    assert_eq!(reopened.progress().unwrap(), None);
    assert!(reopened.replica().is_none());
}

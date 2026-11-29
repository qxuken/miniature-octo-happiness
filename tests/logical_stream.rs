#![cfg(any(target_os = "macos", target_os = "linux", windows))]
use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};
use weekend_db::{
    Database, DatabaseOptions, Limits, ReadOnlyDatabase,
    storage::{self, FileCapacity, FileFormat, LogicalOptions},
};

struct Trial(PathBuf);
impl Trial {
    fn new(label: &str) -> Self {
        let p = std::env::temp_dir().join(format!("wdb-logical-{label}-{}", std::process::id()));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Trial {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn options() -> LogicalOptions {
    LogicalOptions {
        limits: Limits {
            max_live_bytes: 64 << 20,
            max_bytes: 1 << 30,
            max_value_bytes: 1 << 30,
            max_transaction_bytes: 1 << 30,
            ..Limits::default()
        },
        max_stream_bytes: 2 << 30,
        max_nodes: 100,
        restore_format: FileFormat::Extended(FileCapacity::Unbounded),
    }
}
fn seed(path: &Path, n: usize) {
    let db = Database::create_file_with_options(
        path,
        DatabaseOptions::from(options().limits).with_file_capacity(FileCapacity::Unbounded),
    )
    .unwrap();
    let c = db.create_collection().unwrap();
    let nested = db
        .map()
        .unwrap()
        .map_set(
            b"list",
            &db.list()
                .unwrap()
                .list_push(&db.unsigned(32).unwrap())
                .unwrap(),
        )
        .unwrap();
    let mut t = db.begin();
    t.put(c, b"meta", &nested).unwrap();
    t.commit().unwrap();
    drop(t);
    db.put_blob(c, b"payload", n as u64, io::repeat(0x35))
        .unwrap();
    assert_eq!(db.retain_snapshot(&db.snapshot()).unwrap(), 1);
    db.put_blob(c, b"payload", n as u64, io::repeat(0xc1))
        .unwrap();
}
struct Matches(u8, usize);
impl Write for Matches {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        assert!(buf.iter().all(|b| *b == self.0));
        self.1 += buf.len();
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn verify(path: &Path, n: usize) {
    let db = ReadOnlyDatabase::open_file(path, options().limits.into()).unwrap();
    db.check().unwrap();
    assert_eq!(db.retained_ids().unwrap(), [1]);
    for (snapshot, revision, byte) in [
        (db.snapshot(), 5, 0xc1),
        (db.retained_snapshot(1).unwrap(), 3, 0x35),
    ] {
        assert_eq!(snapshot.revision(), revision);
        let c = db.collection_id(1);
        assert_eq!(snapshot.count(c).unwrap(), 2);
        let mut out = Matches(byte, 0);
        assert_eq!(
            snapshot.copy_blob(c, b"payload", &mut out).unwrap(),
            Some(n as u64)
        );
        assert_eq!(out.1, n);
        assert_eq!(
            snapshot
                .get(c, b"meta")
                .unwrap()
                .unwrap()
                .map_get(b"list")
                .unwrap()
                .unwrap()
                .list_get(0)
                .unwrap()
                .as_u64()
                .unwrap(),
            32
        );
    }
}
// Compare re-export directly to the saved wire image, including identity, record
// revisions, bookmark allocator, and checksum, without buffering either stream.
struct Compare(BufReader<File>);
impl Write for Compare {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let mut scratch = [0; 8192];
        for chunk in b.chunks(scratch.len()) {
            self.0.read_exact(&mut scratch[..chunk.len()])?;
            assert_eq!(chunk, &scratch[..chunk.len()]);
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn round_trip(label: &str, n: usize) {
    let dir = Trial::new(label);
    let src = dir.0.join("source");
    let wire = dir.0.join("logical");
    let dst = dir.0.join("restored");
    seed(&src, n);
    let start = std::time::Instant::now();
    let export = storage::export_logical_stream(
        &src,
        BufWriter::new(File::create(&wire).unwrap()),
        options(),
    )
    .unwrap();
    let export_time = start.elapsed();
    assert_eq!(fs::metadata(&wire).unwrap().len(), export.bytes as u64);
    if n < 1 << 20 {
        let expected = storage::export_logical_file_with_options(&src, options()).unwrap();
        assert_eq!(fs::read(&wire).unwrap(), expected);
    } else {
        assert!(export.bytes > 1 << 30);
    }
    let start = std::time::Instant::now();
    let import = storage::import_logical_stream(
        BufReader::new(File::open(&wire).unwrap()),
        export.bytes,
        &dst,
        options(),
    )
    .unwrap();
    let import_time = start.elapsed();
    assert_eq!((export.bytes, export.nodes), (import.bytes, import.nodes));
    verify(&dst, n);
    let mut compare = Compare(BufReader::new(File::open(&wire).unwrap()));
    let again = storage::export_logical_stream(&dst, &mut compare, options()).unwrap();
    assert_eq!(again.bytes, export.bytes);
    assert_eq!(compare.0.read(&mut [0]).unwrap(), 0);
    assert!(export.peak_engine_bytes <= 64 << 20 && import.peak_engine_bytes <= 64 << 20);
    println!(
        "logical_bytes={} export={export_time:?} import={import_time:?} export_peak={} import_peak={} nodes={}",
        export.bytes, export.peak_engine_bytes, import.peak_engine_bytes, import.nodes
    );
}
#[test]
fn canonical_round_trip() {
    round_trip("small", 12000)
}
#[test]
#[ignore = "native greater-than-1-GiB streaming round trip"]
fn gib_round_trip() {
    round_trip("gib", (1 << 29) + 12345)
}

#[test]
fn interruption_before_publication() {
    const CHILD: &str = "WDB_LOGICAL_INTERRUPT_DIR";
    if let Some(dir) = std::env::var_os(CHILD) {
        struct ExitDuringBlob(File, usize);
        impl Read for ExitDuringBlob {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if self.1 == 0 {
                    std::process::exit(71);
                }
                let n = buf.len().min(self.1);
                let n = self.0.read(&mut buf[..n])?;
                self.1 -= n;
                Ok(n)
            }
        }
        let dir = PathBuf::from(dir);
        let f = File::open(dir.join("wire")).unwrap();
        let len = f.metadata().unwrap().len() as usize;
        storage::import_logical_stream(
            ExitDuringBlob(f, (1 << 20) + 42),
            len,
            dir.join("destination"),
            options(),
        )
        .unwrap();
        panic!("did not interrupt");
    }
    let dir = Trial::new("interrupted");
    let wire = dir.0.join("wire");
    let dst = dir.0.join("destination");
    let src = dir.0.join("source");
    seed(&src, 2 << 20);
    let s = storage::export_logical_stream(&src, File::create(&wire).unwrap(), options()).unwrap();
    let code = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "interruption_before_publication"])
        .env(CHILD, &dir.0)
        .status()
        .unwrap()
        .code();
    assert_eq!(code, Some(71));
    assert!(!dst.exists());
    let mut bad = fs::read(&wire).unwrap();
    *bad.last_mut().unwrap() ^= 1;
    assert!(storage::import_logical_stream(&bad[..], s.bytes, &dst, options()).is_err());
    assert!(!dst.exists());
    storage::import_logical_stream(File::open(&wire).unwrap(), s.bytes, &dst, options()).unwrap();
    verify(&dst, 2 << 20);
    fs::write(&dst, b"preserve existing").unwrap();
    assert!(
        storage::import_logical_stream(File::open(&wire).unwrap(), s.bytes, &dst, options())
            .is_err()
    );
    assert_eq!(fs::read(dst).unwrap(), b"preserve existing");
}

#[test]
fn version_one_fixture_and_stream_admission() {
    let dir = Trial::new("admission");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    let target = dir.0.join("target");
    let mut trailing = wire.to_vec();
    trailing.push(0);
    for (input, length, limits) in [
        (
            wire,
            wire.len(),
            LogicalOptions {
                max_stream_bytes: wire.len() - 1,
                ..options()
            },
        ),
        (
            wire,
            wire.len(),
            LogicalOptions {
                max_nodes: 0,
                ..options()
            },
        ),
        (&wire[..wire.len() - 1], wire.len(), options()),
        (trailing.as_slice(), wire.len(), options()),
    ] {
        assert!(storage::import_logical_stream(input, length, &target, limits).is_err());
        assert!(!target.exists());
    }
    // The same wire bytes round-trip through all supported restore formats.
    for format in [FileFormat::V2, FileFormat::Packed, options().restore_format] {
        let limits = LogicalOptions {
            restore_format: format,
            ..options()
        };
        storage::import_logical_stream(wire, wire.len(), &target, limits).unwrap();
        let mut out = Vec::new();
        storage::export_logical_stream(&target, &mut out, limits).unwrap();
        assert_eq!(out, wire);
        fs::remove_file(&target).unwrap();
    }
}

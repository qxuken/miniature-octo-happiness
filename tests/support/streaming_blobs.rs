use super::*;
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};
use std::process::Command;
use weekend_db::{CollectionId, Snapshot};

const FIRST: usize = 1_000_000_000;
const SECOND: usize = 2_147_483_645;
const INTERRUPT: &str = "WDB_TEST_INTERRUPT_BLOB";

fn policy() -> Limits {
    Limits {
        max_live_bytes: 64 << 20,
        max_bytes: SECOND,
        max_value_bytes: SECOND + 16,
        max_transaction_bytes: SECOND + 1024,
        ..Limits::default()
    }
}

// Every block starts with its file position. This detects duplicated, swapped
// or missing blocks as well as truncation at the non-aligned final byte.
struct Payload {
    position: usize,
    length: usize,
    seed: u8,
}
impl Read for Payload {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let mut used = 0;
        while used < out.len() && self.position < self.length {
            let within = self.position % 4096;
            let amount = (4096 - within)
                .min(self.length - self.position)
                .min(out.len() - used);
            let slice = &mut out[used..used + amount];
            slice.fill(self.seed);
            if within < 8 {
                let n = amount.min(8 - within);
                let block = (self.position as u64 / 4096).to_le_bytes();
                slice[..n].copy_from_slice(&block[within..within + n]);
            }
            self.position += amount;
            used += amount;
        }
        Ok(used)
    }
}
fn payload(length: usize, seed: u8) -> Payload {
    Payload {
        position: 0,
        length,
        seed,
    }
}
struct Hash(Sha256);
impl Write for Hash {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.update(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn expected_digest(len: usize, seed: u8) -> [u8; 32] {
    let mut digest = Hash(Sha256::new());
    assert_eq!(
        io::copy(&mut payload(len, seed), &mut digest).unwrap(),
        len as u64
    );
    digest.0.finalize().into()
}
fn hash_row(view: Snapshot<'_>, id: CollectionId, len: usize, expected: [u8; 32]) {
    let mut digest = Hash(Sha256::new());
    assert_eq!(
        view.copy_blob(id, b"movie", &mut digest),
        Ok(Some(len as u64))
    );
    assert_eq!(<[u8; 32]>::from(digest.0.finalize()), expected);
}

struct Interrupted {
    remaining: usize,
}
impl Read for Interrupted {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.remaining == 0 {
            std::process::exit(73);
        }
        let n = self.remaining.min(out.len());
        out[..n].fill(0xee);
        self.remaining -= n;
        Ok(n)
    }
}
#[test]
#[ignore = "multi-GiB native streaming and maintenance qualification"]
fn native_streaming_lifecycle() {
    if let Some(path) = std::env::var_os(INTERRUPT) {
        let db = Database::open_file(path, policy()).unwrap();
        db.put_blob(
            db.collection_id(1),
            b"movie",
            SECOND as u64,
            Interrupted {
                remaining: (1 << 20) + 3 * 65536,
            },
        )
        .unwrap();
        panic!("upload unexpectedly finished")
    }
    let dir = Dir::new();
    let original = dir.path("original");
    let first = expected_digest(FIRST, 13);
    let second = expected_digest(SECOND, 37);
    let db = Database::create_file_with_options(
        &original,
        DatabaseOptions::from(policy()).with_file_capacity(FileCapacity::Unbounded),
    )
    .unwrap();
    let id = db.create_collection().unwrap();
    let start = Instant::now();
    db.put_blob(id, b"movie", FIRST as u64, payload(FIRST, 13))
        .unwrap();
    let retained = db.retain_snapshot(&db.snapshot()).unwrap();
    let old_revision = db.snapshot().revision();
    let size = db.storage_space().unwrap().committed_bytes;
    println!(
        "first write {:?}, {} engine peak bytes",
        start.elapsed(),
        db.memory_usage().peak_bytes
    );
    assert!(db.memory_usage().peak_bytes <= 64 << 20);
    drop(db);
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "streaming_blobs::native_streaming_lifecycle",
            "--ignored",
            "--nocapture",
        ])
        .env(INTERRUPT, &original)
        .status()
        .unwrap();
    assert_eq!(child.code(), Some(73));
    assert!(fs::metadata(&original).unwrap().len() > size);
    let db = Database::open_file(&original, policy()).unwrap();
    let id = db.collection_id(1);
    assert_eq!(db.snapshot().revision(), old_revision);
    hash_row(db.snapshot(), id, FIRST, first);
    hash_row(db.retained_snapshot(retained).unwrap(), id, FIRST, first);
    let before = db.snapshot();
    let start = Instant::now();
    let new_revision = db
        .put_blob(id, b"movie", SECOND as u64, payload(SECOND, 37))
        .unwrap();
    println!(
        "replacement write {:?}, {} engine peak bytes",
        start.elapsed(),
        db.memory_usage().peak_bytes
    );
    hash_row(before, id, FIRST, first);
    assert!(db.memory_usage().peak_bytes <= 64 << 20);
    drop(db);
    let verify = |p: &Path| {
        let view = ReadOnlyDatabase::open_file(p, policy().into()).unwrap();
        let id = view.collection_id(1);
        assert_eq!(view.snapshot().revision(), new_revision);
        let start = Instant::now();
        hash_row(view.snapshot(), id, SECOND, second);
        hash_row(view.retained_snapshot(retained).unwrap(), id, FIRST, first);
        println!(
            "{}: both SHA-256 reads {:?}, {} engine peak bytes",
            p.file_name().unwrap().to_string_lossy(),
            start.elapsed(),
            view.memory_usage().peak_bytes
        );
        assert!(view.memory_usage().peak_bytes <= 64 << 20);
    };
    verify(&original);
    let backup = dir.path("backup");
    let restored = dir.path("restore");
    storage::backup_file(&original, &backup, policy()).unwrap();
    verify(&backup);
    storage::restore_file(&backup, &restored, policy()).unwrap();
    verify(&restored);
    fs::remove_file(backup).unwrap();
    fs::remove_file(restored).unwrap();
    // The compact-copy API is available on all supported native platforms.
    let compact = dir.path("compact");
    let mut db = Database::open_file(&original, policy()).unwrap();
    let stats = db
        .compact_to(storage::FileStore::create(&compact).unwrap())
        .unwrap();
    assert!(stats.after_bytes < stats.before_bytes);
    assert!(db.memory_usage().peak_bytes <= 64 << 20);
    drop(db);
    verify(&compact);
    #[cfg(unix)]
    {
        fs::remove_file(compact).unwrap();
        Database::compact_file(&original, policy()).unwrap();
        verify(&original);
    }
    println!("digests {first:02x?} {second:02x?}");
}

#[test]
#[ignore = "paired hosted benchmark"]
fn paired_write_measurement() {
    let dir = Dir::new();
    let db = Database::create_file_with_options(
        dir.path("measure"),
        DatabaseOptions::from(policy()).with_file_capacity(FileCapacity::Unbounded),
    ).unwrap();
    let id = db.create_collection().unwrap();
    let start = Instant::now();
    db.put_blob(id,b"movie", FIRST as u64,payload(FIRST,13)).unwrap();
    let retained=db.retain_snapshot(&db.snapshot()).unwrap();
    println!("first write {:?}, {} peak bytes",start.elapsed(),db.memory_usage().peak_bytes);
    let start=Instant::now();
    db.put_blob(id,b"movie",SECOND as u64,payload(SECOND,37)).unwrap();
    println!("replacement write {:?}, {} peak bytes",start.elapsed(),db.memory_usage().peak_bytes);
    hash_row(db.snapshot(),id,SECOND,expected_digest(SECOND,37));
    hash_row(db.retained_snapshot(retained).unwrap(),id,FIRST,expected_digest(FIRST,13));
    assert!(db.memory_usage().peak_bytes <= 64<<20);
}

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

/// Refuse one I/O call, including the final flush or EOF probe. The accepted
/// prefix lets the test distinguish a clean stop from continuing after error.
struct FaultStream<T> {
    inner: T,
    calls: usize,
    fail: Option<usize>,
}
impl<T> FaultStream<T> {
    fn new(inner: T, fail: Option<usize>) -> Self {
        Self {
            inner,
            calls: 0,
            fail,
        }
    }
    fn step(&mut self) -> io::Result<()> {
        let call = self.calls;
        self.calls += 1;
        if self.fail == Some(call) {
            Err(io::Error::other("injected stream failure"))
        } else {
            Ok(())
        }
    }
}
impl<T: Write> Write for FaultStream<T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.step()?;
        self.inner.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.step()?;
        self.inner.flush()
    }
}
impl<T: Read> Read for FaultStream<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.step()?;
        self.inner.read(buf)
    }
}

#[test]
fn stream_export_preserves_each_write_and_flush_failure() {
    use weekend_db::Error;
    let dir = Trial::new("export-failures");
    let source = dir.0.join("source");
    seed(&source, 8192);
    let mut clean = FaultStream::new(Vec::new(), None);
    let stats = storage::export_logical_stream(&source, &mut clean, options()).unwrap();
    assert_eq!(stats.bytes, clean.inner.len());
    for call in 0..clean.calls {
        let mut output = FaultStream::new(Vec::new(), Some(call));
        assert_eq!(
            storage::export_logical_stream(&source, &mut output, options()).err(),
            Some(Error::Io),
            "call {call}"
        );
        assert_eq!(output.calls, call + 1);
        assert!(clean.inner.starts_with(&output.inner));
    }
    // On the last call the checksum is complete but the sink refuses flush.
    let mut last = FaultStream::new(Vec::new(), Some(clean.calls - 1));
    assert_eq!(
        storage::export_logical_stream(&source, &mut last, options()).err(),
        Some(Error::Io)
    );
    assert_eq!(last.inner, clean.inner);
    verify(&source, 8192);
}

#[test]
fn stream_import_cleans_staging_on_each_read_failure() {
    use weekend_db::Error;
    let dir = Trial::new("import-failures");
    let source = dir.0.join("source");
    let destination = dir.0.join("destination");
    seed(&source, 8192);
    let mut wire = Vec::new();
    storage::export_logical_stream(&source, &mut wire, options()).unwrap();
    for format in [FileFormat::V2, options().restore_format] {
        let options = LogicalOptions {
            restore_format: format,
            ..options()
        };
        let mut clean = FaultStream::new(wire.as_slice(), None);
        let stats =
            storage::import_logical_stream(&mut clean, wire.len(), &destination, options).unwrap();
        assert_eq!(stats.bytes, wire.len());
        fs::remove_file(&destination).unwrap();
        for call in 0..clean.calls {
            let mut input = FaultStream::new(wire.as_slice(), Some(call));
            assert_eq!(
                storage::import_logical_stream(&mut input, wire.len(), &destination, options).err(),
                Some(Error::Io),
                "{format:?} call {call}"
            );
            assert_eq!(input.calls, call + 1);
            assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
            assert!(source.is_file());
        }
        storage::import_logical_stream(&wire[..], wire.len(), &destination, options).unwrap();
        let mut reexport = Vec::new();
        storage::export_logical_stream(&destination, &mut reexport, options).unwrap();
        assert_eq!(reexport, wire);
        fs::remove_file(&destination).unwrap();
    }
}

#[test]
fn stream_rejects_invalid_options_sources_and_destinations() {
    use weekend_db::{Error, storage::SimulatedDisk};
    let dir = Trial::new("admission-errors");
    let path = dir.0.join("file");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    let invalid = Limits {
        max_depth: 0,
        ..Limits::default()
    };
    let disk = SimulatedDisk::new().unwrap();
    assert_eq!(
        storage::import_logical_on(wire, disk.clone(), invalid),
        Err(Error::Invalid)
    );
    assert_eq!(
        storage::export_logical_on(disk.clone(), invalid),
        Err(Error::Invalid)
    );
    assert!(disk.durable_image().unwrap().is_empty());
    assert_eq!(
        storage::import_logical_file(wire, &path, invalid),
        Err(Error::Invalid)
    );
    assert_eq!(
        storage::export_logical_file(&path, Limits::default()),
        Err(Error::NotFound)
    );
    assert_eq!(
        storage::export_logical_stream(&path, io::sink(), invalid.into()).err(),
        Some(Error::Invalid)
    );
    assert_eq!(
        storage::export_logical_stream(&path, io::sink(), options()).err(),
        Some(Error::NotFound)
    );
    assert_eq!(
        storage::import_logical_stream(wire, wire.len(), &path, invalid.into()).err(),
        Some(Error::Invalid)
    );
    let destination = dir.0.join("missing").join("file");
    assert_eq!(
        storage::import_logical_stream(wire, wire.len(), destination, options()).err(),
        Some(Error::Io)
    );
    fs::write(&path, b"original").unwrap();
    assert_eq!(
        storage::export_logical_stream(&path, io::sink(), options()).err(),
        Some(Error::Corrupt)
    );
    assert_eq!(
        storage::import_logical_stream(wire, wire.len(), &path, options()).err(),
        Some(Error::Io)
    );
    assert_eq!(fs::read(&path).unwrap(), b"original");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[test]
fn stream_envelope_checks_length_version_payload_and_trailer_independently() {
    use weekend_db::Error;
    let dir = Trial::new("envelope");
    let path = dir.0.join("new");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    let opts = LogicalOptions {
        max_stream_bytes: wire.len(),
        ..options()
    };
    let check = |input: &[u8], declared, opts, error| {
        assert_eq!(
            storage::import_logical_stream(input, declared, &path, opts).err(),
            Some(error)
        );
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
    };
    check(wire, wire.len() + 1, opts, Error::Limit);
    check(wire, 79, opts, Error::Corrupt);
    for offset in [0, 8, wire.len() - 1] {
        let mut modified = wire.to_vec();
        modified[offset] ^= 1;
        check(
            &modified,
            wire.len(),
            opts,
            if offset < 16 {
                Error::UnsupportedFormat
            } else {
                Error::Corrupt
            },
        );
    }
    check(&wire[..wire.len() - 1], wire.len(), opts, Error::Corrupt);
    let mut extra = wire.to_vec();
    extra.push(0);
    check(&extra, wire.len(), opts, Error::Corrupt);
    // An extra payload byte belongs before the checksum. The parser must
    // detect it before reading the trailer or attempting publication.
    let payload_end = wire.len() - 8;
    let mut framed = wire.to_vec();
    framed.insert(payload_end, 1);
    for format in [FileFormat::V2, options().restore_format] {
        let mut input = framed.as_slice();
        let options = LogicalOptions {
            restore_format: format,
            ..options()
        };
        assert_eq!(
            storage::import_logical_stream(&mut input, framed.len(), &path, options).err(),
            Some(Error::Corrupt)
        );
        assert_eq!(input, &framed[payload_end..]);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
    }
    storage::import_logical_stream(wire, wire.len(), &path, opts).unwrap();
}

#[test]
fn export_requires_the_source_lease_before_writing_any_logical_bytes() {
    let dir = Trial::new("export-lease");
    let path = dir.0.join("source");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    storage::import_logical_stream(wire, wire.len(), &path, options()).unwrap();
    let db = Database::open_file(&path, Limits::default()).unwrap();
    let mut out = Vec::new();
    assert_eq!(
        storage::export_logical_stream(&path, &mut out, options()).err(),
        Some(weekend_db::Error::Busy)
    );
    assert!(out.is_empty());
    drop(db);
    let mut limited = options();
    limited.limits.max_live_bytes = 0;
    assert_eq!(
        storage::export_logical_stream(&path, &mut out, limited).err(),
        Some(weekend_db::Error::Limit)
    );
    assert!(out.is_empty());
    storage::export_logical_stream(&path, &mut out, options()).unwrap();
    assert_eq!(out, wire);
}

struct AtTrailer<'a, F> {
    remaining: &'a [u8],
    inspect: Option<F>,
}
impl<F: FnOnce()> Read for AtTrailer<'_, F> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.remaining.len() == 8 {
            self.inspect.take().unwrap()();
        }
        self.remaining.read(buf)
    }
}

#[test]
fn logical_import_stages_extended_rows_before_reading_the_trailer() {
    let dir = Trial::new("stage-order");
    let source = dir.0.join("source");
    let destination = dir.0.join("restored");
    seed(&source, 8192);
    let mut wire = Vec::new();
    storage::export_logical_stream(&source, &mut wire, options()).unwrap();
    for format in [FileFormat::V2, FileFormat::Packed, options().restore_format] {
        let extended = format == options().restore_format;
        let opts = LogicalOptions {
            restore_format: format,
            ..options()
        };
        // In the non-streaming formats, refuse the late create once, then retry.
        let attempts: &[bool] = if extended { &[false] } else { &[true, false] };
        for &refuse in attempts {
            let inspect = || {
                assert!(!destination.exists());
                let stages: Vec<_> = fs::read_dir(&dir.0)
                    .unwrap()
                    .map(Result::unwrap)
                    .filter(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with(".wdb-import-")
                    })
                    .collect();
                assert_eq!(stages.len(), 1);
                let image = stages[0].path().join("image");
                if extended {
                    assert!(fs::metadata(image).unwrap().len() >= 8192);
                } else {
                    assert!(!image.exists());
                    if refuse {
                        File::create_new(image).unwrap();
                    }
                }
            };
            let mut input = AtTrailer {
                remaining: &wire,
                inspect: Some(inspect),
            };
            let result = storage::import_logical_stream(&mut input, wire.len(), &destination, opts);
            assert!(input.inspect.is_none());
            if refuse {
                assert_eq!(result.err(), Some(weekend_db::Error::AlreadyExists));
                assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
            } else {
                assert_eq!(result.unwrap().bytes, wire.len());
                assert_eq!(
                    storage::inspect_file(&destination, opts.limits)
                        .unwrap()
                        .format_version,
                    format.version()
                );
                verify(&destination, 8192);
                fs::remove_file(&destination).unwrap();
            }
        }
    }
}

#[test]
fn truncated_byte_payloads_report_corruption_in_each_restore_format() {
    use weekend_db::Error;
    let dir = Trial::new("short-byte-body");
    let source = dir.0.join("source");
    let destination = dir.0.join("destination");
    for n in [16, 8192] {
        seed(&source, n);
        let mut wire = Vec::new();
        storage::export_logical_stream(&source, &mut wire, options()).unwrap();
        let body = wire
            .windows(n)
            .position(|bytes| bytes.iter().all(|b| *b == 0x35))
            .unwrap();
        for format in [FileFormat::V2, FileFormat::Packed, options().restore_format] {
            let opts = LogicalOptions {
                restore_format: format,
                ..options()
            };
            assert_eq!(
                storage::import_logical_stream(
                    &wire[..body + n - 1],
                    wire.len(),
                    &destination,
                    opts
                )
                .err(),
                Some(Error::Corrupt),
                "format={format:?} bytes={n}"
            );
            assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
        }
        fs::remove_file(&source).unwrap();
    }
}

#[test]
fn streamed_blob_node_and_weight_limits_stop_before_the_body() {
    use weekend_db::Error;
    let dir = Trial::new("blob-admission");
    let source = dir.0.join("source");
    let destination = dir.0.join("restored");
    let len = 8192;
    seed(&source, len);
    let mut wire = Vec::new();
    let mut opts = options();
    opts.limits.max_value_bytes = len + 16;
    opts.max_nodes = 8; // Two DATA revisions, each with map/list/scalar and BLOB.
    let exported = storage::export_logical_stream(&source, &mut wire, opts).unwrap();
    assert_eq!(exported.nodes, opts.max_nodes);
    let restored =
        storage::import_logical_stream(&wire[..], wire.len(), &destination, opts).unwrap();
    assert_eq!(restored.nodes, exported.nodes);
    verify(&destination, len);
    fs::remove_file(&destination).unwrap();

    for (nodes, weight, first_body_byte) in [(7, len + 16, 0xc1), (8, len + 15, 0x35)] {
        let mut limited = opts;
        limited.max_nodes = nodes;
        limited.limits.max_value_bytes = weight;
        let mut input = wire.as_slice();
        assert_eq!(
            storage::import_logical_stream(&mut input, wire.len(), &destination, limited).err(),
            Some(Error::Limit)
        );
        assert_eq!(&input[..len], vec![first_body_byte; len]);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    }

    opts.max_nodes -= 1;
    let mut partial = Vec::new();
    assert_eq!(
        storage::export_logical_stream(&source, &mut partial, opts).err(),
        Some(Error::Limit)
    );
    assert!(wire.starts_with(&partial));
    // The BLOB value tag and length are emitted only after node admission.
    assert_eq!(&wire[partial.len() + 9..][..len], vec![0xc1; len]);
}

#[cfg(windows)]
#[test]
fn windows_import_rejects_invalid_paths_before_reading_rows_or_staging() {
    use weekend_db::Error;

    let dir = Trial::new("windows-path-admission");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    for (path, error) in [
        (dir.0.join("x".repeat(32767)), Error::Limit),
        (dir.0.join("a\0b"), Error::Invalid),
        (PathBuf::from("C:"), Error::Invalid),
        (dir.0.join("name:stream"), Error::Invalid),
    ] {
        let mut input = wire;
        let result = storage::import_logical_stream(&mut input, wire.len(), &path, options());
        assert_eq!(result.err(), Some(error));
        assert_eq!(input, &wire[32..]);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
    }
    let destination = dir.0.join("valid.wdb");
    storage::import_logical_stream(wire, wire.len(), &destination, options()).unwrap();
    let mut restored = Vec::new();
    storage::export_logical_stream(destination, &mut restored, options()).unwrap();
    assert_eq!(restored, wire);
}

#[test]
fn logical_wire_is_identical_across_physical_formats_and_recovery_modes() {
    let dir = Trial::new("formats");
    let source = dir.0.join("source");
    let length = 512 * 1024;
    seed(&source, length);
    let canonical = storage::export_logical_file_with_options(&source, options()).unwrap();
    for format in [
        FileFormat::V2,
        FileFormat::Packed,
        FileFormat::Extended(FileCapacity::Unbounded),
    ] {
        let opts = LogicalOptions {
            restore_format: format,
            ..options()
        };
        let path = dir.0.join(format!("v{}", format.version()));
        storage::import_logical_file_with_options(&canonical, &path, opts).unwrap();
        let info = storage::inspect_file(&path, opts.limits).unwrap();
        assert_eq!(info.format_version, format.version());
        verify(&path, length);

        let eager = storage::export_logical_file_with_options(&path, opts).unwrap();
        assert_eq!(eager, canonical);
        let mut paged = Vec::new();
        let mut reader = opts;
        if format == FileFormat::Extended(FileCapacity::Unbounded) {
            reader.limits.max_live_bytes = length / 2;
        }
        let stats = storage::export_logical_stream(&path, &mut paged, reader).unwrap();
        assert!(stats.peak_engine_bytes <= reader.limits.max_live_bytes);
        assert_eq!(stats.nodes, 8);
        assert_eq!(stats.bytes, canonical.len());
        assert_eq!(paged, canonical);
    }
}

#[cfg(unix)]
#[test]
fn verifying_the_staged_import_catches_damaged_current_and_retained_blobs() {
    use std::io::{Seek, SeekFrom};

    let dir = Trial::new("staged-body");
    let source = dir.0.join("source");
    let destination = dir.0.join("restored");
    seed(&source, 8192);
    let mut wire = Vec::new();
    storage::export_logical_stream(&source, &mut wire, options()).unwrap();
    for byte in [0x35, 0xc1] {
        let inspect = || {
            assert!(!destination.exists());
            let stage = fs::read_dir(&dir.0)
                .unwrap()
                .map(Result::unwrap)
                .find(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".wdb-import-")
                })
                .unwrap();
            let path = stage.path().join("image");
            let bytes = fs::read(&path).unwrap();
            let start = bytes
                .windows(64)
                .position(|chunk| chunk == [byte; 64])
                .unwrap();
            let mut file = File::options().write(true).open(path).unwrap();
            file.seek(SeekFrom::Start((start + 32) as u64)).unwrap();
            file.write_all(&[byte ^ 1]).unwrap();
            file.sync_all().unwrap();
        };
        let mut input = AtTrailer {
            remaining: &wire,
            inspect: Some(inspect),
        };
        assert_eq!(
            storage::import_logical_stream(&mut input, wire.len(), &destination, options()).err(),
            Some(weekend_db::Error::Corrupt)
        );
        assert!(input.remaining.is_empty() && input.inspect.is_none());
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
        assert!(!destination.exists());
    }
    storage::import_logical_stream(wire.as_slice(), wire.len(), &destination, options()).unwrap();
    verify(&destination, 8192);
    let mut reopened = Vec::new();
    storage::export_logical_stream(&destination, &mut reopened, options()).unwrap();
    assert_eq!(reopened, wire);
}

#[test]
fn restore_budget_refusals_leave_no_published_database() {
    let dir = Trial::new("restore-budget");
    let destination = dir.0.join("restored");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    for format in [FileFormat::V2, FileFormat::Packed, options().restore_format] {
        let opts = LogicalOptions {
            restore_format: format,
            ..options()
        };
        let stats = storage::import_logical_stream(wire, wire.len(), &destination, opts).unwrap();
        fs::remove_file(&destination).unwrap();
        let probe = |budget| {
            let mut input = wire;
            let mut limited = opts;
            limited.limits.max_live_bytes = budget;
            match storage::import_logical_stream(&mut input, wire.len(), &destination, limited) {
                Ok(stats) => {
                    assert!(stats.peak_engine_bytes <= budget);
                    let mut out = Vec::new();
                    storage::export_logical_stream(&destination, &mut out, opts).unwrap();
                    assert_eq!(out, wire);
                    fs::remove_file(&destination).unwrap();
                    None
                }
                Err(e) => {
                    assert_eq!(e, weekend_db::Error::Limit, "{format:?}, budget {budget}");
                    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
                    Some(input.len())
                }
            }
        };
        let early = probe(0).unwrap();
        // A tighter budget can change how much capacity the importer reserves.
        // Locate adjacent observed refusal and success budgets.
        let mut low = 0;
        let mut high = opts.limits.max_live_bytes;
        let mut middle = stats.peak_engine_bytes - 1;
        while high - low > 1 {
            if probe(middle).is_some() {
                low = middle;
            } else {
                high = middle;
            }
            middle = low + (high - low) / 2;
        }
        assert_eq!(probe(low), Some(0), "{format:?}, budget {low}");
        if format == options().restore_format {
            assert_eq!(early, wire.len() - 32);
            // Bracket two refusals separated by consumption of the trailer.
            high = low;
            low = 0;
            while high - low > 1 {
                let middle = low + (high - low) / 2;
                if probe(middle) == Some(0) {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            assert!(probe(low).is_some_and(|remaining| remaining > 0));
            assert_eq!(probe(high), Some(0));
        }
        storage::import_logical_stream(wire, wire.len(), &destination, opts).unwrap();
        let mut out = Vec::new();
        storage::export_logical_stream(&destination, &mut out, opts).unwrap();
        assert_eq!(out, wire);
        fs::remove_file(&destination).unwrap();
    }
}

#[test]
fn staged_restore_keeps_the_last_inline_byte_and_streams_the_next() {
    let dir = Trial::new("stage-inline-boundary");
    let source = dir.0.join("source");
    let restored = dir.0.join("restored");
    // A format-4 region is 4096 bytes with a 64-byte object header.
    for (length, expected_blobs) in [(4031, 0), (4032, 0), (4033, 2)] {
        seed(&source, length);
        let mut wire = Vec::new();
        storage::export_logical_stream(&source, &mut wire, options()).unwrap();
        storage::import_logical_stream(wire.as_slice(), wire.len(), &restored, options()).unwrap();
        let image = fs::read(&restored).unwrap();
        let blobs: Vec<_> = image
            .as_chunks::<4096>()
            .0
            .iter()
            .filter(|region| &region[..8] == b"WDBOBJ01" && region[8..12] == 6u32.to_le_bytes())
            .collect();
        assert_eq!(blobs.len(), expected_blobs, "restored length {length}");
        for blob in blobs {
            assert_eq!(blob[16..24], (length as u64).to_le_bytes());
        }
        verify(&restored, length);
        let mut exported = Vec::new();
        storage::export_logical_stream(&restored, &mut exported, options()).unwrap();
        assert_eq!(exported, wire);
        fs::remove_file(&source).unwrap();
        fs::remove_file(&restored).unwrap();
    }
}

#[test]
fn staged_inline_restore_cleans_up_after_budget_refusals() {
    let dir = Trial::new("inline-budget");
    let source = dir.0.join("source");
    let restored = dir.0.join("restored");
    seed(&source, 4032);
    let mut wire = Vec::new();
    storage::export_logical_stream(&source, &mut wire, options()).unwrap();
    let import = |budget| {
        let mut opts = options();
        opts.limits.max_live_bytes = budget;
        storage::import_logical_stream(wire.as_slice(), wire.len(), &restored, opts)
    };
    let peak = import(options().limits.max_live_bytes)
        .unwrap()
        .peak_engine_bytes;
    fs::remove_file(&restored).unwrap();
    // Replay a finite range of limits for this image. Different architectures
    // may charge different sizes for the same staging structures.
    for budget in (0..peak).step_by(512) {
        assert_eq!(
            import(budget).err(),
            Some(weekend_db::Error::Limit),
            "budget {budget}"
        );
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
        assert!(!restored.exists());
    }
    import(peak).unwrap();
    verify(&restored, 4032);
}

#[cfg(unix)]
#[test]
fn moved_publication_parent_refuses_import_and_allows_verified_retry() {
    struct MoveAtEof<'a> {
        wire: &'a [u8],
        parent: &'a Path,
        moved: &'a Path,
        renamed: bool,
    }
    impl Read for MoveAtEof<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.wire.is_empty() && !buf.is_empty() && !self.renamed {
                fs::rename(self.parent, self.moved)?;
                self.renamed = true;
            }
            self.wire.read(buf)
        }
    }

    let trial = Trial::new("moved-parent");
    let source = trial.0.join("source");
    let parent = trial.0.join("restore");
    let moved = trial.0.join("moved");
    let dest = parent.join("database");
    fs::create_dir(&parent).unwrap();
    seed(&source, 12000);
    let mut wire = Vec::new();
    storage::export_logical_stream(&source, &mut wire, options()).unwrap();
    let mut input = MoveAtEof {
        wire: &wire,
        parent: &parent,
        moved: &moved,
        renamed: false,
    };
    let result = storage::import_logical_stream(&mut input, wire.len(), &dest, options());
    assert!(input.renamed);
    assert_eq!(result.err(), Some(weekend_db::Error::Io));
    assert!(!dest.exists());
    assert!(!moved.join("database").exists());

    fs::rename(&moved, &parent).unwrap();
    storage::import_logical_stream(&wire[..], wire.len(), &dest, options()).unwrap();
    verify(&dest, 12000);
    let mut exported = Vec::new();
    storage::export_logical_stream(&dest, &mut exported, options()).unwrap();
    assert_eq!(exported, wire);
}

#[cfg(unix)]
#[test]
fn extended_import_recovers_after_staged_create_runs_out_of_descriptors() {
    const CHILD: &str = "WDB_TEST_STAGED_CREATE_FD_LIMIT";
    if std::env::var_os(CHILD).is_none() {
        let output = Command::new("/bin/sh")
            .args(["-c", "ulimit -n 64 && exec \"$@\"", "staged-create"])
            .arg(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "extended_import_recovers_after_staged_create_runs_out_of_descriptors",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "descriptor-limit child {}: stdout {:?}, stderr {:?}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        return;
    }

    let dir = Trial::new("staged-create-fd-limit");
    let source = dir.0.join("source");
    let destination = dir.0.join("destination");
    seed(&source, 8192);
    let mut wire = Vec::new();
    storage::export_logical_stream(&source, &mut wire, options()).unwrap();
    let mut handles = Vec::new();
    while handles.len() < 64 {
        match File::open("/dev/null") {
            Ok(file) => handles.push(file),
            Err(e) => {
                assert_eq!(e.raw_os_error(), Some(24)); // EMFILE on macOS and Linux
                break;
            }
        }
    }
    assert!(handles.len() < 64);
    let mut input = io::Cursor::new(&wire);
    let failure = storage::with_native_diagnostics(|| {
        storage::import_logical_stream(&mut input, wire.len(), &destination, options())
    })
    .unwrap_err();
    drop(handles);
    assert_eq!(failure.error, weekend_db::Error::Io);
    let native = failure.native.unwrap();
    assert_eq!(native.operation, storage::NativeIoOperation::OpenDirectory);
    assert_eq!(native.raw_os_error, Some(24));
    assert_eq!(input.position(), 32);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    storage::import_logical_stream(&wire[..], wire.len(), &destination, options()).unwrap();
    verify(&destination, 8192);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated 2 MiB Linux tmpfs"]
fn extended_import_refuses_a_full_disk_after_writing_the_file_header() {
    use storage::{NativeIoCategory, NativeIoOperation};
    let parent =
        PathBuf::from(std::env::var_os("WDB_IMPORT_SPACE_VOLUME").expect("scratch volume"));
    let path = parent.join(format!("wdb-import-full-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let dir = Trial(path);
    let destination = dir.0.join("restored");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    let opts = options();
    storage::import_logical_stream(wire, wire.len(), &destination, opts).unwrap();
    let mut header = [0; storage::REGION];
    File::open(&destination)
        .unwrap()
        .read_exact(&mut header)
        .unwrap();
    fs::remove_file(&destination).unwrap();

    let mut ballast = File::create_new(dir.0.join("ballast")).unwrap();
    let block = [0x95; storage::REGION];
    loop {
        assert!(
            ballast.metadata().unwrap().len() <= 2 << 20,
            "expected a dedicated 2 MiB tmpfs"
        );
        if let Err(e) = ballast.write_all(&block) {
            assert_eq!(e.kind(), io::ErrorKind::StorageFull);
            break;
        }
    }
    let full = ballast.metadata().unwrap().len();
    let mut witnessed = false;
    for blocks in 1..=full / storage::REGION as u64 {
        ballast
            .set_len(full - blocks * storage::REGION as u64)
            .unwrap();
        let mut staged = None;
        let mut input = AtTrailer {
            remaining: wire,
            inspect: Some(|| {
                let stage = fs::read_dir(&dir.0)
                    .unwrap()
                    .map(|e| e.unwrap().path())
                    .find(|p| p.is_dir())
                    .unwrap();
                staged = Some(File::open(stage.join("image")).unwrap());
            }),
        };
        let result = storage::with_native_diagnostics(|| {
            storage::import_logical_stream(&mut input, wire.len(), &destination, opts)
        });
        let failure = match result {
            Ok(_) => break,
            Err(failure) => failure,
        };
        assert!(!destination.exists());
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
        if let Some(mut image) = staged {
            let mut prefix = [0; 3 * storage::REGION];
            if image.read_exact(&mut prefix).is_ok()
                && prefix[..storage::REGION] == header
                && prefix[storage::REGION..].iter().all(|&b| b == 0)
            {
                let diag = failure.native.unwrap();
                assert_eq!(diag.category, NativeIoCategory::DiskFull);
                assert_eq!(diag.operation, NativeIoOperation::Write);
                assert_eq!(failure.error, weekend_db::Error::Io);
                println!(
                    "verified full disk after header and before root slots with {blocks} blocks released"
                );
                witnessed = true;
                break;
            }
        }
    }
    assert!(
        witnessed,
        "expected ENOSPC after the header and before either root slot"
    );
    drop(ballast);
    fs::remove_file(dir.0.join("ballast")).unwrap();
    storage::import_logical_stream(wire, wire.len(), &destination, opts).unwrap();
    let mut out = Vec::new();
    storage::export_logical_stream(&destination, &mut out, opts).unwrap();
    assert_eq!(out, wire);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires strace with getrandom fault injection"]
fn import_propagates_entropy_failure_before_creating_a_stage() {
    const TEST: &str = "import_propagates_entropy_failure_before_creating_a_stage";
    const CHILD: &str = "WDB_TEST_ENTROPY_CHILD_DIRECTORY";
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    if let Some(dir) = std::env::var_os(CHILD) {
        let mut input = io::Cursor::new(wire);
        let failure = storage::with_native_diagnostics(|| {
            storage::import_logical_stream(
                &mut input,
                wire.len(),
                Path::new(&dir).join("image"),
                options(),
            )
        })
        .unwrap_err();
        let native = failure.native.unwrap();
        assert_eq!(native.operation, storage::NativeIoOperation::Random);
        assert_eq!(native.raw_os_error, Some(5)); // Linux EIO
        assert_eq!(input.position(), 32);
        assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
        assert_eq!(failure.error, weekend_db::Error::Io);
        return;
    }

    let trial = Trial::new("entropy-refusal");
    let parent = trial.0.join("restore");
    fs::create_dir(&parent).unwrap();
    let trace = trial.0.join("getrandom.log");
    let output = Command::new(std::env::var_os("WDB_STRACE").unwrap_or_else(|| "strace".into()))
        .args([
            "-f",
            "-qq",
            "-e",
            "trace=getrandom",
            "-e",
            "inject=getrandom:error=EIO",
            "-o",
        ])
        .arg(&trace)
        .arg(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", TEST])
        .env(CHILD, &parent)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "traced child {}: stdout {:?}, stderr {:?}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let child_stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        child_stdout
            .lines()
            .any(|line| line == format!("test {TEST} ... ok"))
    );
    assert!(
        fs::read_to_string(trace)
            .unwrap()
            .lines()
            .any(|line| line.contains("getrandom(")
                && line.contains("EIO")
                && line.contains("INJECTED"))
    );
    let destination = parent.join("image");
    storage::import_logical_stream(wire, wire.len(), &destination, options()).unwrap();
    let mut out = Vec::new();
    storage::export_logical_stream(&destination, &mut out, options()).unwrap();
    assert_eq!(out, wire);
}

fn invoke_admin(
    command: &str,
    source: &Path,
    destination: &Path,
    extra: &[&str],
) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_weekend-admin"))
        .arg(command)
        .arg(source)
        .arg(destination)
        .args(extra)
        .output()
        .unwrap()
}

fn reject_admin(result: std::process::Output, error: weekend_db::Error) {
    assert_eq!(result.status.code(), Some(1));
    let text = String::from_utf8(result.stderr).unwrap();
    assert_eq!(
        text.lines().next().unwrap().split(" (").next().unwrap(),
        error.to_string(),
        "{text}"
    );
}

#[test]
fn admin_profiles_gate_each_logical_command_before_reporting_success() {
    use weekend_db::Error;
    let dir = Trial::new("admin-logical-profile");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    let input = dir.0.join("input");
    fs::write(&input, wire).unwrap();

    for (import, export) in [("import", "export"), ("import-stream", "export-stream")] {
        let db = dir.0.join(import);
        let output = dir.0.join(export);
        for (command, source, destination) in [(import, &input, &db), (export, &db, &output)] {
            let run = |profile: &str| {
                Command::new(env!("CARGO_BIN_EXE_weekend-admin"))
                    .args(["--db-limits", profile, command])
                    .arg(source)
                    .arg(destination)
                    .output()
                    .unwrap()
            };
            let invalid = run("max_depth=65");
            assert!(invalid.stdout.is_empty());
            reject_admin(invalid, Error::Invalid);
            assert!(!destination.try_exists().unwrap());

            let limited = run("max_entries=0");
            assert!(limited.stdout.is_empty());
            reject_admin(limited, Error::Limit);
            if command == "export-stream" {
                // Streaming opens the output before checking the source.
                assert_eq!(fs::metadata(destination).unwrap().len(), 0);
                fs::remove_file(destination).unwrap();
            } else {
                assert!(!destination.try_exists().unwrap());
            }

            let retry = invoke_admin(command, source, destination, &[]);
            assert!(retry.status.success(), "{command}: {retry:?}");
        }
        assert_eq!(fs::read(output).unwrap(), wire);
    }
}

#[test]
fn admin_stream_commands_preserve_error_statuses_and_round_trip_the_fixture() {
    let dir = Trial::new("admin-stream-commands");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    let input = dir.0.join("input");
    let db = dir.0.join("database");
    let output = dir.0.join("output");
    reject_admin(
        invoke_admin("unknown-stream", &input, &db, &[]),
        weekend_db::Error::Invalid,
    );
    reject_admin(
        invoke_admin("import-stream", &input, &db, &["unexpected"]),
        weekend_db::Error::Invalid,
    );
    reject_admin(
        invoke_admin("import-stream", &input, &db, &[]),
        weekend_db::Error::Io,
    );
    assert!(!db.exists());
    fs::write(&input, [0; 80]).unwrap();
    reject_admin(
        invoke_admin("import-stream", &input, &db, &[]),
        weekend_db::Error::UnsupportedFormat,
    );
    assert!(!db.exists());

    fs::write(&input, wire).unwrap();
    let imported = invoke_admin("import-stream", &input, &db, &[]);
    assert!(
        imported.status.success(),
        "{:?}",
        String::from_utf8_lossy(&imported.stderr)
    );
    let exported = invoke_admin("export-stream", &db, &output, &[]);
    assert!(
        exported.status.success(),
        "{:?}",
        String::from_utf8_lossy(&exported.stderr)
    );
    assert_eq!(fs::read(&output).unwrap(), wire);
    reject_admin(
        invoke_admin("export-stream", &db, &output, &[]),
        weekend_db::Error::Io,
    );
    assert_eq!(fs::read(&output).unwrap(), wire);
    let missing = dir.0.join("missing");
    reject_admin(
        invoke_admin("export-stream", &missing, &dir.0.join("new-export"), &[]),
        weekend_db::Error::NotFound,
    );
}

#[test]
fn bounded_admin_import_and_export_preserve_the_fixture_and_refuse_overwrites() {
    use weekend_db::Error;
    let trial = Trial::new("admin-bounded");
    let input = trial.0.join("input");
    let db = trial.0.join("db");
    let output = trial.0.join("output");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();

    reject_admin(invoke_admin("import", &input, &db, &[]), Error::Io);
    reject_admin(
        invoke_admin("import", &input, &db, &["bad"]),
        Error::Invalid,
    );
    reject_admin(
        invoke_admin("export", &db, &output, &["bad"]),
        Error::Invalid,
    );
    reject_admin(invoke_admin("export", &db, &output, &[]), Error::NotFound);
    assert!(!output.exists());
    fs::write(&input, [0; 80]).unwrap();
    reject_admin(
        invoke_admin("import", &input, &db, &[]),
        Error::UnsupportedFormat,
    );
    assert!(!db.exists());

    fs::write(&input, wire).unwrap();
    let imported = invoke_admin("import", &input, &db, &[]);
    assert!(imported.status.success(), "{imported:?}");
    let exported = invoke_admin("export", &db, &output, &[]);
    assert!(exported.status.success(), "{exported:?}");
    assert_eq!(fs::read(&output).unwrap(), wire);
    let before = fs::read(&db).unwrap();
    reject_admin(
        invoke_admin("import", &input, &db, &[]),
        Error::AlreadyExists,
    );
    reject_admin(
        invoke_admin("export", &db, &output, &[]),
        Error::AlreadyExists,
    );
    assert_eq!(fs::read(&db).unwrap(), before);
    assert_eq!(fs::read(&output).unwrap(), wire);
}

#[cfg(unix)]
#[test]
fn bounded_admin_import_propagates_a_read_failure_after_open() {
    let trial = Trial::new("admin-unreadable");
    let dest = trial.0.join("db");
    let mut directory = File::open(&trial.0).unwrap();
    assert!(directory.read(&mut [0]).is_err());
    reject_admin(
        invoke_admin("import", &trial.0, &dest, &[]),
        weekend_db::Error::Io,
    );
    assert!(!dest.exists());
}

#[test]
fn admin_maintenance_copies_reopen_with_current_and_retained_fixture_values() {
    use weekend_db::Error;
    let trial = Trial::new("admin-copies");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    let input = trial.0.join("input");
    let db = trial.0.join("db");
    fs::write(&input, wire).unwrap();
    assert!(invoke_admin("import", &input, &db, &[]).status.success());
    let one_path = |cmd: &str, path: &Path| {
        Command::new(env!("CARGO_BIN_EXE_weekend-admin"))
            .arg(cmd)
            .arg(path)
            .output()
            .unwrap()
    };
    let reports = |path: &Path| {
        let output = one_path("check", path);
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let missing = trial.0.join("missing");
    reject_admin(one_path("check", &missing), Error::NotFound);
    let empty = trial.0.join("empty");
    drop(Database::create_file(&empty, Limits::default()).unwrap());
    assert!(
        !reports(&empty)
            .lines()
            .any(|line| line.starts_with("retained "))
    );
    let check = reports(&db);
    assert!(
        check
            .lines()
            .any(|line| line.starts_with("retained 1 revision ")),
        "{check}"
    );

    reject_admin(invoke_admin("copy", &db, &missing, &[]), Error::Invalid);
    let backup = trial.0.join("backup");
    for (command, extra) in [
        ("backup", &[][..]),
        ("restore", &[][..]),
        ("salvage", &[][..]),
        ("migrate-to", &["v3"][..]),
    ] {
        let dest = trial.0.join(command);
        let source = if command == "restore" { &backup } else { &db };
        reject_admin(
            invoke_admin(command, &missing, &dest, extra),
            Error::NotFound,
        );
        assert!(!dest.exists());
        let copy = invoke_admin(command, source, &dest, extra);
        assert!(copy.status.success(), "{command}: {copy:?}");
        let report = reports(&dest);
        if command == "migrate-to" {
            assert!(report.starts_with("format 3 "), "{report}");
        }
        let exported = trial.0.join(format!("{command}-wire"));
        assert!(
            invoke_admin("export", &dest, &exported, &[])
                .status
                .success()
        );
        assert_eq!(fs::read(exported).unwrap(), wire, "{command}");
        let before = fs::read(&dest).unwrap();
        reject_admin(
            invoke_admin(command, source, &dest, extra),
            Error::AlreadyExists,
        );
        assert_eq!(fs::read(&dest).unwrap(), before, "{command}");
    }
    reject_admin(
        invoke_admin("migrate-to", &db, &missing, &["bad"]),
        Error::Invalid,
    );
    assert!(!missing.exists());
    let migrate = |path: &Path, format: &str| {
        Command::new(env!("CARGO_BIN_EXE_weekend-admin"))
            .arg("migrate")
            .arg(path)
            .arg(format)
            .output()
            .unwrap()
    };
    reject_admin(migrate(&db, "bad"), Error::Invalid);
    #[cfg(unix)]
    {
        reject_admin(migrate(&missing, "v3"), Error::NotFound);
        let migrated = migrate(&db, "v3");
        assert!(migrated.status.success(), "{migrated:?}");
        assert!(reports(&db).starts_with("format 3 "));
        let wire_after = trial.0.join("in-place-wire");
        assert!(
            invoke_admin("export", &db, &wire_after, &[])
                .status
                .success()
        );
        assert_eq!(fs::read(wire_after).unwrap(), wire);
    }
    #[cfg(windows)]
    reject_admin(migrate(&db, "v3"), Error::UnsupportedPlatform);
}

#[cfg(unix)]
#[test]
fn bounded_admin_export_propagates_the_destination_write_failure() {
    let trial = Trial::new("admin-export-write");
    let input = trial.0.join("input");
    let db = trial.0.join("db");
    let refused = trial.0.join("refused");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    fs::write(&input, wire).unwrap();
    assert!(invoke_admin("import", &input, &db, &[]).status.success());

    // Restrict only the child. Ignoring SIGXFSZ makes the write return EFBIG.
    let failed = Command::new("sh")
        .args(["-c", "trap '' XFSZ && ulimit -f 0 && exec \"$@\"", "sh"])
        .arg(env!("CARGO_BIN_EXE_weekend-admin"))
        .arg("export")
        .arg(&db)
        .arg(&refused)
        .output()
        .unwrap();
    reject_admin(failed, weekend_db::Error::Io);
    assert_eq!(fs::metadata(&refused).unwrap().len(), 0);

    let retry = trial.0.join("retry");
    assert!(invoke_admin("export", &db, &retry, &[]).status.success());
    assert_eq!(fs::read(retry).unwrap(), wire);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires strace syscall injection and file descriptor decoding"]
fn admin_stream_reports_input_metadata_and_output_sync_errors() {
    let trial = Trial::new("admin-syscalls");
    let input = trial.0.join("input");
    let db = trial.0.join("database");
    let output = trial.0.join("output");
    let trace = trial.0.join("trace");
    let wire = include_bytes!("fixtures/logical-v1.bin").as_slice();
    fs::write(&input, wire).unwrap();

    for (cmd, source, destination, target, calls) in [
        ("import-stream", &input, &db, &input, "%%stat"),
        ("export-stream", &db, &output, &output, "fsync"),
    ] {
        let traced = |injection: Option<String>| {
            let mut runner =
                Command::new(std::env::var_os("WDB_STRACE").unwrap_or_else(|| "strace".into()));
            runner.args(["-qq", "-yy", "-e", &format!("trace={calls}")]);
            if let Some(rule) = injection {
                runner.args(["-e", &rule]);
            }
            runner
                .arg("-o")
                .arg(&trace)
                .arg(env!("CARGO_BIN_EXE_weekend-admin"))
                .arg(cmd)
                .arg(source)
                .arg(destination)
                .output()
                .unwrap()
        };
        let normal = traced(None);
        assert!(normal.status.success(), "{normal:?}");
        let fd = format!("<{}>", target.canonicalize().unwrap().display());
        let baseline = fs::read_to_string(&trace).unwrap();
        let mut matching = baseline.lines().filter(|line| line.contains(&fd));
        let event = matching.next().expect("native call on the requested file");
        assert!(matching.next().is_none(), "{baseline}");
        assert!(event.ends_with("= 0"), "{event}");
        let (syscall, _) = event.split_once('(').unwrap();
        let ordinal = baseline
            .lines()
            .take_while(|line| *line != event)
            .filter(|line| {
                line.split_once('(')
                    .is_some_and(|(name, _)| name == syscall)
            })
            .count()
            + 1;
        fs::remove_file(destination).unwrap();
        let failed = traced(Some(format!("inject={syscall}:error=EIO:when={ordinal}")));
        let observed = fs::read_to_string(&trace).unwrap();
        assert!(
            observed
                .lines()
                .any(|line| line.starts_with(&format!("{syscall}("))
                    && line.contains(&fd)
                    && line.contains("EIO")
                    && line.contains("INJECTED")),
            "{observed}"
        );
        println!("{cmd}: {syscall} call {ordinal} on {fd} returned injected EIO");
        assert!(failed.stdout.is_empty());
        reject_admin(failed, weekend_db::Error::Io);
        if cmd == "import-stream" {
            assert!(!destination.exists());
        } else {
            // The final flush failed after all bytes reached the output file.
            assert_eq!(fs::read(destination).unwrap(), wire);
            fs::remove_file(destination).unwrap();
        }
        let retry = invoke_admin(cmd, source, destination, &[]);
        assert!(retry.status.success(), "{retry:?}");
    }
    assert_eq!(fs::read(output).unwrap(), wire);
}

#[test]
fn one_operator_profile_covers_import_and_offline_maintenance() {
    let dir = Trial::new("operator-profile");
    seed(&dir.0.join("src"), 2 << 20);
    let run = |profile: bool, args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_weekend-admin"));
        if profile {
            cmd.args([
                "--db-limits",
                "max_bytes=2097152,max_live_bytes=67108864,max_collection_keys=4097",
            ]);
        }
        cmd.current_dir(&dir.0).args(args).output().unwrap()
    };
    for args in [
        &["export-stream", "src", "wire"][..],
        &["import-stream", "wire", "db"],
        &["check", "db"],
        &["backup", "db", "backup"],
        &["restore", "backup", "restored"],
        #[cfg(unix)]
        &["compact", "restored"],
        &["salvage", "restored", "salvaged"],
    ] {
        let output = run(true, args);
        assert!(
            output.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(!run(false, &["check", "db"]).status.success());
    for f in ["db", "backup", "restored", "salvaged"] {
        verify(&dir.0.join(f), 2 << 20);
    }
}

#[test]
fn salvage_streams_a_retained_blob_at_the_legacy_object_ceiling() {
    let dir = Trial::new("extended-salvage");
    let src = dir.0.join("src");
    let dst = dir.0.join("dst");
    let limits = Limits {
        max_live_bytes: 2 << 20,
        ..options().limits
    };
    let db = Database::create_file_with_options(
        &src,
        DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB256),
    )
    .unwrap();
    let c = db.create_collection().unwrap();
    db.put_blob(c, b"b", 64 << 20, io::repeat(23)).unwrap();
    let id = db.retain_snapshot(&db.snapshot()).unwrap();
    db.put_blob(c, b"b", 1, io::repeat(9)).unwrap();
    drop(db);
    let result = storage::salvage_file(&src, &dst, limits).unwrap();
    assert_eq!(result.revision, 4);
    let db = ReadOnlyDatabase::open_file(dst, limits.into()).unwrap();
    let c = db.collection_id(1);
    for (s, n, byte) in [
        (db.snapshot(), 1, 9),
        (db.retained_snapshot(id).unwrap(), 64 << 20, 23),
    ] {
        let mut sink = Matches(byte, 0);
        assert_eq!(s.copy_blob(c, b"b", &mut sink).unwrap(), Some(n));
        assert_eq!(sink.1, n as usize);
    }
}

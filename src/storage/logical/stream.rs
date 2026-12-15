//! Incremental logical-format-1 I/O. Only complete, verified imports are installed.
use super::*;
use crate::storage::{APPEND_START, FileStore, codec::paging::Source};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug)]
pub struct LogicalStreamStats {
    pub bytes: usize,
    pub nodes: usize,
    pub peak_engine_bytes: usize,
}

struct Sink<W> {
    out: W,
    bytes: usize,
    crc: u64,
}
impl<W: Write> Output for Sink<W> {
    fn append(&mut self, _: &Memory, limit: usize, buf: &[u8]) -> Result<()> {
        let next = self
            .bytes
            .checked_add(buf.len())
            .filter(|n| *n <= limit)
            .ok_or(Error::Limit)?;
        self.out.write_all(buf).map_err(|_| Error::Io)?;
        self.crc = codec::update_crc(self.crc, buf);
        self.bytes = next;
        Ok(())
    }
}
/// Write canonical logical-format-1 bytes. Discard partial output on error.
/// The restore format and its physical capacity are checked during import.
pub fn export_logical_stream(
    path: impl AsRef<Path>,
    out: impl Write,
    options: LogicalOptions,
) -> Result<LogicalStreamStats> {
    let mem = Memory::new(options.limits)?;
    let src = Source::acquire(FileStore::open_read_only(path)?, &mem)?;
    let recovered = codec::recover_read_only(src, &mem, false)?;
    let mut w = Writer {
        bytes: Sink {
            out,
            bytes: 0,
            crc: 0,
        },
        mem: &mem,
        options,
        nodes: 0,
    };
    write_image(&mut w, &recovered)?;
    w.int(w.bytes.crc)?;
    w.bytes.out.flush().map_err(|_| Error::Io)?;
    Ok(LogicalStreamStats {
        bytes: w.bytes.bytes,
        nodes: w.nodes,
        peak_engine_bytes: mem.public_usage().peak_bytes,
    })
}

struct Payload<R> {
    input: R,
    left: usize,
    crc: u64,
}
impl<R: Read> Read for Payload<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.left.min(buf.len());
        let read = self.input.read(&mut buf[..n])?;
        if read > n {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        self.left -= read;
        self.crc = codec::update_crc(self.crc, &buf[..read]);
        Ok(read)
    }
}
impl<R: Read> Input for Payload<R> {
    fn remaining(&self) -> usize {
        self.left
    }
}

struct Staging(PathBuf);
impl Staging {
    fn new(parent: &Path) -> Result<Self> {
        let id = u128::from_le_bytes(crate::storage::file_identity()?);
        let dir = parent.join(format!(".wdb-import-{id:032x}"));
        let builder = &mut fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&dir).map_err(|_| Error::Io)?;
        Ok(Self(dir))
    }
}
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0.join("image"));
        let _ = fs::remove_dir(&self.0);
    }
}
#[cfg(unix)]
fn publish(source: &Path, destination: &Path, _parent: &Path) -> Result<()> {
    crate::storage::file::install_new(source, destination).map_err(|e| match e {
        // Keep the streaming importer’s public error contract.
        Error::AlreadyExists | Error::NotFound => Error::Io,
        other => other,
    })
}
#[cfg(windows)]
fn publish(source: &Path, destination: &Path, _: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(old: *const u16, new: *const u16, flags: u32) -> i32;
    }
    // Absolute verbatim paths support long paths. Canonicalize the existing
    // parent only: the destination leaf must be new.
    let source = fs::canonicalize(source).map_err(|_| Error::Io)?;
    let destination = source
        .parent()
        .and_then(Path::parent)
        .ok_or(Error::Invalid)?
        .join(destination.file_name().ok_or(Error::Invalid)?);
    let wide = |p: &Path| -> Result<Vec<u16>> {
        let mut s: Vec<_> = p.as_os_str().encode_wide().collect();
        if s.contains(&0) {
            return Err(Error::Invalid);
        }
        s.push(0);
        Ok(s)
    };
    let old = wide(&source)?;
    let new = wide(&destination)?;
    // MOVEFILE_WRITE_THROUGH, same volume, without REPLACE_EXISTING.
    if unsafe { MoveFileExW(old.as_ptr(), new.as_ptr(), 8) } == 0 {
        return Err(Error::Io);
    }
    Ok(())
}

/// Restore an exactly sized logical-format-1 stream to a new file. Extended
/// format stages sorted pages and external BLOBs as they arrive. A process
/// exit before publication can leave a private sibling staging directory.
pub fn import_logical_stream(
    mut input: impl Read,
    length: usize,
    destination: impl AsRef<Path>,
    options: LogicalOptions,
) -> Result<LogicalStreamStats> {
    if length > options.max_stream_bytes {
        return Err(Error::Limit);
    }
    if length < 80 {
        return Err(Error::Corrupt);
    }
    let mem = Memory::new(options.limits)?;
    let mut r = Reader {
        bytes: Payload {
            input: &mut input,
            left: length - 8,
            crc: 0,
        },
        mem: &mem,
        options,
        nodes: 0,
    };
    if &r.word::<8>()? != MAGIC || r.int()? != VERSION {
        return Err(Error::UnsupportedFormat);
    }
    let identity = r.word()?;
    let destination = destination.as_ref();
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        crate::storage::windows_path::validate_path(destination.as_os_str().encode_wide())?;
        crate::storage::windows_path::validate_leaf(
            destination.file_name().ok_or(Error::Invalid)?.encode_wide(),
        )?;
    }
    let temp = Staging::new(parent)?;
    let path = temp.0.join("image");
    let mut stage = if options.restore_format.extended() {
        let source =
            Source::acquire(FileStore::create(&path)?, &mem)?.with_format(options.restore_format);
        Some(codec::packed::LogicalStage {
            source,
            identity,
            end: APPEND_START as u64,
        })
    } else {
        None
    };
    let image = parse(&mut r, identity, stage.as_mut())?;
    if r.bytes.left != 0 {
        return Err(Error::Corrupt);
    }
    let crc = r.bytes.crc;
    let nodes = r.nodes;
    let mut trailer = [0; 8];
    input.read_exact(&mut trailer).map_err(|e| {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            Error::Corrupt
        } else {
            Error::Io
        }
    })?;
    if crc != u64::from_le_bytes(trailer)
        || input.take(1).read(&mut [0]).map_err(|_| Error::Io)? != 0
    {
        return Err(Error::Corrupt);
    }
    if let Some(stage) = stage {
        let source = stage.source;
        let mut storage = Storage::locked(source.clone(), &mem)?;
        storage.identity = identity;
        storage.packed = Some(source.clone());
        let candidate = codec::encode_with_append(
            &mem,
            &image.head,
            image.next,
            identity,
            stage.end,
            None,
            None,
            &image.retention,
            codec::AppendBytes::FreshFile(codec::FreshAppend::direct(source.clone(), stage.end)),
            Some(source),
        )?;
        Storage::finish_creation(
            &mut storage,
            identity,
            options.restore_format,
            candidate,
            &image.head,
        )?;
        drop(image);
        storage.release_serialization_caches();
        storage.verify(&mem)?;
    } else {
        install(
            image,
            FileStore::create(&path)?,
            &mem,
            options.restore_format,
        )?;
    }
    publish(&path, destination, parent)?;
    Ok(LogicalStreamStats {
        bytes: length,
        nodes,
        peak_engine_bytes: mem.public_usage().peak_bytes,
    })
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use std::io;

    #[test]
    fn payload_preserves_remaining_bytes_and_crc_across_reader_failures() {
        struct Script(usize);
        impl Read for Script {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.0 += 1;
                match self.0 {
                    1 => {
                        assert_eq!(buf.len(), 3);
                        buf[0] = b'a';
                        Ok(1)
                    }
                    2 => Err(io::ErrorKind::BrokenPipe.into()),
                    3 => Ok(buf.len() + 1),
                    4 => {
                        buf.copy_from_slice(b"bc");
                        Ok(2)
                    }
                    _ => {
                        assert!(buf.is_empty());
                        Ok(0)
                    }
                }
            }
        }
        let mut payload = Payload {
            input: Script(0),
            left: 3,
            crc: 0,
        };
        let mut buf = [0; 8];
        assert_eq!(payload.read(&mut buf).unwrap(), 1);
        for expected in [io::ErrorKind::BrokenPipe, io::ErrorKind::InvalidData] {
            assert_eq!(payload.read(&mut buf).unwrap_err().kind(), expected);
            assert_eq!((payload.remaining(), payload.crc), (2, codec::crc(b"a")));
        }
        assert_eq!(payload.read(&mut buf).unwrap(), 2);
        assert_eq!(payload.read(&mut buf).unwrap(), 0);
        assert_eq!((payload.remaining(), payload.crc), (0, codec::crc(b"abc")));
    }

    #[test]
    fn sink_checks_encoded_length_before_writing_or_advancing_crc() {
        let mem = Memory::new(Limits::default()).unwrap();
        let mut sink = Sink {
            out: Vec::new(),
            bytes: 0,
            crc: 0,
        };
        sink.append(&mem, 2, b"ab").unwrap();
        assert_eq!(sink.append(&mem, 2, b"c"), Err(Error::Limit));
        assert_eq!(sink.bytes, 2);
        // Model a stream that has already emitted usize::MAX bytes.
        sink.bytes = usize::MAX;
        assert_eq!(sink.append(&mem, usize::MAX, b"c"), Err(Error::Limit));
        assert_eq!(sink.bytes, usize::MAX);
        assert_eq!(sink.crc, codec::crc(b"ab"));
        assert_eq!(sink.out, b"ab");
    }

    #[test]
    fn short_stream_rejects_before_reading_the_header() {
        for length in [0, 79, 80] {
            let bytes = [0; 80];
            let mut input = &bytes[..];
            let result = import_logical_stream(&mut input, length, ".", LogicalOptions::default());
            if length < 80 {
                assert_eq!(result.err(), Some(Error::Corrupt));
                assert_eq!(input.len(), bytes.len());
            } else {
                assert_eq!(result.err(), Some(Error::UnsupportedFormat));
                assert_eq!(input.len(), bytes.len() - 8);
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn unix_publication_has_one_name_before_staging_cleanup() {
        use std::os::unix::fs::MetadataExt;
        let trial = Staging::new(&std::env::temp_dir()).unwrap();
        let staging = Staging::new(&trial.0).unwrap();
        let dest = trial.0.join("image");
        let source = staging.0.join("image");
        fs::write(&source, b"one").unwrap();
        fs::write(&dest, b"two").unwrap();
        assert_eq!(publish(&source, &dest, &trial.0), Err(Error::Io));
        assert_eq!(fs::read(&dest).unwrap(), b"two");
        fs::remove_file(&dest).unwrap();
        publish(&source, &dest, &trial.0).unwrap();
        assert!(!source.exists());
        assert_eq!(fs::metadata(&dest).unwrap().nlink(), 1);
        assert_eq!(fs::read(&dest).unwrap(), b"one");
    }

    #[cfg(windows)]
    #[test]
    fn windows_publication_requires_an_existing_source_and_a_new_destination() {
        let trial = Staging::new(&std::env::temp_dir()).unwrap();
        let staging = Staging::new(&trial.0).unwrap();
        let destination = trial.0.join("image");
        let source = staging.0.join("image");
        assert_eq!(publish(&source, &destination, &trial.0), Err(Error::Io));
        assert!(!destination.exists());

        fs::write(&source, b"staged contents").unwrap();
        fs::write(&destination, b"existing contents").unwrap();
        assert_eq!(publish(&source, &destination, &trial.0), Err(Error::Io));
        assert_eq!(fs::read(&source).unwrap(), b"staged contents");
        assert_eq!(fs::read(&destination).unwrap(), b"existing contents");
        fs::remove_file(&destination).unwrap();
        publish(&source, &destination, &trial.0).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"staged contents");
        assert!(!source.exists());
    }

    #[cfg(windows)]
    #[test]
    fn windows_publication_rejects_a_source_without_a_staging_parent() {
        let trial = Staging::new(&std::env::temp_dir()).unwrap();
        let canonical = fs::canonicalize(&trial.0).unwrap();
        let root = canonical.ancestors().last().unwrap();
        assert!(fs::canonicalize(root).unwrap().parent().is_none());
        // The source is an existing volume root. An empty destination also
        // keeps this boundary fixture from naming a movable destination.
        assert_eq!(publish(root, Path::new(""), &trial.0), Err(Error::Invalid));
    }
}

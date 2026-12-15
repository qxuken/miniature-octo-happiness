#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[path = "../apps/support/db_limits.rs"]
mod db_limits;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn logical_options(
    args: &[std::ffi::OsString],
) -> weekend_db::Result<weekend_db::storage::LogicalOptions> {
    use weekend_db::{
        Error,
        storage::{FileCapacity, FileFormat, LogicalOptions},
    };
    let parse = |arg: &std::ffi::OsString| {
        arg.to_str()
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or(Error::Invalid)
    };
    match args {
        [] => Ok(LogicalOptions::default()),
        [b, bytes, n, nodes] if b == "--max-logical-bytes" && n == "--max-logical-nodes" => {
            Ok(LogicalOptions {
                max_stream_bytes: parse(bytes)?,
                max_nodes: parse(nodes)?,
                restore_format: FileFormat::Extended(FileCapacity::Unbounded),
                ..LogicalOptions::default()
            })
        }
        _ => Err(Error::Invalid),
    }
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn migration_limits() -> weekend_db::Limits {
    weekend_db::Limits {
        max_entries: 1_000_000,
        max_collection_keys: 1_000_000,
        max_live_bytes: 64 << 20,
        ..weekend_db::Limits::default()
    }
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn target_format(s: &std::ffi::OsStr) -> weekend_db::Result<weekend_db::storage::FileFormat> {
    use weekend_db::storage::{FileCapacity, FileFormat};
    Ok(match s.to_str() {
        Some("v3") => FileFormat::Packed,
        Some("64MiB") => FileFormat::Extended(FileCapacity::MiB64),
        Some("256MiB") => FileFormat::Extended(FileCapacity::MiB256),
        Some("1GiB") => FileFormat::Extended(FileCapacity::GiB1),
        Some("unbounded") => FileFormat::Extended(FileCapacity::Unbounded),
        _ => return Err(weekend_db::Error::Invalid),
    })
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn export_bytes(
    file: &mut impl weekend_db::storage::ByteStore,
    bytes: &[u8],
) -> weekend_db::Result<()> {
    file.lock()?;
    let mut offset = 0;
    while offset < bytes.len() {
        let written = file.write(offset as u64, &bytes[offset..])?;
        if written == 0 || written > bytes.len() - offset {
            return Err(weekend_db::Error::Io);
        }
        offset += written;
    }
    file.sync()?;
    file.unlock();
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn run(args: &[std::ffi::OsString]) -> weekend_db::Result<()> {
    use std::io::Read;
    use weekend_db::storage;
    let (profile, args) = db_limits::parse(args)?;
    let limits = profile.unwrap_or_default();
    match args {
        [command, path, target] if command == "migrate" => {
            let format = target_format(target)?;
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            {
                let stats =
                    storage::migrate_file(path, format, profile.unwrap_or_else(migration_limits))?;
                println!(
                    "migrated {} bytes to {} bytes",
                    stats.before_bytes, stats.after_bytes
                );
                Ok(())
            }
            #[cfg(windows)]
            {
                let _ = (path, format);
                Err(weekend_db::Error::UnsupportedPlatform)
            }
        }
        [command, source, destination, target] if command == "migrate-to" => {
            let stats = storage::migrate_file_to(
                source,
                destination,
                target_format(target)?,
                profile.unwrap_or_else(migration_limits),
            )?;
            println!("verified migrated copy {} bytes", stats.after_bytes);
            Ok(())
        }
        [command, source, destination] if command == "salvage" => {
            let report = storage::salvage_file(source, destination, limits)?;
            println!(
                "salvaged revision {} data {} retained {} from slot {}",
                report.revision, report.data_revision, report.retained_roots, report.selected_slot
            );
            println!("verified slots {:?}", report.verified_slot_revisions);
            println!("witnesses ignored, acknowledged data loss possible");
            Ok(())
        }
        [command, path] if command == "check" => {
            let info = storage::inspect_file(path, limits)?;
            println!(
                "format {} revision {} data {} witnessed {}",
                info.format_version, info.revision, info.data_revision, info.witnessed
            );
            println!("identity {:02x?}", info.identity);
            println!(
                "physical bytes {} committed bytes {}",
                info.physical_bytes, info.committed_bytes
            );
            for root in info.retained {
                println!(
                    "retained {} revision {} data {}",
                    root.id, root.revision, root.data_revision
                );
            }
            Ok(())
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        [command, path] if command == "compact" => {
            let stats = weekend_db::Database::compact_file(path, limits)?;
            println!(
                "compacted {} bytes to {} bytes",
                stats.before_bytes, stats.after_bytes
            );
            Ok(())
        }
        #[cfg(windows)]
        [command, _] if command == "compact" => Err(weekend_db::Error::UnsupportedPlatform),
        [command, source, destination] if command == "backup" || command == "restore" => {
            let stats = if command == "backup" {
                storage::backup_file(source, destination, limits)?
            } else {
                storage::restore_file(source, destination, limits)?
            };
            println!(
                "verified copy {} bytes from {} bytes",
                stats.after_bytes, stats.before_bytes
            );
            Ok(())
        }
        [command, source, destination, args @ ..]
            if command == "export-stream" || command == "import-stream" =>
        {
            let mut options = logical_options(args)?;
            options.restore_format =
                storage::FileFormat::Extended(storage::FileCapacity::Unbounded);
            options.limits.max_live_bytes = 64 << 20;
            options.limits.max_bytes = options.max_stream_bytes;
            options.limits.max_value_bytes = options.max_stream_bytes;
            options.limits.max_entries = 1_000_000;
            options.limits.max_collection_keys = 1_000_000;
            if let Some(limits) = profile {
                options.limits = limits;
            }
            let stats = if command == "export-stream" {
                let file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(destination)
                    .map_err(|_| weekend_db::Error::Io)?;
                let stats = storage::export_logical_stream(
                    source,
                    std::io::BufWriter::new(&file),
                    options,
                )?;
                file.sync_all().map_err(|_| weekend_db::Error::Io)?;
                stats
            } else {
                let file = std::fs::File::open(source).map_err(|_| weekend_db::Error::Io)?;
                let length =
                    usize::try_from(file.metadata().map_err(|_| weekend_db::Error::Io)?.len())
                        .map_err(|_| weekend_db::Error::Limit)?;
                storage::import_logical_stream(
                    std::io::BufReader::new(file),
                    length,
                    destination,
                    options,
                )?
            };
            println!(
                "logical format 1: {} bytes, {} nodes, {} peak engine bytes",
                stats.bytes, stats.nodes, stats.peak_engine_bytes
            );
            Ok(())
        }
        [command, source, destination, args @ ..] if command == "export" => {
            let mut options = logical_options(args)?;
            if let Some(limits) = profile {
                options.limits = limits;
            }
            let bytes = storage::export_logical_file_with_options(source, options)?;
            let mut file = storage::FileStore::create(destination)?;
            export_bytes(&mut file, &bytes)?;
            println!("exported logical format 1");
            Ok(())
        }
        [command, source, destination, args @ ..] if command == "import" => {
            let mut options = logical_options(args)?;
            if let Some(limits) = profile {
                options.limits = limits;
            }
            let file = std::fs::File::open(source).map_err(|_| weekend_db::Error::Io)?;
            let mut bytes = Vec::new();
            file.take((options.max_stream_bytes as u64).saturating_add(1))
                .read_to_end(&mut bytes)
                .map_err(|_| weekend_db::Error::Io)?;
            storage::import_logical_file_with_options(&bytes, destination, options)?;
            println!("imported and verified logical format 1");
            Ok(())
        }
        _ => Err(weekend_db::Error::Invalid),
    }
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux", windows)))]
mod export_decisions {
    use super::export_bytes;
    use std::collections::VecDeque;
    use weekend_db::{Error, Result, storage::ByteStore};

    #[derive(Debug, PartialEq)]
    enum Event {
        Lock,
        Write(u64, Vec<u8>),
        Sync,
        Unlock,
    }
    #[derive(Default)]
    struct Script {
        writes: VecDeque<Result<usize>>,
        lock_error: Option<Error>,
        sync_error: Option<Error>,
        events: Vec<Event>,
    }
    impl ByteStore for Script {
        fn lock(&mut self) -> Result<()> {
            self.events.push(Event::Lock);
            self.lock_error.map_or(Ok(()), Err)
        }
        fn unlock(&mut self) {
            self.events.push(Event::Unlock);
        }
        fn length(&mut self) -> Result<u64> {
            panic!("export must not query length")
        }
        fn read(&mut self, _: u64, _: &mut [u8]) -> Result<usize> {
            panic!("export must not read")
        }
        fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<usize> {
            self.events.push(Event::Write(offset, bytes.to_vec()));
            self.writes.pop_front().expect("unexpected export write")
        }
        fn sync(&mut self) -> Result<()> {
            self.events.push(Event::Sync);
            self.sync_error.map_or(Ok(()), Err)
        }
    }
    #[test]
    fn short_writes_use_exact_suffixes_before_sync_and_unlock() {
        let mut file = Script {
            writes: [Ok(1), Ok(2), Ok(3)].into(),
            ..Default::default()
        };
        assert_eq!(export_bytes(&mut file, b"abcdef"), Ok(()));
        assert_eq!(
            file.events,
            [
                Event::Lock,
                Event::Write(0, b"abcdef".to_vec()),
                Event::Write(1, b"bcdef".to_vec()),
                Event::Write(3, b"def".to_vec()),
                Event::Sync,
                Event::Unlock,
            ]
        );
        assert!(file.writes.is_empty());
    }
    #[test]
    fn zero_and_excess_progress_stop_before_another_write_or_sync() {
        for progress in [0, 7] {
            let mut file = Script {
                writes: [Ok(progress)].into(),
                ..Default::default()
            };
            assert_eq!(export_bytes(&mut file, b"abcdef"), Err(Error::Io));
            assert_eq!(
                file.events,
                [Event::Lock, Event::Write(0, b"abcdef".to_vec())]
            );
        }
    }
    #[test]
    fn empty_export_syncs_without_writing() {
        let mut file = Script::default();
        assert_eq!(export_bytes(&mut file, b""), Ok(()));
        assert_eq!(file.events, [Event::Lock, Event::Sync, Event::Unlock]);
    }
    #[test]
    fn errors_stop_at_the_first_failed_stage() {
        let mut file = Script {
            lock_error: Some(Error::Busy),
            ..Default::default()
        };
        assert_eq!(export_bytes(&mut file, b"abc"), Err(Error::Busy));
        assert_eq!(file.events, [Event::Lock]);

        let mut file = Script {
            writes: [Err(Error::Limit)].into(),
            ..Default::default()
        };
        assert_eq!(export_bytes(&mut file, b"abc"), Err(Error::Limit));
        assert_eq!(file.events, [Event::Lock, Event::Write(0, b"abc".to_vec())]);

        let mut file = Script {
            writes: [Ok(3)].into(),
            sync_error: Some(Error::Io),
            ..Default::default()
        };
        assert_eq!(export_bytes(&mut file, b"abc"), Err(Error::Io));
        assert_eq!(
            file.events,
            [Event::Lock, Event::Write(0, b"abc".to_vec()), Event::Sync]
        );
    }
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    let result = weekend_db::storage::with_storage_diagnostics(|| run(&args));
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    let result: weekend_db::Result<()> = {
        let _ = args;
        Err(weekend_db::Error::UnsupportedPlatform)
    };
    if let Err(error) = result {
        eprintln!("{error}");
        eprintln!(
            "usage: weekend-admin [--db-limits max_bytes=N,max_collection_keys=N,...] migrate FILE TARGET (macOS/Linux) | migrate-to SOURCE NEW_FILE TARGET (v3, 64MiB, 256MiB, 1GiB, unbounded) | check FILE | compact FILE (macOS/Linux) | backup SOURCE NEW_FILE | restore BACKUP NEW_FILE | salvage SOURCE NEW_FILE | export SOURCE NEW_LOGICAL | import LOGICAL NEW_FILE | export-stream SOURCE NEW_LOGICAL | import-stream LOGICAL NEW_FILE [--max-logical-bytes N --max-logical-nodes N]"
        );
        std::process::exit(1);
    }
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux", windows)))]
mod option_tests {
    use super::*;
    use std::ffi::{OsStr, OsString};
    use weekend_db::{
        Error,
        storage::{FileCapacity, FileFormat, LogicalOptions},
    };

    #[test]
    fn logical_limits_require_both_named_flags_and_parse_each_value() {
        let defaults = LogicalOptions::default();
        let empty = logical_options(&[]).unwrap();
        assert_eq!(empty.max_stream_bytes, defaults.max_stream_bytes);
        assert_eq!(empty.max_nodes, defaults.max_nodes);
        assert_eq!(empty.restore_format, defaults.restore_format);

        let args = ["--max-logical-bytes", "4096", "--max-logical-nodes", "17"].map(OsString::from);
        let opts = logical_options(&args).unwrap();
        assert_eq!((opts.max_stream_bytes, opts.max_nodes), (4096, 17));
        assert_eq!(
            opts.restore_format,
            FileFormat::Extended(FileCapacity::Unbounded)
        );
        for (index, bad) in [(0, "--bytes"), (2, "--nodes"), (1, "-1"), (3, "many")] {
            let mut rejected = args.clone();
            rejected[index] = bad.into();
            assert_eq!(
                logical_options(&rejected).err(),
                Some(Error::Invalid),
                "argument {index}"
            );
        }
        assert_eq!(logical_options(&args[..3]).err(), Some(Error::Invalid));
    }

    #[cfg(all(target_os = "linux", target_pointer_width = "32"))]
    #[test]
    fn streaming_import_refuses_a_file_larger_than_usize_before_publication() {
        use std::{fs, os::unix::fs::MetadataExt};
        let dir = std::env::temp_dir().join(format!("wdb-admin-length-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(dir.clone());
        let source = dir.join("logical");
        let destination = dir.join("db");
        let args = [
            OsString::from("import-stream"),
            source.clone().into_os_string(),
            destination.clone().into_os_string(),
        ];
        let length = u64::from(u32::MAX) + 1;
        let file = fs::File::create_new(&source).unwrap();
        file.set_len(length).unwrap();
        let metadata = file.metadata().unwrap();
        assert_eq!(metadata.len(), length);
        assert_eq!(metadata.blocks(), 0);
        println!(
            "usize bits {}: {} logical bytes, {} allocated blocks",
            usize::BITS,
            metadata.len(),
            metadata.blocks()
        );
        drop(file);
        assert_eq!(run(&args), Err(Error::Limit));
        assert!(!destination.exists());
        // A representable input reaches the logical header check.
        fs::write(&source, [0; 80]).unwrap();
        assert_eq!(run(&args), Err(Error::UnsupportedFormat));
        assert!(!destination.exists());
    }

    #[test]
    fn migration_target_selects_the_requested_format_and_capacity() {
        for (name, expected) in [
            ("v3", FileFormat::Packed),
            ("64MiB", FileFormat::Extended(FileCapacity::MiB64)),
            ("256MiB", FileFormat::Extended(FileCapacity::MiB256)),
            ("1GiB", FileFormat::Extended(FileCapacity::GiB1)),
            ("unbounded", FileFormat::Extended(FileCapacity::Unbounded)),
        ] {
            assert_eq!(target_format(OsStr::new(name)), Ok(expected), "{name}");
        }
        assert_eq!(target_format(OsStr::new("1GB")), Err(Error::Invalid));
    }
}

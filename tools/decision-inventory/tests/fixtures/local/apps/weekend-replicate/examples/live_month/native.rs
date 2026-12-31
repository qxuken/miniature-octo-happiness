// The example retains its actual wire protocol and on-disk follower. Replace
// network/credential inputs with a private socket pair and a test enrollment.
#[cfg(all(test, unix))]
mod sim {
    use super::*;
    use std::{
        cell::RefCell, ffi::OsString, os::unix::net::UnixStream, path::PathBuf, time::Duration,
    };
    thread_local! { pub(super) static ARGS:RefCell<Vec<OsString>>= const {RefCell::new(Vec::new())}; }
    thread_local! { pub(super) static REPLIES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)}; }
    thread_local! {
        pub(super) static CSV: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    macro_rules! record {
        ($($arg:tt)*) => {{
            let line = format!($($arg)*);
            sim::CSV.with_borrow_mut(|rows| rows.push(line));
        }};
    }
    pub(super) use record;

    pub(super) fn args() -> std::vec::IntoIter<OsString> {
        ARGS.take().into_iter()
    }

    pub(super) struct Credentials(PathBuf);
    impl Credentials {
        pub(super) fn load(path: &Path) -> AppResult<Self> {
            if !path.is_dir() {
                return Err("missing follower".into());
            }
            Ok(Self(path.to_owned()))
        }
    }
    pub(super) fn bounded_file(path: &Path, _: usize) -> AppResult<Vec<u8>> {
        let bytes = fs::read(path)?;
        if bytes.len() != 16 {
            return Err("invalid enrollment".into());
        }
        Ok(bytes)
    }
    pub(super) struct Tls(PathBuf, Enrollment);
    impl Tls {
        pub(super) fn new(dir: &Credentials, identity: Box<[u8]>) -> AppResult<Self> {
            let enrollment = Enrollment {
                stream_id: STREAM,
                file_identity: identity.as_ref().try_into()?,
            };
            Ok(Self(dir.0.clone(), enrollment))
        }
        pub(super) fn connect(&self, address: SocketAddr) -> AppResult<Pipe> {
            if address != "127.0.0.1:1".parse()? {
                return Err("unrecognized test peer".into());
            }
            let (client, server) = UnixStream::pair()?;
            for s in [&client, &server] {
                s.set_read_timeout(Some(Duration::from_secs(2)))?;
                s.set_write_timeout(Some(Duration::from_secs(2)))?;
            }
            let root = self.0.clone();
            let enrollment = self.1;
            let worker = std::thread::spawn(move || {
                Follower::open(root, enrollment, Limits::default())?.serve_authenticated(server)
            });
            Ok(Pipe(client, Some(worker)))
        }
    }
    pub(super) struct Pipe(
        UnixStream,
        Option<std::thread::JoinHandle<weekend_db::Result<()>>>,
    );
    impl Drop for Pipe {
        fn drop(&mut self) {
            // An injected early return can interrupt an exchange. Close the
            // endpoint first so the server retires and releases its file lease.
            let _ = self.0.shutdown(std::net::Shutdown::Both);
            if let Some(worker) = self.1.take() {
                if worker.join().expect("follower worker").is_ok() {
                    REPLIES.set(REPLIES.get() + 1);
                }
            }
        }
    }
    impl Read for Pipe {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            self.0.read(out)
        }
    }
    impl Write for Pipe {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.write(buf)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }
}

#[cfg(all(test, unix))]
use sim::record;

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    use std::{ffi::OsString, path::PathBuf};
    struct Private(PathBuf);
    impl Private {
        fn new(label: &str) -> AppResult<Self> {
            let dir =
                std::env::temp_dir().join(format!("live-replay-{}-{label}", std::process::id()));
            fs::create_dir(&dir)?;
            Ok(Self(dir))
        }
        fn invoke(&self, cmd: &str, args: &[&str]) -> AppResult<()> {
            let mut argv = vec![OsString::from("live_month"), cmd.into()];
            for arg in args {
                argv.push(if arg.starts_with('@') {
                    self.0.join(&arg[1..]).into_os_string()
                } else {
                    OsString::from(arg)
                });
            }
            sim::ARGS.replace(argv);
            run()
        }
    }
    impl Drop for Private {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn wrong_commands_with_valid_arity_never_start_a_transfer() -> AppResult<()> {
        let d = Private::new("dispatch")?;
        for args in [
            &["@source"][..],
            &["@source", "@stage", "127.0.0.1:1", "@follower", "@pin"],
            &["@follower", "0123456789abcdef0123456789abcdef"],
        ] {
            let error = d.invoke("unknown", args).err().map(|e| e.to_string());
            assert_eq!(
                error.as_deref(),
                Some(
                    "usage: live_month seed SOURCE | send SOURCE NEW_STAGING ADDRESS CREDENTIALS_DIR PEER_CERT | verify-follower DIR FILE_IDENTITY_HEX"
                )
            );
            assert_eq!(fs::read_dir(&d.0)?.count(), 0);
        }
        Ok(())
    }

    #[test]
    fn upload_reply_is_timed_once_even_when_discarded() -> AppResult<()> {
        let mut reply = [0u8; 1];
        for lose in [false, true] {
            let mut ship = exchange_inputs::exchange(b"abc", lose);
            ship.flush()?;
            assert_eq!(ship.read(&mut reply)?, 1);
            assert_eq!(reply, b"a"[..]);
            assert!(ship.before_first_reply.is_none());
            assert!(ship.reply_after_upload_us.is_none());
            ship.flush()?;
            assert!(ship.upload_flushed.is_some());
            let result = ship.read(&mut reply);
            if lose {
                assert_eq!(result.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
                assert_eq!(reply, b"a"[..]);
            } else {
                assert_eq!(result?, 1);
                assert_eq!(reply, b"b"[..]);
            }
            assert_eq!(ship.channel.position(), 2);
            assert_eq!(ship.discarded, lose);
            assert!(ship.reply_after_upload_us.is_some());
            assert!(ship.upload_flushed.is_none());
            let previous = ship.reply_after_upload_us;
            ship.lose_reply = false;
            assert_eq!(ship.read(&mut reply)?, 1);
            assert_eq!(ship.read(&mut reply)?, 0);
            assert_eq!(ship.reply_after_upload_us, previous);
        }
        let mut empty = exchange_inputs::exchange(b"", true);
        empty.flush()?;
        empty.flush()?;
        assert_eq!(
            empty.read(&mut reply).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        assert!(!empty.discarded);
        assert!(empty.reply_after_upload_us.is_none());
        let mut failed = exchange_inputs::exchange(b"x", false);
        failed.before_first_reply = Some(|| Err(io::ErrorKind::BrokenPipe.into()));
        assert_eq!(
            failed.read(&mut reply).unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
        assert_eq!(failed.channel.position(), 0);
        assert_eq!(failed.read(&mut reply)?, 1);
        Ok(())
    }
    #[test]
    fn retained_days_reopen_after_lost_reply_and_final_catch_up() -> AppResult<()> {
        let d = Private::new("history")?;
        let seeded = d.invoke("seed", &["@source"]);
        assert!(seeded.is_ok(), "{seeded:?}");
        let enrollment = {
            let db = Database::open_file(d.0.join("source"), Limits::default())?;
            Primary::new(&db, STREAM)?.enrollment()
        };
        let dir = d.0.join("follower");
        fs::create_dir(&dir)?;
        fs::write(d.0.join("pin"), enrollment.file_identity)?;
        let id = hex(&enrollment.file_identity);
        drop(Follower::create(&dir, enrollment, Limits::default())?);
        assert!(d.invoke("verify-follower", &["@follower", &id]).is_err());
        sim::REPLIES.set(0);
        sim::CSV.take();
        let sent = d.invoke(
            "send",
            &["@source", "@stage", "127.0.0.1:1", "@follower", "@pin"],
        );
        assert!(sent.is_ok(), "{sent:?}");
        assert_eq!(sim::REPLIES.get(), 1 + 2 * (DAYS as usize + 1));
        // The follower acknowledges the captured revision even when the
        // sender lost the upload reply. The final export must arrive intact.
        let rows = sim::CSV.take();
        assert_eq!(rows.len(), 9);
        for (line, expected) in rows[1..].iter().zip([
            "1,6,5,5,5,1,",
            "2,9,8,8,8,1,",
            "3,12,11,11,11,1,",
            "4,15,14,14,14,1,",
            "5,18,17,17,17,1,",
            "6,21,20,20,20,1,",
            "7,24,23,,23,1,",
            "8,24,24,24,24,0,",
        ]) {
            assert!(line.starts_with(expected));
        }
        assert_eq!(fs::read_dir(d.0.join("stage"))?.count(), 1);
        let artifact =
            d.0.join("stage")
                .join(format!("snapshot-{:02}.wdb", DAYS + 1));
        assert!(artifact.is_file());
        assert!(d.invoke("verify-follower", &["@follower", &id]).is_ok());
        let db = Database::open_file(&artifact, Limits::default())?;
        let follower = Follower::open(&dir, enrollment, Limits::default())?;
        let ack = follower.progress()?.ok_or("no durable acknowledgment")?;
        assert_eq!(ack.revision, db.snapshot().revision());
        assert_eq!(ack.revision, 3 * DAYS + 3);
        assert_eq!(
            follower.replica().unwrap().retained_ids()?,
            db.retained_ids()?
        );
        assert_eq!(db.retained_ids()?.len(), (DAYS + 1) as usize);
        Ok(())
    }
    #[test]
    fn retained_verification_visits_each_generation() -> AppResult<()> {
        let db = Database::new()?;
        let c = db.create_collection()?;
        put_day(&db, 0)?;
        db.retain_snapshot(&db.snapshot())?;
        for day in 1..=DAYS {
            put_day(&db, day)?;
            db.retain_snapshot(&db.snapshot())?;
            assert_eq!(heartbeat(&db, day), Ok(3 * day + 3));
        }
        let seen = std::cell::RefCell::new(Vec::new());
        let result = verify_history(c, db.snapshot(), db.retained_ids()?, |id| {
            seen.borrow_mut().push(id);
            db.retained_snapshot(id)
        });
        assert!(result.is_ok());
        assert_eq!(seen.into_inner(), [1, 2, 3, 4, 5, 6, 7, 8]);

        Ok(())
    }

    #[test]
    fn a_missing_middle_row_invalidates_an_otherwise_correct_day() -> AppResult<()> {
        let db = Database::new()?;
        let c = db.create_collection()?;
        put_day(&db, 0)?;
        assert!(verify_day(c, db.snapshot(), 0, 0).is_ok());
        let mut tx = db.begin();
        tx.delete(c, &[1])?;
        tx.commit()?;
        let error = verify_day(c, db.snapshot(), 0, 0)
            .err()
            .map(|e| e.to_string());
        assert_eq!(error.as_deref(), Some("missing row"));
        Ok(())
    }

    #[test]
    fn cli_requires_exact_identity_and_address_before_shipping() -> AppResult<()> {
        let d = Private::new("bad")?;
        for id in ["", "abcd", "xxxx0000000000000000000000000000"] {
            let err = d
                .invoke("verify-follower", &["@absent", id])
                .err()
                .map(|e| e.to_string());
            assert_eq!(err.as_deref(), Some("expected 32 hexadecimal digits"));
        }
        assert!(
            d.invoke(
                "send",
                &["@missing", "@stage", "not-an-address", "@absent", "@pin"]
            )
            .is_err_and(|error| error.is::<std::net::AddrParseError>())
        );
        assert!(
            d.invoke("unknown", &[])
                .is_err_and(|e| e.to_string().starts_with("usage:"))
        );
        assert!(!d.0.join("stage").exists());
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod exchange_inputs {
    use super::*;
    pub(super) fn exchange(
        data: &[u8],
        lose_reply: bool,
    ) -> DuringShip<io::Cursor<Vec<u8>>, fn() -> io::Result<()>> {
        DuringShip {
            channel: io::Cursor::new(data.to_vec()),
            before_first_reply: Some(|| Ok(())),
            flushes: 0,
            lose_reply,
            discarded: false,
            upload_flushed: None,
            reply_after_upload_us: None,
        }
    }
}

#[cfg(all(test, unix))]
pub(super) fn example_args(args: Vec<std::ffi::OsString>) {
    sim::ARGS.replace(args);
}

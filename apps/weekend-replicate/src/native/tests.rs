use super::*;
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    sync::mpsc,
    time::Instant,
};
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "weekend-replicate-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        }
        #[cfg(not(unix))]
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn source(dir: &Directory) -> PathBuf {
    let path = dir.0.join("source.wdb");
    let db = Database::create_file(&path, Limits::default()).unwrap();
    let c = db.create_collection().unwrap();
    let mut tx = db.begin();
    tx.put(c, b"key", &db.unsigned(1).unwrap()).unwrap();
    tx.commit().unwrap();
    drop(tx);
    db.retain_snapshot(&db.snapshot()).unwrap();
    let mut tx = db.begin();
    tx.put(c, b"key", &db.unsigned(2).unwrap()).unwrap();
    tx.commit().unwrap();
    path
}
fn enrollment_of(prepared: &Prepared) -> Enrollment {
    prepared.primary.enrollment()
}
fn follower(dir: &Directory, e: Enrollment) -> Follower {
    fs::create_dir(dir.0.join("follower")).unwrap();
    Follower::create(dir.0.join("follower"), e, Limits::default()).unwrap()
}
fn pair() -> (Tls, Tls) {
    let a = Credentials::generate().unwrap();
    let b = Credentials::generate().unwrap();
    (
        Tls::new(&a, b.certificate()).unwrap(),
        Tls::new(&b, a.certificate()).unwrap(),
    )
}
fn exchange<T>(
    follower: &mut Follower,
    server: &Tls,
    action: impl FnOnce(SocketAddr) -> AppResult<T>,
) -> (AppResult<T>, Result<(), SessionError>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::scope(|scope| {
        let receiver = scope.spawn(|| serve_one(follower, server, listener.accept().unwrap().0));
        let sent = action(address);
        (sent, receiver.join().unwrap())
    })
}
fn check(f: &Follower, ack: DurableAck, value: u64) {
    assert_eq!(f.progress().unwrap(), Some(ack));
    let r = f.replica().unwrap();
    assert_eq!(r.snapshot().revision(), ack.revision);
    assert_eq!(
        r.snapshot()
            .get(r.collection_id(1), b"key")
            .unwrap()
            .unwrap()
            .as_u64(),
        Ok(value)
    );
    assert_eq!(r.retained_ids().unwrap(), [1]);
    assert_eq!(r.retained_snapshot(1).unwrap().revision(), 2);
    assert_eq!(
        r.retained_snapshot(1)
            .unwrap()
            .get(r.collection_id(1), b"key")
            .unwrap()
            .unwrap()
            .as_u64(),
        Ok(1)
    );
}
#[test]
fn authorized_install_reopen_poll_and_retry_release_primary_lease() {
    let dir = Directory::new();
    let path = source(&dir);
    let mut prepared =
        prepare(&path, [1; 16], &dir.0.join("export.wdb"), Limits::default()).unwrap();
    let e = enrollment_of(&prepared);
    assert_eq!(prepared.export.revision(), 4);
    // The network may run while a new writer holds and advances the primary.
    let db = Database::open_file(&path, Limits::default()).unwrap();
    let mut tx = db.begin();
    tx.put(db.collection_id(1), b"key", &db.unsigned(3).unwrap())
        .unwrap();
    assert_eq!(tx.commit(), Ok(5));
    drop(tx);
    assert_eq!(
        db.snapshot()
            .get(db.collection_id(1), b"key")
            .unwrap()
            .unwrap()
            .as_u64(),
        Ok(3)
    );
    let (mut f, (client, server)) = (follower(&dir, e), pair());
    let (sent, served) = exchange(&mut f, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    served.unwrap();
    let ack = sent.unwrap();
    assert_eq!(ack.revision, 4);
    check(&f, ack, 2);
    drop(f);
    drop(db);
    let mut f = Follower::open(dir.0.join("follower"), e, Limits::default()).unwrap();
    check(&f, ack, 2);
    let before = f.status().unwrap().manifest_bytes;
    let (sent, served) = exchange(&mut f, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    assert_eq!(sent.unwrap(), ack);
    served.unwrap();
    assert_eq!(f.status().unwrap().manifest_bytes, before);
    let db = Database::open_file(&path, Limits::default()).unwrap();
    let mut restarted = Primary::new(&db, e.stream_id).unwrap();
    drop(db);
    let (sent, served) = exchange(&mut f, &server, |address| {
        Ok(restarted.poll(client.connect(address)?)?.unwrap())
    });
    assert_eq!(sent.unwrap(), ack);
    served.unwrap();
    check(&f, ack, 2);
}

const UPLOAD_PREFIX: usize = 64 * 1024;

struct StallUpload<S> {
    remaining: usize,
    stream: S,
    received_ready: bool,
    follower_finished: mpsc::Receiver<()>,
}

impl<S: Read> Read for StallUpload<S> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let count = self.stream.read(bytes)?;
        self.received_ready |= count != 0;
        Ok(count)
    }
}

impl<S: Write> Write for StallUpload<S> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.received_ready {
            return self.stream.write(bytes);
        }
        // Deliver a complete receiver window before stalling, regardless of the
        // sender's chunking or short writes on the TLS stream.
        if self.remaining > 0 {
            let count = self
                .stream
                .write(&bytes[..bytes.len().min(self.remaining)])?;
            self.remaining -= count;
            return Ok(count);
        }
        self.stream.flush()?;
        self.follower_finished
            .recv_timeout(Duration::from_secs(10))
            .expect("stalled follower did not finish");
        Err(io::ErrorKind::TimedOut.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

#[test]
fn stalled_authenticated_upload_preserves_the_previous_receipt() {
    let dir = Directory::new();
    let path = source(&dir);
    let initial = dir.0.join("initial");
    let mut prepared = prepare(&path, [1; 16], &initial, Limits::default()).unwrap();
    let e = enrollment_of(&prepared);
    let (mut f, (client, server)) = (follower(&dir, e), pair());
    let (sent, served) = exchange(&mut f, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    served.unwrap();
    let old_ack = sent.unwrap();
    assert_eq!(old_ack.revision, 4);
    check(&f, old_ack, 2);
    drop(prepared);
    drop(f);
    let folder = dir.0.join("follower");
    let manifest = folder.join("replica-manifest.wdb");
    let old_bytes = fs::read(&manifest).unwrap();

    let db = Database::open_file(&path, Limits::default()).unwrap();
    let mut tx = db.begin();
    tx.put(db.collection_id(1), b"key", &db.unsigned(3).unwrap())
        .unwrap();
    tx.put(
        db.collection_id(1),
        b"padding",
        &db.bytes(&vec![0x55; 2 * UPLOAD_PREFIX]).unwrap(),
    )
    .unwrap();
    assert_eq!(tx.commit(), Ok(5));
    drop(tx);
    drop(db);
    let image = dir.0.join("next");
    let mut prepared = prepare(&path, e.stream_id, &image, Limits::default()).unwrap();
    let descriptor = prepared.export.descriptor();
    let mut f = Follower::open(&folder, e, Limits::default()).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (finished, wait) = mpsc::channel();
    thread::scope(|scope| {
        let receiver = scope.spawn(|| {
            let mut channel = server.accept(listener.accept().unwrap().0).unwrap();
            let start = Instant::now();
            channel.set_test_deadline(start + Duration::from_secs(2));
            let result = f.serve_authenticated(channel);
            let elapsed = start.elapsed();
            finished.send(()).unwrap();
            assert_eq!(result, Err(Error::Io));
            assert!(elapsed >= Duration::from_secs(1) && elapsed < Duration::from_secs(8));
        });
        let stalled = StallUpload {
            remaining: UPLOAD_PREFIX,
            stream: client.connect(address).unwrap(),
            received_ready: false,
            follower_finished: wait,
        };
        assert_eq!(
            prepared.primary.ship(&mut prepared.export, stalled),
            Err(Error::Io)
        );
        receiver.join().unwrap();
    });
    check(&f, old_ack, 2);
    drop(f);
    assert_eq!(fs::read(&manifest).unwrap(), old_bytes);
    assert_eq!(
        fs::read(folder.join("replica-0.wdb")).unwrap(),
        fs::read(initial).unwrap()
    );
    assert_eq!(
        fs::metadata(folder.join("replica-1.wdb")).unwrap().len(),
        UPLOAD_PREFIX as u64
    );

    let mut f = Follower::open(&folder, e, Limits::default()).unwrap();
    let (polled, served) = exchange(&mut f, &server, |address| {
        Ok(prepared.primary.poll(client.connect(address)?)?.unwrap())
    });
    served.unwrap();
    assert_eq!(polled.unwrap(), old_ack);
    let (retried, served) = exchange(&mut f, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    served.unwrap();
    let installed = retried.unwrap();
    assert_eq!(installed.revision, 5);
    assert_eq!(installed.digest, descriptor.digest);
    let manifest_size = f.status().unwrap().manifest_bytes;
    let (repeated, served) = exchange(&mut f, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    served.unwrap();
    assert_eq!(repeated.unwrap(), installed);
    assert_eq!(f.status().unwrap().manifest_bytes, manifest_size);
    drop(prepared);
    drop(f);
    assert_eq!(
        fs::read(folder.join("replica-1.wdb")).unwrap(),
        fs::read(image).unwrap()
    );
    let f = Follower::open(&folder, e, Limits::default()).unwrap();
    check(&f, installed, 3);
}

#[test]
fn untrusted_leaf_and_wrong_or_absent_alpn_never_reach_core() {
    let a = Credentials::generate().unwrap();
    let b = Credentials::generate().unwrap();
    let unknown = Credentials::generate().unwrap();
    let server = Tls::new(&b, a.certificate()).unwrap();
    for mode in 0..4 {
        let dir = Directory::new();
        let path = source(&dir);
        let mut prepared =
            prepare(&path, [1; 16], &dir.0.join("export"), Limits::default()).unwrap();
        let e = enrollment_of(&prepared);
        let f = follower(&dir, e);
        let mut client = match mode {
            0 => Tls::new(&unknown, b.certificate()).unwrap(),
            1 => Tls::new(&a, unknown.certificate()).unwrap(),
            _ => Tls::new(&a, b.certificate()).unwrap(),
        };
        if mode == 2 {
            client.test_alpn(vec![]);
        }
        if mode == 3 {
            client.test_alpn(vec![b"other-protocol".to_vec()]);
        }
        // Native Windows leases deny external reads while the follower is open.
        drop(f);
        let manifest = fs::read(dir.0.join("follower/replica-manifest.wdb")).unwrap();
        let mut f = Follower::open(dir.0.join("follower"), e, Limits::default()).unwrap();
        let (sent, served) = exchange(&mut f, &server, |address| {
            ship(&mut prepared, &client, address, 1)
        });
        assert!(sent.is_err());
        assert!(matches!(served, Err(SessionError::Authentication(_))));
        assert_eq!(f.progress().unwrap(), None);
        drop(f);
        assert_eq!(
            fs::read(dir.0.join("follower/replica-manifest.wdb")).unwrap(),
            manifest
        );
        assert_eq!(fs::read_dir(dir.0.join("follower")).unwrap().count(), 1);
        let reopened = Follower::open(dir.0.join("follower"), e, Limits::default()).unwrap();
        assert_eq!(reopened.progress().unwrap(), None);
    }
}
#[test]
fn authenticated_enrollment_mismatch_preserves_follower() {
    for wrong_stream in [true, false] {
        let dir = Directory::new();
        let path = source(&dir);
        let mut prepared =
            prepare(&path, [1; 16], &dir.0.join("export"), Limits::default()).unwrap();
        let mut e = enrollment_of(&prepared);
        if wrong_stream {
            e.stream_id[0] ^= 1;
        } else {
            e.file_identity[0] ^= 1;
        }
        let f = follower(&dir, e);
        let (client, server) = pair();
        // Native Windows leases deny external reads while the follower is open.
        drop(f);
        let manifest = fs::read(dir.0.join("follower/replica-manifest.wdb")).unwrap();
        let mut f = Follower::open(dir.0.join("follower"), e, Limits::default()).unwrap();
        let (sent, served) = exchange(&mut f, &server, |address| {
            ship(&mut prepared, &client, address, 1)
        });
        assert!(sent.is_err());
        assert!(matches!(
            served,
            Err(SessionError::Replication(Error::ForeignStore))
        ));
        // The rejection reply communicates ForeignStore on this valid TLS link.
        assert_eq!(
            sent.unwrap_err().downcast_ref::<Error>(),
            Some(&Error::ForeignStore)
        );
        assert_eq!(f.progress().unwrap(), None);
        drop(f);
        assert_eq!(
            fs::read(dir.0.join("follower/replica-manifest.wdb")).unwrap(),
            manifest
        );
        assert_eq!(fs::read_dir(dir.0.join("follower")).unwrap().count(), 1);
        let reopened = Follower::open(dir.0.join("follower"), e, Limits::default()).unwrap();
        assert_eq!(reopened.progress().unwrap(), None);
    }
}

struct LoseTerminal<S> {
    stream: S,
    ready: bool,
}
impl<S: Read> Read for LoseTerminal<S> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.stream.read(b)
    }
}
impl<S: Write> Write for LoseTerminal<S> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.ready {
            Err(io::ErrorKind::BrokenPipe.into())
        } else {
            let n = self.stream.write(b)?;
            self.ready = n != 0;
            Ok(n)
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
#[test]
fn lost_terminal_reply_reopens_exact_receipt_and_retries_same_export() {
    let dir = Directory::new();
    let path = source(&dir);
    let image = dir.0.join("export");
    let record = dir.0.join("descriptor");
    let mut prepared = prepare(&path, [1; 16], &image, Limits::default()).unwrap();
    let descriptor = prepared.export.descriptor();
    capture_record::store(&record, descriptor).unwrap();
    let e = enrollment_of(&prepared);
    let mut f = follower(&dir, e);
    let (client, server) = pair();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (sent, recovered) = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let channel = server.accept(listener.accept().unwrap().0).unwrap();
            assert_eq!(
                f.serve_authenticated(LoseTerminal {
                    stream: channel,
                    ready: false
                }),
                Err(Error::Io)
            );
            let before = f.progress().unwrap().unwrap();
            drop(f);
            let mut f = Follower::open(dir.0.join("follower"), e, Limits::default()).unwrap();
            check(&f, before, 2);
            let bytes = f.status().unwrap().manifest_bytes;
            serve_one(&mut f, &server, listener.accept().unwrap().0).unwrap();
            assert_eq!(f.status().unwrap().manifest_bytes, bytes);
            check(&f, before, 2);
            before
        });
        assert!(ship(&mut prepared, &client, address, 1).is_err());
        drop(prepared);
        let db = Database::open_file(&path, Limits::default()).unwrap();
        assert_eq!(db.begin().commit(), Ok(5));
        drop(db);
        let mut restarted =
            prepare_saved(&path, e.stream_id, &image, &record, Limits::default()).unwrap();
        assert_eq!(restarted.export.descriptor(), descriptor);
        (
            ship(&mut restarted, &client, address, 1),
            worker.join().unwrap(),
        )
    });
    assert_eq!(sent.unwrap(), recovered);
    assert_eq!(recovered.revision, 4);
    assert_eq!(recovered.digest, descriptor.digest);
}

#[test]
fn structured_connect_refusal_after_lost_reply_does_not_deny_a_durable_install() {
    let dir = Directory::new();
    let path = source(&dir);
    let image = dir.0.join("export");
    let mut prepared = prepare(&path, [1; 16], &image, Limits::default()).unwrap();
    let descriptor = prepared.export.descriptor();
    let enrollment = enrollment_of(&prepared);
    let record = dir.0.join("descriptor");
    capture_record::store(&record, descriptor).unwrap();
    let mut receiver = follower(&dir, enrollment);
    let folder = dir.0.join("follower");
    let (client, server) = pair();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let settings = diagnostics::settings_from_args(
        diagnostics::App::Snapshot,
        &mut vec!["--diagnostics=json".into(), "ship".into()],
    );
    let (sent, diagnostic, recovered) = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let channel = server.accept(listener.accept().unwrap().0).unwrap();
            drop(listener);
            assert_eq!(
                receiver.serve_authenticated(LoseTerminal {
                    stream: channel,
                    ready: false
                }),
                Err(Error::Io)
            );
            let ack = receiver.progress().unwrap().unwrap();
            drop(receiver);
            let reopened = Follower::open(&folder, enrollment, Limits::default()).unwrap();
            check(&reopened, ack, 2);
            ack
        });
        let (sent, diagnostic) = diagnostics::capture(settings, Phase::Replication, || {
            ship(&mut prepared, &client, address, 2)
        });
        (sent, diagnostic.unwrap(), worker.join().unwrap())
    });
    assert_eq!(
        sent.as_ref()
            .err()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::ConnectionRefused
    );
    let json = diagnostic.json(settings).to_string();
    assert!(
        json.contains("\"phase\":\"connect\",\"category\":\"io\",\"code\":\"connection_refused\"")
    );
    assert!(json.contains("\"follower_outcome\":\"unconfirmed\""));
    assert!(json.contains("\"guidance\":\"poll_or_reconcile_before_retry\""));
    assert_eq!(recovered.revision, 4);
    assert_eq!(recovered.digest, descriptor.digest);
    assert!(image.is_file());

    let manifest_path = folder.join("replica-manifest.wdb");
    let manifest_before = fs::read(&manifest_path).unwrap();
    let context = "Export and descriptor retained. Retry with ship-captured.";
    drop(prepared);
    for enabled in [false, true] {
        let mut arguments = vec!["ship-captured".into()];
        if enabled {
            arguments.insert(0, "--diagnostics=json".into());
        }
        let settings = diagnostics::settings_from_args(diagnostics::App::Snapshot, &mut arguments);
        let prepared = prepare_saved(
            &path,
            enrollment.stream_id,
            &image,
            &record,
            Limits::default(),
        )
        .unwrap();
        let mut output = Vec::new();
        let (sent, detail) = diagnostics::capture(settings, Phase::Arguments, || {
            deliver(prepared, &client, address, 1, &mut output, context)
        });
        let error = sent.unwrap_err();
        if enabled {
            assert_eq!(
                error.downcast_ref::<io::Error>().map(io::Error::kind),
                Some(io::ErrorKind::ConnectionRefused)
            );
            let json = detail.unwrap().json(settings).to_string();
            assert!(
                json.contains(r#""phase":"connect","category":"io","code":"connection_refused""#)
            );
            assert!(json.contains(r#""follower_outcome":"unconfirmed""#));
        } else {
            assert!(detail.is_none());
            let message = error.to_string();
            assert!(
                message.starts_with("transfer not confirmed; follower outcome may be uncertain:"),
                "{message}"
            );
            assert!(message.ends_with(context), "{message}");
        }
        assert_eq!(
            output,
            format!(
                "local captured_revision=4 stream={} file_identity={}\n",
                hex(&enrollment.stream_id),
                hex(&enrollment.file_identity)
            )
            .as_bytes()
        );
        assert_eq!(fs::read(&manifest_path).unwrap(), manifest_before);
        assert_eq!(capture_record::load(&record).unwrap(), descriptor);
    }
    let mut receiver = Follower::open(&folder, enrollment, Limits::default()).unwrap();
    let mut prepared = prepare_saved(
        &path,
        enrollment.stream_id,
        &image,
        &record,
        Limits::default(),
    )
    .unwrap();
    let manifest_bytes = receiver.status().unwrap().manifest_bytes;
    let (polled, served) = exchange(&mut receiver, &server, |address| {
        Ok(prepared.primary.poll(client.connect(address)?)?.unwrap())
    });
    served.unwrap();
    assert_eq!(polled.unwrap(), recovered);
    let (retried, served) = exchange(&mut receiver, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    served.unwrap();
    assert_eq!(retried.unwrap(), recovered);
    assert_eq!(receiver.status().unwrap().manifest_bytes, manifest_bytes);
    check(&receiver, recovered, 2);
}
#[test]
fn credential_bounds_and_fixture_loading() {
    let dir = Directory::new();
    let a = Credentials::generate().unwrap();
    let b = Credentials::generate().unwrap();
    a.write_fixture(&dir.0.join("a"));
    fs::write(dir.0.join("b.der"), b.certificate()).unwrap();
    assert!(transport(dir.0.join("a").as_os_str(), dir.0.join("b.der").as_os_str()).is_ok());
    fs::write(dir.0.join("cap"), vec![0; 65536]).unwrap();
    assert_eq!(
        bounded_file(&dir.0.join("cap"), 65536).unwrap().len(),
        65536
    );
    fs::write(dir.0.join("cap"), vec![0; 65537]).unwrap();
    assert_eq!(
        bounded_file(&dir.0.join("cap"), 65536)
            .err()
            .unwrap()
            .to_string(),
        "credential size outside bounds"
    );
    fs::write(dir.0.join("b.der"), vec![0; 65537]).unwrap();
    assert!(transport(dir.0.join("a").as_os_str(), dir.0.join("b.der").as_os_str()).is_err());
    fs::write(dir.0.join("a/key.der"), vec![0; 16385]).unwrap();
    assert!(Credentials::load(&dir.0.join("a")).is_err());
    assert!(identity(OsStr::new("00000000000000000000000000000000")).is_err());
    assert!(identity(OsStr::new("x")).is_err());
}

#[cfg(unix)]
#[test]
fn credential_fifo_rejects_before_open_and_keygen_uses_private_modes() {
    use std::{os::unix::fs::PermissionsExt, process::Command};
    let dir = Directory::new();
    let fifo = dir.0.join("fifo");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    assert!(bounded_file(&fifo, 65536).is_err());
    let credentials = dir.0.join("credentials");
    Credentials::create(&credentials).unwrap();
    assert_eq!(
        fs::metadata(&credentials).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(credentials.join("key.der"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    let key = fs::read(credentials.join("key.der")).unwrap();
    assert!(Credentials::create(&credentials).is_err());
    assert!(fs::read(credentials.join("key.der")).unwrap() == key);
    fs::set_permissions(
        credentials.join("key.der"),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    assert!(Credentials::load(&credentials).is_err());
    fs::set_permissions(
        credentials.join("key.der"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    assert!(Credentials::load(&credentials).is_ok());
}

#[test]
fn capture_record_has_exact_bytes_and_rejects_incomplete_or_malformed_rows() {
    use weekend_db::replication::ExportDescriptor;

    let dir = Directory::new();
    let path = dir.0.join("capture-record.wdb");
    let descriptor = ExportDescriptor {
        enrollment: Enrollment {
            stream_id: std::array::from_fn(|i| i as u8),
            file_identity: std::array::from_fn(|i| 16 + i as u8),
        },
        revision: 0x2726_2524_2322_2120,
        length: 0x2f2e_2d2c_2b2a_2928,
        digest: std::array::from_fn(|i| 48 + i as u8),
    };
    let mut golden = b"WDBCAP01".to_vec();
    golden.extend(0..80);
    let key = b"snapshot-capture";
    assert_eq!(capture_record::load(&path), Err(Error::NotFound));
    capture_record::store(&path, descriptor).unwrap();
    let original = fs::read(&path).unwrap();
    assert_eq!(
        capture_record::store(&path, descriptor),
        Err(Error::AlreadyExists)
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    let db = Database::open_file(&path, Limits::default()).unwrap();
    let row = db
        .snapshot()
        .get(db.collection_id(1), key)
        .unwrap()
        .unwrap();
    assert_eq!(row.as_bytes().unwrap(), golden);
    assert_eq!(capture_record::load(&path), Err(Error::Busy));
    drop(db);
    assert_eq!(capture_record::load(&path), Ok(descriptor));

    let path = dir.0.join("partial-record.wdb");
    drop(Database::create_file(&path, Limits::default()).unwrap());
    assert_eq!(capture_record::load(&path), Err(Error::UnsupportedFormat));
    let db = Database::open_file(&path, Limits::default()).unwrap();
    db.create_collection().unwrap();
    drop(db);
    assert_eq!(capture_record::load(&path), Err(Error::UnsupportedFormat));
    let mut wrong_format = golden.clone();
    wrong_format[7] = b'2';
    for bytes in [
        None,
        Some(Vec::new()),
        Some(golden[..87].to_vec()),
        Some([golden.as_slice(), &[0]].concat()),
        Some(wrong_format),
        Some(golden.clone()),
    ] {
        let db = Database::open_file(&path, Limits::default()).unwrap();
        let value = match &bytes {
            None => db.unsigned(7).unwrap(),
            Some(bytes) => db.bytes(bytes).unwrap(),
        };
        let mut tx = db.begin();
        tx.put(db.collection_id(1), key, &value).unwrap();
        tx.commit().unwrap();
        drop(tx);
        drop(db);
        let expected = if bytes.as_ref() == Some(&golden) {
            Ok(descriptor)
        } else {
            Err(Error::Corrupt)
        };
        assert_eq!(capture_record::load(&path), expected);
    }
}

#[test]
fn saved_capture_checks_lineage_revision_length_and_digest_before_delivery() {
    let dir = Directory::new();
    let path = source(&dir);
    let image = dir.0.join("export");
    let stream = [1; 16];
    let prepared = prepare(&path, stream, &image, Limits::default()).unwrap();
    let original = prepared.export.descriptor();
    drop(prepared);
    let image_bytes = fs::read(&image).unwrap();
    let primary_bytes = fs::read(&path).unwrap();
    let mut wrong = original;
    wrong.enrollment.stream_id[0] ^= 1;
    let mut foreign_file = original;
    foreign_file.enrollment.file_identity[0] ^= 1;
    let mut digest = original;
    digest.digest[0] ^= 1;
    for (name, descriptor, expected) in [
        ("stream", wrong, Error::ForeignStore),
        ("file", foreign_file, Error::ForeignStore),
        (
            "future",
            weekend_db::replication::ExportDescriptor {
                revision: original.revision + 1,
                ..original
            },
            Error::ForeignStore,
        ),
        (
            "past",
            weekend_db::replication::ExportDescriptor {
                revision: original.revision - 1,
                ..original
            },
            Error::Corrupt,
        ),
        (
            "length",
            weekend_db::replication::ExportDescriptor {
                length: 0,
                ..original
            },
            Error::Limit,
        ),
        ("digest", digest, Error::Corrupt),
    ] {
        let record = dir.0.join(name);
        capture_record::store(&record, descriptor).unwrap();
        let before = fs::read(&record).unwrap();
        let error = prepare_saved(&path, stream, &image, &record, Limits::default())
            .err()
            .expect(name);
        assert_eq!(error.downcast_ref::<Error>(), Some(&expected), "{name}");
        assert_eq!(fs::read(&record).unwrap(), before);
    }
    let record = dir.0.join("valid");
    capture_record::store(&record, original).unwrap();
    let reopened = prepare_saved(&path, stream, &image, &record, Limits::default()).unwrap();
    assert_eq!(reopened.export.descriptor(), original);
    drop(reopened);
    assert_eq!(fs::read(&image).unwrap(), image_bytes);
    assert_eq!(fs::read(&path).unwrap(), primary_bytes);
}

struct FailingFlush {
    bytes: Vec<u8>,
    remaining_flushes: usize,
}
impl Write for FailingFlush {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.remaining_flushes == 0 {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.remaining_flushes -= 1;
        Ok(())
    }
}

#[test]
fn capture_output_and_durable_acknowledgment_fail_independently() {
    let dir = Directory::new();
    let path = source(&dir);
    let image = dir.0.join("export");
    let stream = [1; 16];
    let prepared = prepare(&path, stream, &image, Limits::default()).unwrap();
    let descriptor = prepared.export.descriptor();
    let enrollment = descriptor.enrollment;
    let local = format!(
        "local captured_revision={} stream={} file_identity={}\n",
        descriptor.revision,
        hex(&enrollment.stream_id),
        hex(&enrollment.file_identity)
    );
    let (client, server) = pair();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut output = FailingFlush {
        bytes: Vec::new(),
        remaining_flushes: 0,
    };
    let error = deliver(
        prepared,
        &client,
        listener.local_addr().unwrap(),
        1,
        &mut output,
        "",
    )
    .unwrap_err();
    assert_eq!(
        error.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(output.bytes, local.as_bytes());
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );

    let record = dir.0.join("descriptor");
    capture_record::store(&record, descriptor).unwrap();
    let prepared = prepare_saved(&path, stream, &image, &record, Limits::default()).unwrap();
    let mut receiver = follower(&dir, enrollment);
    let mut output = vec![0; local.len()];
    let settings = diagnostics::settings_from_args(
        diagnostics::App::Snapshot,
        &mut vec!["--diagnostics=json".into(), "ship-captured".into()],
    );
    let mut diagnostic = None;
    let (sent, served) = exchange(&mut receiver, &server, |address| {
        let (result, detail) = diagnostics::capture(settings, Phase::Arguments, || {
            deliver(
                prepared,
                &client,
                address,
                1,
                &mut output.as_mut_slice(),
                "",
            )
        });
        diagnostic = detail;
        result
    });
    served.unwrap();
    assert_eq!(
        sent.unwrap_err()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::WriteZero
    );
    assert_eq!(output, local.as_bytes());
    let json = diagnostic.unwrap().json(settings).to_string();
    assert!(json.contains(r#""phase":"local_command","category":"io""#));
    assert!(json.contains(r#""follower_outcome":"unconfirmed""#));
    let ack = DurableAck {
        stream_id: stream,
        revision: descriptor.revision,
        digest: descriptor.digest,
    };
    let manifest = receiver.status().unwrap().manifest_bytes;
    drop(receiver);

    let mut reopened =
        Follower::open(dir.0.join("follower"), enrollment, Limits::default()).unwrap();
    check(&reopened, ack, 2);
    let prepared = prepare_saved(&path, stream, &image, &record, Limits::default()).unwrap();
    let mut output = FailingFlush {
        bytes: Vec::new(),
        remaining_flushes: 1,
    };
    let (retried, served) = exchange(&mut reopened, &server, |address| {
        deliver(prepared, &client, address, 1, &mut output, "")
    });
    served.unwrap();
    assert_eq!(
        retried
            .unwrap_err()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(
        output.bytes,
        format!("{local}{}\n", ack_line(Some(ack))).as_bytes()
    );

    let mut prepared = prepare_saved(&path, stream, &image, &record, Limits::default()).unwrap();
    let (polled, served) = exchange(&mut reopened, &server, |address| {
        Ok(prepared.primary.poll(client.connect(address)?)?)
    });
    served.unwrap();
    assert_eq!(polled.unwrap(), Some(ack));
    assert_eq!(reopened.status().unwrap().manifest_bytes, manifest);
}

#[test]
fn poll_output_preserves_local_revision_and_follower_receipt() {
    let dir = Directory::new();
    let path = source(&dir);
    let stream = [1; 16];
    let mut prepared = prepare(&path, stream, &dir.0.join("export"), Limits::default()).unwrap();
    let enrollment = prepared.primary.enrollment();
    let (client, server) = pair();
    let mut receiver = follower(&dir, enrollment);
    let (sent, served) = exchange(&mut receiver, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    let receipt = sent.unwrap();
    served.unwrap();
    assert_eq!(receipt.revision, 4);
    drop(receiver);
    let follower_path = dir.0.join("follower");
    let manifest = follower_path.join("replica-manifest.wdb");
    let original = fs::read(&manifest).unwrap();
    let mut receiver = Follower::open(&follower_path, enrollment, Limits::default()).unwrap();

    let db = Database::open_file(&path, Limits::default()).unwrap();
    let mut tx = db.begin();
    tx.put(db.collection_id(1), b"key", &db.unsigned(3).unwrap())
        .unwrap();
    assert_eq!(tx.commit(), Ok(5));
    drop(tx);
    let revision = db.snapshot().revision();
    let mut primary = Primary::new(&db, stream).unwrap();
    drop(db);
    let local = "local verified_revision=5\n";
    let reports = format!("{local}{}\n", ack_line(Some(receipt)));
    let settings = diagnostics::settings_from_args(
        diagnostics::App::Snapshot,
        &mut vec!["--diagnostics=json".into(), "poll".into()],
    );

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut output = FailingFlush {
        bytes: Vec::new(),
        remaining_flushes: 0,
    };
    let (failed, diagnostic) = diagnostics::capture(settings, Phase::Arguments, || {
        poll(
            &mut primary,
            &client,
            listener.local_addr().unwrap(),
            revision,
            &mut output,
        )
    });
    let error = failed.unwrap_err();
    assert_eq!(
        error.downcast_ref::<io::Error>().map(io::Error::kind),
        Some(io::ErrorKind::BrokenPipe)
    );
    assert!(
        diagnostic
            .unwrap()
            .json(settings)
            .to_string()
            .contains(r#""phase":"local_command","category":"io","code":"broken_pipe""#)
    );
    assert_eq!(output.bytes, local.as_bytes());
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );

    let address = listener.local_addr().unwrap();
    drop(listener);
    let mut output = Vec::new();
    let (refused, detail) = diagnostics::capture(settings, Phase::Arguments, || {
        poll(&mut primary, &client, address, revision, &mut output)
    });
    assert_eq!(
        refused
            .unwrap_err()
            .downcast_ref::<io::Error>()
            .map(io::Error::kind),
        Some(io::ErrorKind::ConnectionRefused)
    );
    assert!(
        detail
            .unwrap()
            .json(settings)
            .to_string()
            .contains(r#""phase":"connect","category":"io","code":"connection_refused""#)
    );
    assert_eq!(output, local.as_bytes());

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    output.clear();
    let (interrupted, detail) = thread::scope(|scope| {
        scope.spawn(|| {
            let mut channel = server.accept(listener.accept().unwrap().0).unwrap();
            channel.read_exact(&mut [0]).unwrap();
        });
        diagnostics::capture(settings, Phase::Arguments, || {
            poll(&mut primary, &client, address, revision, &mut output)
        })
    });
    assert_eq!(
        interrupted.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::Io)
    );
    assert!(
        detail
            .unwrap()
            .json(settings)
            .to_string()
            .contains(r#""phase":"replication","category":"engine","code":"Io""#)
    );
    assert_eq!(output, local.as_bytes());

    let mut output = FailingFlush {
        bytes: Vec::new(),
        remaining_flushes: 1,
    };
    let (observed, served) = exchange(&mut receiver, &server, |address| {
        poll(&mut primary, &client, address, revision, &mut output)
    });
    served.unwrap();
    assert_eq!(
        observed
            .unwrap_err()
            .downcast_ref::<io::Error>()
            .map(io::Error::kind),
        Some(io::ErrorKind::BrokenPipe)
    );
    assert_eq!(output.bytes, reports.as_bytes());

    let mut output = Vec::new();
    let (observed, served) = exchange(&mut receiver, &server, |address| {
        poll(&mut primary, &client, address, revision, &mut output)
    });
    served.unwrap();
    observed.unwrap();
    assert_eq!(output, reports.as_bytes());
    check(&receiver, receipt, 2);
    drop(receiver);
    assert_eq!(fs::read(&manifest).unwrap(), original);
}

#[test]
fn export_preparation_reports_the_first_error_and_preserves_existing_files() {
    let dir = Directory::new();
    let primary = source(&dir);
    let missing = dir.0.join("absent");
    let image = dir.0.join("image");
    let record = dir.0.join("record");
    let existing = dir.0.join("existing");
    fs::write(&existing, b"preserve this file").unwrap();

    let settings = diagnostics::settings_from_args(
        diagnostics::App::Snapshot,
        &mut vec!["--diagnostics=json".into(), "capture".into()],
    );
    let observe = |result: AppResult<Prepared>,
                   diagnostic: Option<diagnostics::Diagnostic>,
                   expected: Error,
                   phase: &str| {
        let error = result.err().expect("preparation passed unexpectedly");
        assert_eq!(error.downcast_ref::<Error>(), Some(&expected));
        let json = diagnostic.unwrap().json(settings).to_string();
        assert!(json.contains(&format!("\"phase\":\"{phase}\"")), "{json}");
    };

    let stream = [1; 16];
    for (source, stream, output, expected, phase) in [
        (&missing, stream, &image, Error::NotFound, "storage_open"),
        (&primary, [0; 16], &image, Error::Invalid, "replication"),
        (&primary, stream, &existing, Error::AlreadyExists, "export"),
    ] {
        let (result, detail) = diagnostics::capture(settings, Phase::Arguments, || {
            prepare(source, stream, output, Limits::default())
        });
        observe(result, detail, expected, phase);
        assert!(!image.exists());
    }
    assert_eq!(fs::read(&existing).unwrap(), b"preserve this file");

    let prepared = prepare(&primary, stream, &image, Limits::default()).unwrap();
    let descriptor = prepared.export.descriptor();
    capture_record::store(&record, descriptor).unwrap();
    drop(prepared);
    let before = [&primary, &image, &record].map(|path| fs::read(path).unwrap());
    let corrupt = dir.0.join("corrupt-record");
    fs::write(&corrupt, b"not a database").unwrap();
    for (source, stream, export, descriptor_path, expected, phase) in [
        (
            &missing,
            stream,
            &image,
            &corrupt,
            Error::Corrupt,
            "storage_open",
        ),
        (
            &missing,
            stream,
            &image,
            &record,
            Error::NotFound,
            "storage_open",
        ),
        (
            &primary,
            [0; 16],
            &image,
            &record,
            Error::Invalid,
            "replication",
        ),
        (
            &primary,
            stream,
            &missing,
            &record,
            Error::NotFound,
            "storage_verify",
        ),
    ] {
        let (result, detail) = diagnostics::capture(settings, Phase::Arguments, || {
            prepare_saved(source, stream, export, descriptor_path, Limits::default())
        });
        observe(result, detail, expected, phase);
        assert_eq!(
            [&primary, &image, &record].map(|path| fs::read(path).unwrap()),
            before
        );
    }
    assert_eq!(
        prepare_saved(&primary, stream, &image, &record, Limits::default())
            .unwrap()
            .export
            .descriptor(),
        descriptor
    );
}

#[test]
fn retry_preserves_terminal_errors_and_tolerates_a_closed_notice_pipe() {
    let ack = DurableAck {
        revision: 4,
        stream_id: [1; 16],
        digest: [2; 32],
    };
    let permanent_failures = [
        Error::ForeignStore,
        Error::UnsupportedFormat,
        Error::Conflict,
        Error::Invalid,
        Error::Corrupt,
        Error::Limit,
        Error::RecoveryRequired,
    ];
    let cases = permanent_failures
        .into_iter()
        .map(|error| (2, error, 1, Err(error)))
        .chain([
            (1, Error::Io, 1, Err(Error::Io)),
            (2, Error::Io, 2, Ok(ack)),
        ]);
    for (attempts, failure, calls, expected) in cases {
        let mut count = 0;
        let mut report = Vec::new();
        let actual = retry_ship(attempts, &mut report, || {
            count += 1;
            if count == 1 {
                Err(failure.into())
            } else {
                Ok(ack)
            }
        });
        assert_eq!(
            actual.map_err(|error| *error.downcast::<Error>().unwrap()),
            expected
        );
        assert_eq!(count, calls);
        if calls == 2 {
            assert_eq!(
                report,
                b"exchange unconfirmed; reconnecting with the same export (attempt 2)\n"
            );
        } else {
            assert!(report.is_empty());
        }
    }

    let mut report = Vec::new();
    let error = retry_ship(0, &mut report, || {
        panic!("zero attempts reached the exchange")
    })
    .unwrap_err();
    assert_eq!(error.to_string(), "no transfer attempt configured");
    assert!(report.is_empty());

    let (reader, mut writer) = io::pipe().unwrap();
    drop(reader);
    let mut count = 0;
    let observed = retry_ship(2, &mut writer, || {
        count += 1;
        if count == 1 {
            Err(io::Error::from(io::ErrorKind::ConnectionReset).into())
        } else {
            Ok(ack)
        }
    });
    assert_eq!(observed.unwrap(), ack);
    assert_eq!(count, 2);
}

#[test]
fn interrupted_authenticated_exchange_retries_the_same_export() {
    use sha2::{Digest, Sha256};

    let dir = Directory::new();
    let source = source(&dir);
    let image = dir.0.join("retry-export.wdb");
    let mut prepared = prepare(&source, [1; 16], &image, Limits::default()).unwrap();
    let descriptor = prepared.export.descriptor();
    let mut follower = follower(&dir, descriptor.enrollment);
    let (client, server) = pair();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let accept = || {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match listener.accept() {
                Ok((socket, _)) => break socket,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "snapshot retry did not connect");
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("fixture accept failed: {error}"),
            }
        }
    };

    let ack = thread::scope(|scope| {
        let receiver = scope.spawn(|| {
            let mut interrupted = server.accept(accept()).unwrap();
            interrupted.read_exact(&mut [0]).unwrap();
            drop(interrupted);
            serve_one(&mut follower, &server, accept()).unwrap();
        });
        let result = ship(&mut prepared, &client, address, 2);
        receiver.join().unwrap();
        result.unwrap()
    });
    assert_eq!(ack.revision, descriptor.revision);
    assert_eq!(ack.stream_id, descriptor.enrollment.stream_id);
    assert_eq!(ack.digest, descriptor.digest);
    assert_eq!(prepared.export.descriptor(), descriptor);
    drop(prepared);
    assert_eq!(
        Into::<[u8; 32]>::into(Sha256::digest(fs::read(image).unwrap())),
        ack.digest
    );
    check(&follower, ack, 2);
    drop(follower);
    let reopened = Follower::open(
        dir.0.join("follower"),
        descriptor.enrollment,
        Limits::default(),
    )
    .unwrap();
    check(&reopened, ack, 2);
}

#[test]
fn listener_setup_failure_preserves_the_receipt_and_closes_queued_clients() {
    use std::cell::Cell;

    let settings = diagnostics::settings_from_args(
        diagnostics::App::Snapshot,
        &mut vec!["--diagnostics=json".into(), "serve".into()],
    );
    for (mode_fails, kind, code, detail) in [
        (
            true,
            io::ErrorKind::PermissionDenied,
            "permission_denied",
            "set nonblocking",
        ),
        (
            false,
            io::ErrorKind::InvalidInput,
            "invalid_input",
            "read local address",
        ),
    ] {
        let dir = Directory::new();
        let path = source(&dir);
        let image = dir.0.join("export.wdb");
        let mut prepared = prepare(&path, [1; 16], &image, Limits::default()).unwrap();
        let enrollment = prepared.export.descriptor().enrollment;
        let mut follower = follower(&dir, enrollment);
        let (client, tls) = pair();
        let (sent, served) = exchange(&mut follower, &tls, |address| {
            ship(&mut prepared, &client, address, 1)
        });
        let receipt = sent.unwrap();
        served.unwrap();
        let slot = follower.status().unwrap().selected_slot.unwrap();
        drop(follower);

        let follower_path = dir.0.join("follower");
        let manifest = follower_path.join("replica-manifest.wdb");
        let before = fs::read(&manifest).unwrap();
        let image = follower_path.join(format!("replica-{slot}.wdb"));
        let image_before = fs::read(&image).unwrap();
        let follower = Follower::open(&follower_path, enrollment, Limits::default()).unwrap();
        let mut queued = None;
        let queried = Cell::new(false);
        let mut output = Vec::new();
        let (result, diagnostic) = diagnostics::capture(settings, Phase::Arguments, || {
            serve_with(
                follower,
                "127.0.0.1:0".parse().unwrap(),
                &tls,
                ServeOptions {
                    maximum: 1,
                    report_status: false,
                },
                |listener| {
                    let peer = TcpStream::connect(listener.local_addr()?)?;
                    peer.set_read_timeout(Some(Duration::from_secs(2)))?;
                    queued = Some(peer);
                    if mode_fails {
                        Err(io::Error::new(kind, detail))
                    } else {
                        listener.set_nonblocking(true)
                    }
                },
                |_| {
                    queried.set(true);
                    Err(io::Error::new(kind, detail))
                },
                &mut output,
            )
        });

        let error = result.unwrap_err();
        assert_eq!(
            error.downcast_ref::<io::Error>().map(io::Error::kind),
            Some(kind)
        );
        assert_eq!(error.to_string(), detail);
        assert!(
            diagnostic
                .unwrap()
                .json(settings)
                .to_string()
                .contains(&format!(
                    r#""phase":"listen","category":"io","code":"{code}""#
                ))
        );
        assert_eq!(queried.get(), !mode_fails);
        assert!(output.is_empty());

        let mut queued = queued.unwrap();
        match queued.read(&mut [0]) {
            Ok(0) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted
                ) => {}
            other => panic!("listener setup left a queued connection open: {other:?}"),
        }
        assert_eq!(fs::read(&manifest).unwrap(), before);
        assert_eq!(fs::read(&image).unwrap(), image_before);
        let reopened = Follower::open(&follower_path, enrollment, Limits::default()).unwrap();
        check(&reopened, receipt, 2);
    }
}

fn installed_follower(dir: &Directory) -> (Follower, Enrollment, DurableAck) {
    let mut prepared = prepare(
        &source(dir),
        [1; 16],
        &dir.0.join("export.wdb"),
        Limits::default(),
    )
    .unwrap();
    let enrollment = enrollment_of(&prepared);
    let (mut follower, (client, server)) = (follower(dir, enrollment), pair());
    let (sent, served) = exchange(&mut follower, &server, |address| {
        ship(&mut prepared, &client, address, 1)
    });
    served.unwrap();
    let ack = sent.unwrap();
    check(&follower, ack, 2);
    (follower, enrollment, ack)
}

fn invalid_native_argument() -> std::ffi::OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![0xff])
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[0xd800])
    }
}

#[test]
fn profile_and_status_flag_errors_precede_network_setup() {
    use std::ffi::OsString;
    let bad_profile = main(vec![
        "--db-limits".into(),
        "max_depth=0".into(),
        "--help".into(),
    ])
    .unwrap_err();
    assert_eq!(bad_profile.downcast_ref::<Error>(), Some(&Error::Invalid));
    let mut args: Vec<_> = [
        "serve",
        "unused",
        "11111111111111111111111111111111",
        "22222222222222222222222222222222",
        "127.0.0.1:0",
        "unused",
        "unused",
        "--max-exchanges",
        "0",
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    for (tail, expected) in [
        (&[][..], "option outside bounds"),
        (&["--report-status"][..], "option outside bounds"),
        (&["--unknown"][..], USAGE),
        (&["--report-status", "--report-status"][..], USAGE),
    ] {
        args.truncate(9);
        args.extend(tail.iter().map(OsString::from));
        assert_eq!(
            main(args.clone()).unwrap_err().to_string(),
            expected,
            "{tail:?}"
        );
    }
}

#[test]
fn network_commands_preserve_admission_errors() {
    use std::ffi::OsString;

    let dir = Directory::new();
    let (follower, enrollment, ack) = installed_follower(&dir);
    let follower_path = dir.0.join("follower");
    let manifest = follower_path.join("replica-manifest.wdb");
    let image = follower_path.join(format!(
        "replica-{}.wdb",
        follower.status().unwrap().selected_slot.unwrap()
    ));
    drop(follower);
    let files = [&manifest, &image];
    let original = files.map(|p| fs::read(p).unwrap());

    let stream = hex(&enrollment.stream_id);
    let file = hex(&enrollment.file_identity);
    let missing = dir.0.join("missing");
    let export = dir.0.join("new-export.wdb");
    let credentials = dir.0.join("credentials");
    let peer_credentials = dir.0.join("peer-credentials");
    Credentials::generate().unwrap().write_fixture(&credentials);
    Credentials::generate()
        .unwrap()
        .write_fixture(&peer_credentials);
    let pin = peer_credentials.join("cert.der");
    let malformed_pin = dir.0.join("wrong-pin.der");
    fs::write(&malformed_pin, b"incomplete certificate").unwrap();

    for (verb, inputs, option) in [
        (
            "serve",
            vec![missing.as_os_str(), stream.as_ref(), file.as_ref()],
            Some("--max-exchanges"),
        ),
        (
            "ship",
            vec![missing.as_os_str(), stream.as_ref(), export.as_os_str()],
            Some("--attempts"),
        ),
        (
            "ship-captured",
            vec![
                missing.as_os_str(),
                stream.as_ref(),
                export.as_os_str(),
                missing.as_os_str(),
            ],
            Some("--attempts"),
        ),
        ("poll", vec![missing.as_os_str(), stream.as_ref()], None),
    ] {
        let mut args = vec![OsString::from(verb)];
        args.extend(inputs.into_iter().map(OsString::from));
        let address = args.len();
        args.extend([
            OsString::from("127.0.0.1:0"),
            credentials.clone().into(),
            pin.clone().into(),
        ]);

        let check_failure = |mut input: Vec<OsString>,
                             phase: &str,
                             code: &str,
                             message: Option<&str>| {
            input.insert(0, "--diagnostics=json".into());
            let settings = diagnostics::settings_from_args(diagnostics::App::Snapshot, &mut input);
            let (result, detail) = diagnostics::capture(settings, Phase::Arguments, || main(input));
            let error = result.expect_err(verb);
            if let Some(message) = message {
                assert_eq!(error.to_string(), message, "{verb}");
            }
            match code {
                "NotFound" => assert_eq!(error.downcast_ref::<Error>(), Some(&Error::NotFound)),
                "not_found" => assert_eq!(
                    error.downcast_ref::<io::Error>().map(io::Error::kind),
                    Some(io::ErrorKind::NotFound)
                ),
                "invalid_certificate" => assert!(matches!(
                    error.downcast_ref::<rustls::Error>(),
                    Some(rustls::Error::InvalidCertificate(_))
                )),
                _ => {}
            }
            let detail = detail.unwrap().json(settings).to_string();
            assert!(
                detail.contains(&format!(r#""phase":"{phase}""#)),
                "{verb}: {detail}"
            );
            assert!(
                detail.contains(&format!(r#""code":"{code}""#)),
                "{verb}: {detail}"
            );
            assert!(!export.exists(), "{verb} created an export");
        };
        let changed = |index, value: OsString| {
            let mut input = args.clone();
            input[index] = value;
            input
        };
        check_failure(
            changed(2, "0".into()),
            "arguments",
            "unclassified",
            Some("identity must be 32 hexadecimal digits"),
        );
        check_failure(
            changed(address, invalid_native_argument()),
            "arguments",
            "unclassified",
            Some("expected UTF-8 argument"),
        );
        check_failure(
            changed(address, "invalid".into()),
            "arguments",
            "invalid_input",
            Some("invalid socket address syntax"),
        );
        if let Some(option) = option {
            let mut input = args.clone();
            input.extend([OsString::from(option), OsString::from("0")]);
            check_failure(
                input,
                "arguments",
                "unclassified",
                Some("option outside bounds"),
            );
        }
        check_failure(
            changed(address + 1, missing.clone().into()),
            "credentials_load",
            "not_found",
            None,
        );
        check_failure(
            changed(address + 2, missing.clone().into()),
            "credentials_load",
            "not_found",
            None,
        );
        check_failure(
            changed(address + 2, malformed_pin.clone().into()),
            "tls_config",
            "invalid_certificate",
            None,
        );
        check_failure(args, "storage_open", "NotFound", None);
    }
    assert_eq!(files.map(|p| fs::read(p).unwrap()), original);
    check(
        &Follower::open(&follower_path, enrollment, Limits::default()).unwrap(),
        ack,
        2,
    );
}

#[test]
fn snapshot_identity_errors_preserve_each_argument() {
    let broken = invalid_native_argument();
    let valid = OsStr::new("aB112233445566778899aabbccddeeff");
    assert_eq!(
        identity(valid).unwrap(),
        [
            0xab, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ]
    );
    let digits = "identity must be 32 hexadecimal digits";
    for (input, expected) in [
        (broken.as_os_str(), "expected UTF-8 argument"),
        (OsStr::new("1"), digits),
        (OsStr::new("+1111111111111111111111111111111"), digits),
        (
            OsStr::new("00000000000000000000000000000000"),
            "identity must be nonzero",
        ),
    ] {
        assert_eq!(identity(input).unwrap_err().to_string(), expected);
        for (stream, file) in [(input, valid), (valid, input)] {
            let error = enrollment(stream, file).expect_err("invalid identity accepted");
            assert_eq!(error.to_string(), expected);
        }
    }
    let e = enrollment(valid, OsStr::new("11111111111111111111111111111111")).unwrap();
    assert_eq!(e.stream_id, identity(valid).unwrap());
    assert_eq!(e.file_identity, [0x11; 16]);
    assert_eq!(
        identity(OsStr::new("00000000000000000000000000000001")).unwrap(),
        1_u128.to_be_bytes()
    );
    assert_eq!(
        identity(OsStr::new("ffffffffffffffffffffffffffffffff")).unwrap(),
        u128::MAX.to_be_bytes()
    );
}

#[test]
fn capture_command_refusals_preserve_the_source_and_existing_descriptor() {
    let dir = Directory::new();
    let primary = source(&dir);
    let missing = dir.0.join("missing");
    let image = dir.0.join("export");
    let descriptor = dir.0.join("existing-descriptor");
    let original = fs::read(&primary).unwrap();
    fs::write(&descriptor, b"descriptor sentinel").unwrap();
    let stream = hex(&[1; 16]);
    let capture = |source: &Path, stream: &str| {
        let mut args = vec![
            "--diagnostics=json".into(),
            "capture".into(),
            source.into(),
            stream.into(),
            image.clone().into(),
            descriptor.clone().into(),
        ];
        let settings = diagnostics::settings_from_args(diagnostics::App::Snapshot, &mut args);
        let (result, detail) = diagnostics::capture(settings, Phase::Arguments, || main(args));
        (
            result.unwrap_err(),
            detail.unwrap().json(settings).to_string(),
        )
    };
    let (error, report) = capture(&primary, "1");
    assert_eq!(error.to_string(), "identity must be 32 hexadecimal digits");
    assert!(report.contains(r#""phase":"arguments""#));
    assert!(!image.exists());

    let (error, report) = capture(&missing, &stream);
    assert_eq!(error.downcast_ref::<Error>(), Some(&Error::NotFound));
    assert!(report.contains(r#""phase":"storage_open","category":"engine","code":"NotFound""#));
    assert!(!image.exists());

    let (error, report) = capture(&primary, &stream);
    assert_eq!(error.downcast_ref::<Error>(), Some(&Error::AlreadyExists));
    assert!(
        report.contains(r#""phase":"storage_create","category":"engine","code":"AlreadyExists""#)
    );
    assert_eq!(fs::read(&descriptor).unwrap(), b"descriptor sentinel");
    assert_eq!(fs::read(&primary).unwrap(), original);
    let exported = Database::open_file(image, Limits::default()).unwrap();
    let revision = exported.snapshot().revision();
    let primary = Database::open_file(primary, Limits::default()).unwrap();
    let enrollment = Primary::new(&primary, [1; 16]).unwrap().enrollment();
    assert_eq!(
        Primary::new(&exported, [1; 16]).unwrap().enrollment(),
        enrollment
    );
    assert_eq!(revision, 4);
    assert_eq!(exported.retained_ids().unwrap(), [1]);
    assert_eq!(exported.retained_snapshot(1).unwrap().revision(), 2);
}

#[test]
fn capture_report_preserves_the_first_output_failure() {
    let dir = Directory::new();
    let prepared = prepare(
        &source(&dir),
        [1; 16],
        &dir.0.join("export"),
        Limits::default(),
    )
    .unwrap();
    let descriptor = prepared.export.descriptor();
    let enrollment = descriptor.enrollment;
    let local = format!(
        "local captured_revision=4 stream={} file_identity={}\n",
        hex(&enrollment.stream_id),
        hex(&enrollment.file_identity)
    );
    let complete = format!(
        "{local}local export_length={} export_digest={}\n",
        descriptor.length,
        hex(&descriptor.digest)
    );
    let settings = diagnostics::settings_from_args(
        diagnostics::App::Snapshot,
        &mut vec!["--diagnostics=json".into(), "capture".into()],
    );
    let check_failure =
        |error: AppResult<()>, detail: Option<diagnostics::Diagnostic>, kind, code| {
            assert_eq!(
                error
                    .unwrap_err()
                    .downcast_ref::<io::Error>()
                    .map(io::Error::kind),
                Some(kind)
            );
            assert!(
                detail
                    .unwrap()
                    .json(settings)
                    .to_string()
                    .contains(&format!(
                        r#""phase":"local_command","category":"io","code":"{code}""#
                    ))
            );
        };
    for (remaining_flushes, expected) in [(0, &local), (1, &complete)] {
        let mut output = FailingFlush {
            bytes: Vec::new(),
            remaining_flushes,
        };
        let (error, detail) = diagnostics::capture(settings, Phase::Arguments, || {
            report_capture(&prepared, &mut output)
        });
        check_failure(error, detail, io::ErrorKind::BrokenPipe, "broken_pipe");
        assert_eq!(output.bytes, expected.as_bytes());
    }
    let mut first_line = vec![0; local.len()];
    let (error, detail) = diagnostics::capture(settings, Phase::Arguments, || {
        report_capture(&prepared, &mut first_line.as_mut_slice())
    });
    check_failure(error, detail, io::ErrorKind::WriteZero, "other");
    assert_eq!(first_line, local.as_bytes());
    let mut output = Vec::new();
    report_capture(&prepared, &mut output).unwrap();
    assert_eq!(output, complete.as_bytes());
}

#[test]
fn offline_command_refusals_preserve_the_follower() {
    let dir = Directory::new();
    let (follower, enrollment, ack) = installed_follower(&dir);
    let path = dir.0.join("follower");
    let manifest = path.join("replica-manifest.wdb");
    let selected = path.join(format!(
        "replica-{}.wdb",
        follower.status().unwrap().selected_slot.unwrap()
    ));
    drop(follower);
    let original = [&manifest, &selected].map(|file| fs::read(file).unwrap());
    let stream = hex(&enrollment.stream_id);
    let file = hex(&enrollment.file_identity);
    let foreign = hex(&[2; 16]);
    let fail = |verb: &str, path: &Path, ids: &[&str], expected: &str, phase: &str| {
        let mut args = vec!["--diagnostics=json".into(), verb.into(), path.into()];
        args.extend(ids.iter().copied().map(std::ffi::OsString::from));
        let settings = diagnostics::settings_from_args(diagnostics::App::Snapshot, &mut args);
        let (result, detail) = diagnostics::capture(settings, Phase::Arguments, || main(args));
        assert_eq!(result.unwrap_err().to_string(), expected, "{verb}");
        let detail = detail.unwrap().json(settings).to_string();
        assert!(
            detail.contains(&format!(r#""phase":"{phase}""#)),
            "{detail}"
        );
    };
    let corrupt = dir.0.join("corrupt-source.wdb");
    fs::write(&corrupt, b"incomplete image").unwrap();
    fail(
        "describe",
        &corrupt,
        &["1"],
        "identity must be 32 hexadecimal digits",
        "arguments",
    );
    fail(
        "describe",
        &corrupt,
        &[&stream],
        "Corrupt",
        "storage_verify",
    );
    assert_eq!(fs::read(&corrupt).unwrap(), b"incomplete image");

    let zero = "00000000000000000000000000000000";
    for verb in [
        "follower-init",
        "status",
        "cleanup-inactive",
        "compact-manifest",
    ] {
        if cfg!(windows) && verb == "compact-manifest" {
            continue;
        }
        fail(
            verb,
            &path,
            &["1", &file],
            "identity must be 32 hexadecimal digits",
            "arguments",
        );
        fail(
            verb,
            &path,
            &[&stream, zero],
            "identity must be nonzero",
            "arguments",
        );
        if verb == "follower-init" {
            fail(
                verb,
                &path,
                &[&stream, &file],
                "AlreadyExists",
                "storage_create",
            );
        } else {
            fail(
                verb,
                &path,
                &[&foreign, &file],
                "ForeignStore",
                "storage_open",
            );
        }
        assert_eq!(
            [&manifest, &selected].map(|file| fs::read(file).unwrap()),
            original
        );
    }

    #[cfg(unix)]
    {
        let alias = path.join("manifest-alias");
        fs::hard_link(&manifest, &alias).unwrap();
        fail(
            "compact-manifest",
            &path,
            &[&stream, &file],
            "Invalid",
            "storage_maintenance",
        );
        assert_eq!(fs::read(&alias).unwrap(), original[0]);
        fs::remove_file(alias).unwrap();
    }
    assert_eq!(
        [&manifest, &selected].map(|file| fs::read(file).unwrap()),
        original
    );
    let reopened = Follower::open(&path, enrollment, Limits::default()).unwrap();
    check(&reopened, ack, 2);
}

#[cfg(unix)]
fn verify_manifest_status_failure(
    command: &str,
    phase: &str,
    call: impl FnOnce(&mut Vec<u8>) -> AppResult<()>,
) {
    let settings = diagnostics::settings_from_args(
        diagnostics::App::Snapshot,
        &mut vec!["--diagnostics=json".into(), command.into()],
    );
    let mut output = Vec::new();
    let (result, detail) = diagnostics::capture(settings, Phase::Arguments, || call(&mut output));
    assert_eq!(
        result.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::NotFound)
    );
    let detail = detail.unwrap().json(settings).to_string();
    assert!(
        detail.contains(&format!(
            r#""phase":"{phase}","category":"engine","code":"NotFound""#
        )),
        "{detail}"
    );
    assert!(output.is_empty());
}

#[cfg(unix)]
#[test]
fn manifest_status_failures_report_the_operation_phase() {
    use weekend_db::replication::MANIFEST_LIMIT_BYTES;

    let dir = Directory::new();
    let (follower, enrollment, ack) = installed_follower(&dir);
    let path = dir.0.join("follower");
    let manifest = path.join("replica-manifest.wdb");
    let hidden = path.join("temporarily-hidden-manifest");
    let selected = path.join(format!(
        "replica-{}.wdb",
        follower.status().unwrap().selected_slot.unwrap()
    ));
    drop(follower);
    let selected_bytes = fs::read(&selected).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&manifest)
        .unwrap()
        .set_len(MANIFEST_LIMIT_BYTES)
        .unwrap();
    let original = fs::read(&manifest).unwrap();
    let open = || Follower::open(&path, enrollment, Limits::default()).unwrap();

    let follower = open();
    let mut healthy = Vec::new();
    report_follower_status(&follower, &mut healthy).unwrap();
    assert!(
        String::from_utf8(healthy)
            .unwrap()
            .lines()
            .any(|line| line == ack_line(Some(ack)))
    );
    // Move only the private fixture name to force the native metadata error.
    fs::rename(&manifest, &hidden).unwrap();
    verify_manifest_status_failure("status", "storage_verify", |output| {
        report_follower_status(&follower, output)
    });
    verify_manifest_status_failure("compact-manifest", "storage_maintenance", |output| {
        compact_follower_with(
            follower,
            |_| panic!("compaction ran after the initial status failed"),
            output,
        )
    });
    fs::rename(&hidden, &manifest).unwrap();
    assert_eq!(fs::read(&manifest).unwrap(), original);

    verify_manifest_status_failure("compact-manifest", "storage_maintenance", |output| {
        compact_follower_with(
            open(),
            |follower| {
                let replacement = follower.compact_manifest()?;
                fs::rename(&manifest, &hidden).unwrap();
                Ok(replacement)
            },
            output,
        )
    });
    fs::rename(&hidden, &manifest).unwrap();
    assert!(fs::metadata(&manifest).unwrap().len() < MANIFEST_LIMIT_BYTES);
    assert_eq!(fs::read(&selected).unwrap(), selected_bytes);
    check(&open(), ack, 2);
}

#[test]
fn transfer_ceiling_composes_with_exchange_count() {
    for (args, expected) in [
        (vec![], Some((usize::MAX, 64 << 20))),
        (
            vec!["--max-transfer-bytes", "1073741824", "--max-exchanges", "2"],
            Some((2, 1 << 30)),
        ),
        (
            vec!["--max-exchanges", "2", "--max-transfer-bytes", "20480"],
            Some((2, 20480)),
        ),
        (vec!["--max-transfer-bytes", "20479"], None),
        (
            vec!["--max-transfer-bytes", "1073741825"],
            Some((usize::MAX, 1_073_741_825)),
        ),
        (vec!["--max-transfer-bytes", "2305843009213693952"], None),
        (
            vec![
                "--max-transfer-bytes",
                "20480",
                "--max-transfer-bytes",
                "20480",
            ],
            None,
        ),
    ] {
        let args = args
            .into_iter()
            .map(std::ffi::OsString::from)
            .collect::<Vec<_>>();
        let actual = transfer_option(&args).and_then(|(rest, n)| {
            Ok((option(rest, "--max-exchanges", usize::MAX, usize::MAX)?, n))
        });
        assert_eq!(actual.ok(), expected);
    }
}

#[test]
fn transfer_options_distinguish_encoding_numeric_range_and_usage_errors() {
    use std::{ffi::OsString, num::ParseIntError};
    let transfer = OsString::from("--max-transfer-bytes");
    let attempts = OsString::from("--attempts");
    for value in [
        invalid_native_argument(),
        "no-number".into(),
        "18446744073709551616".into(),
    ] {
        let args = [transfer.clone(), value.clone()];
        let transfer_error = transfer_option(&args).unwrap_err();
        let count_error =
            option(&[attempts.clone(), value.clone()], "--attempts", 2, 3).unwrap_err();
        for error in [transfer_error, count_error] {
            if value.to_str().is_some() {
                assert!(error.downcast_ref::<ParseIntError>().is_some());
            } else {
                assert_eq!(error.to_string(), "expected UTF-8 argument");
            }
        }
    }
    assert_eq!(option(&[], "--attempts", 2, 3).unwrap(), 2);
    assert_eq!(
        option(&[attempts, "3".into()], "--attempts", 2, 3).unwrap(),
        3
    );
    assert_eq!(
        option(&["--other".into(), "3".into()], "--attempts", 2, 3)
            .unwrap_err()
            .to_string(),
        USAGE
    );
    let maximum = weekend_db::replication::MAX_TRANSFER_BYTES;
    for n in [weekend_db::storage::APPEND_START as u64, maximum] {
        let args = [transfer.clone(), n.to_string().into()];
        assert_eq!(transfer_option(&args).unwrap(), (&args[2..], n));
    }
}

#[test]
fn cli_cleanup_refusal_and_keygen_dispatch_preserve_existing_files() {
    let dir = Directory::new();
    let credentials = dir.0.join("credentials");
    let keygen = main(vec!["keygen".into(), credentials.clone().into()]);
    #[cfg(unix)]
    {
        keygen.unwrap();
        let cert = fs::read(credentials.join("cert.der")).unwrap();
        assert!(main(vec!["unknown".into(), credentials.clone().into()]).is_err());
        assert_eq!(fs::read(credentials.join("cert.der")).unwrap(), cert);
    }
    #[cfg(windows)]
    {
        assert!(
            keygen
                .unwrap_err()
                .to_string()
                .contains("keygen requires Unix private-file modes")
        );
        assert!(!credentials.exists());
    }
    let (follower, enrollment, ack) = installed_follower(&dir);
    let status = follower.status().unwrap();
    let follower_dir = dir.0.join("follower");
    let inactive = follower_dir.join(format!("replica-{}.wdb", 1 - status.selected_slot.unwrap()));
    drop(follower);
    if inactive.exists() {
        fs::remove_file(&inactive).unwrap();
    }
    fs::create_dir(&inactive).unwrap();
    let cleanup = || {
        main(vec![
            "cleanup-inactive".into(),
            follower_dir.clone().into(),
            hex(&enrollment.stream_id).into(),
            hex(&enrollment.file_identity).into(),
        ])
    };
    assert_eq!(
        cleanup().unwrap_err().downcast_ref::<Error>(),
        Some(&Error::Invalid)
    );
    assert!(inactive.is_dir());
    fs::remove_dir(&inactive).unwrap();
    cleanup().unwrap();
    let reopened = Follower::open(&follower_dir, enrollment, Limits::default()).unwrap();
    assert_eq!(reopened.progress(), Ok(Some(ack)));
}

#[test]
fn receipt_lines_and_first_write_errors_preserve_the_local_follower_distinction() {
    assert_eq!(ack_line(None), "follower empty");
    let ack = DurableAck {
        stream_id: [10; 16],
        revision: 17,
        digest: [255; 32],
    };
    assert_eq!(
        ack_line(Some(ack)),
        format!(
            "follower durable_revision=17 stream={} digest={}",
            "0a".repeat(16),
            "ff".repeat(32)
        )
    );
    let dir = Directory::new();
    let prepared = prepare(
        &source(&dir),
        [1; 16],
        &dir.0.join("export"),
        Limits::default(),
    )
    .unwrap();
    for error in [
        announce(&prepared, &mut [].as_mut_slice()).unwrap_err(),
        write_report(&mut [].as_mut_slice(), format_args!("status")).unwrap_err(),
    ] {
        assert_eq!(
            error.downcast_ref::<io::Error>().map(io::Error::kind),
            Some(io::ErrorKind::WriteZero)
        );
    }
}

#[test]
fn unrecognized_verb_of_each_arity_and_malformed_transfer_fail_before_io() {
    let dir = Directory::new();
    for arity in 0..=10 {
        let mut args = vec![dir.0.clone().into_os_string(); arity];
        if let Some(verb) = args.first_mut() {
            *verb = "unknown".into();
        }
        assert_eq!(main(args).unwrap_err().to_string(), USAGE, "arity {arity}");
    }
    let mut args: Vec<_> = [
        "serve",
        "",
        "01010101010101010101010101010101",
        "02020202020202020202020202020202",
        "127.0.0.1:0",
        "",
        "",
        "--max-transfer-bytes",
        "oops",
    ]
    .into_iter()
    .map(std::ffi::OsString::from)
    .collect();
    for index in [1, 5, 6] {
        args[index] = dir.0.clone().into_os_string();
    }
    assert!(
        main(args)
            .unwrap_err()
            .downcast_ref::<std::num::ParseIntError>()
            .is_some()
    );
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
}

#[test]
fn identity_decodes_every_ascii_digit_at_every_nibble_position() {
    for position in 0..32 {
        for byte in 0..=127 {
            let mut input = [b'1'; 32];
            input[position] = byte;
            let input = std::str::from_utf8(&input).unwrap();
            let actual = identity(OsStr::new(input));
            let digit = match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                b'A'..=b'F' => byte - b'A' + 10,
                _ => {
                    assert_eq!(
                        actual.unwrap_err().to_string(),
                        "identity must be 32 hexadecimal digits",
                        "position {position}, byte {byte}"
                    );
                    continue;
                }
            };
            let mut expected = [0x11; 16];
            expected[position / 2] = if position % 2 == 0 {
                digit << 4 | 1
            } else {
                0x10 | digit
            };
            assert_eq!(
                actual.unwrap(),
                expected,
                "position {position}, byte {byte}"
            );
        }
    }
}

#[test]
fn cli_transfer_range_agrees_with_the_native_follower_at_both_edges() {
    let dir = Directory::new();
    let enrollment = Enrollment {
        stream_id: [1; 16],
        file_identity: [2; 16],
    };
    let mut follower = follower(&dir, enrollment);
    let minimum = weekend_db::storage::APPEND_START as u64;
    let maximum = weekend_db::replication::MAX_TRANSFER_BYTES;
    for (bytes, accepted) in [
        (0, false),
        (minimum - 1, false),
        (minimum, true),
        (minimum + 1, true),
        (64 << 20, true),
        (maximum - 1, true),
        (maximum, true),
        (maximum + 1, false),
        (u64::MAX, false),
    ] {
        let args = ["--max-transfer-bytes".into(), bytes.to_string().into()];
        let parsed = transfer_option(&args);
        let applied = follower.set_max_transfer_bytes(bytes);
        if accepted {
            assert_eq!(parsed.unwrap(), (&args[2..], bytes));
            assert_eq!(applied, Ok(()));
        } else {
            assert_eq!(parsed.unwrap_err().to_string(), "option outside bounds");
            assert_eq!(applied, Err(Error::Invalid));
        }
    }
    assert_eq!(follower.progress().unwrap(), None);
    drop(follower);
    let reopened = Follower::open(dir.0.join("follower"), enrollment, Limits::default()).unwrap();
    assert_eq!(reopened.progress().unwrap(), None);
}

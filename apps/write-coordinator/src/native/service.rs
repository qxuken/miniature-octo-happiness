use super::stop::{Stop, wait_for_connection};
use super::{AppResult, Profile, Secret, TIMEOUT, protocol, read_line, time_remaining};
use std::{
    io::{self, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread::{self, ScopedJoinHandle},
    time::Instant,
};
use weekend_db::{Database, Limits, Result as DbResult};

const MAX_CONNECTIONS: usize = 8;
const MAX_QUEUED_COMMANDS: usize = 8;

struct StopOnExit<'a>(&'a AtomicBool);
impl Drop for StopOnExit<'_> {
    fn drop(&mut self) {
        self.0.store(true, Relaxed);
    }
}

struct Request {
    command: String,
    deadline: Instant,
    admitted: SyncSender<Receiver<String>>,
}

fn dispatch_requests(
    requests: Receiver<Request>,
    stopping: &AtomicBool,
    mut dispatch: impl FnMut(&str) -> DbResult<String>,
) {
    for request in requests {
        if stopping.load(Relaxed) {
            break;
        }
        if Instant::now() >= request.deadline {
            continue;
        }
        let (respond, response) = mpsc::sync_channel(1);
        if request.admitted.send(response).is_err() {
            continue;
        }
        let reply = dispatch(&request.command).unwrap_or_else(|error| format!("error {error}"));
        let _ = respond.send(reply);
    }
}

fn reap_connections(connections: &mut Vec<ScopedJoinHandle<'_, ()>>) -> io::Result<()> {
    while let Some(finished) = connections.iter().position(|worker| worker.is_finished()) {
        connections
            .swap_remove(finished)
            .join()
            .map_err(|_| io::Error::other("coordinator connection worker panicked"))?;
    }
    Ok(())
}

pub(super) fn serve(
    path: &Path,
    address: SocketAddr,
    secret: Option<Secret>,
    profile: Profile,
) -> AppResult<()> {
    serve_with(path, address, secret, profile, Stop::register, |listener| {
        listener.set_nonblocking(true)
    })
}

fn serve_with(
    path: &Path,
    address: SocketAddr,
    secret: Option<Secret>,
    profile: Profile,
    register_stop: impl FnOnce() -> io::Result<Stop>,
    configure_listener: impl FnOnce(&TcpListener) -> io::Result<()>,
) -> AppResult<()> {
    let stop = register_stop()?;
    let stopping = stop.requested();
    let mut db = Database::open_file(path, Limits::default())?;
    let dispatch: fn(&mut Database, &str) -> DbResult<String> = match profile {
        Profile::Legacy => {
            protocol::state(&db)?;
            protocol::handle
        }
        Profile::Sequenced => {
            protocol::sequenced::admit(&db)?;
            protocol::sequenced::handle
        }
    };
    let listener = TcpListener::bind(address)?;
    configure_listener(&listener)?;
    let secret = secret.as_ref();
    let notices = super::notices::Notices::stderr();
    thread::scope(|scope| {
        serve_workers(
            listener,
            stopping,
            move |pending| {
                thread::Builder::new()
                    .name("coordinator-database".into())
                    .spawn_scoped(scope, move || {
                        let _stop_on_exit = StopOnExit(stopping);
                        dispatch_requests(pending, stopping, |command| dispatch(&mut db, command));
                    })
            },
            |listener, requests, connections| {
                writeln!(io::stdout().lock(), "ready {}", listener.local_addr()?)?;
                serve_connections(
                    connections,
                    || {
                        next_connection(
                            stopping,
                            || wait_for_connection(listener),
                            || listener.accept().map(|(stream, _)| stream),
                        )
                    },
                    |stream| refuse_busy(stream, |stream| stream.set_nonblocking(true)),
                    |stream, deadline| {
                        let requests = requests.clone();
                        let notices = &notices;
                        thread::Builder::new()
                            .name("coordinator-connection".into())
                            .spawn_scoped(scope, move || {
                                report_connection(
                                    serve_connection(stream, deadline, secret, &requests),
                                    |error| {
                                        notices.report(connection_notice(error, notices.dropped()))
                                    },
                                );
                            })
                    },
                )
            },
        )
    })
}

fn serve_workers<'scope>(
    listener: TcpListener,
    stopping: &AtomicBool,
    start_database: impl FnOnce(Receiver<Request>) -> io::Result<ScopedJoinHandle<'scope, ()>>,
    listen: impl FnOnce(
        &TcpListener,
        &SyncSender<Request>,
        &mut Vec<ScopedJoinHandle<'scope, ()>>,
    ) -> AppResult<()>,
) -> AppResult<()> {
    let (requests, pending) = mpsc::sync_channel(MAX_QUEUED_COMMANDS);
    let database = start_database(pending)?;
    let mut connections = Vec::with_capacity(MAX_CONNECTIONS);
    let result = listen(&listener, &requests, &mut connections);
    stopping.store(true, Relaxed);
    drop(listener);
    drop(requests);
    join_workers(connections.into_iter().chain([database]), result)
}

fn serve_connections<'scope, T>(
    connections: &mut Vec<ScopedJoinHandle<'scope, ()>>,
    mut next: impl FnMut() -> io::Result<Option<T>>,
    mut refuse: impl FnMut(T),
    mut start_connection: impl FnMut(T, Instant) -> io::Result<ScopedJoinHandle<'scope, ()>>,
) -> AppResult<()> {
    while let Some(stream) = next()? {
        let deadline = Instant::now() + TIMEOUT;
        reap_connections(connections)?;
        if connections.len() == MAX_CONNECTIONS {
            refuse(stream);
            continue;
        }
        connections.push(start_connection(stream, deadline)?);
    }
    Ok(())
}

fn refuse_busy<W: Write>(mut stream: W, set_nonblocking: impl FnOnce(&W) -> io::Result<()>) {
    // Saturation must never make the listener wait on the peer.
    if set_nonblocking(&stream).is_ok() {
        let _ = stream.write_all(b"error Busy\n");
    }
}

fn connection_notice(error: io::Error, dropped: usize) -> String {
    if dropped == 0 {
        format!("client connection: {error}\n")
    } else {
        format!("client connection: {error} (notices dropped={dropped})\n")
    }
}

fn report_connection(result: io::Result<()>, report: impl FnOnce(io::Error)) {
    if let Err(error) = result {
        report(error);
    }
}

fn serve_connection(
    stream: TcpStream,
    deadline: Instant,
    secret: Option<&Secret>,
    requests: &SyncSender<Request>,
) -> io::Result<()> {
    serve_connection_with(
        stream,
        deadline,
        secret,
        requests,
        |stream| stream.set_nonblocking(false),
        |stream| stream.set_write_timeout(Some(TIMEOUT)),
        read_line,
    )
}

fn serve_connection_with<W: Write>(
    mut stream: W,
    deadline: Instant,
    secret: Option<&Secret>,
    requests: &SyncSender<Request>,
    set_blocking: impl FnOnce(&W) -> io::Result<()>,
    set_timeout: impl FnOnce(&W) -> io::Result<()>,
    read_request: impl FnOnce(&W, Instant) -> io::Result<String>,
) -> io::Result<()> {
    set_blocking(&stream)?;
    set_timeout(&stream)?;
    let request = read_request(&stream, deadline)?;
    let command = match secret {
        Some(secret) => secret.authorize(&request),
        None => Some(request.as_str()),
    };
    let Some(command) = command else {
        return stream.write_all(b"error Unauthorized\n");
    };
    let (admitted, start) = mpsc::sync_channel(1);
    let request = Request {
        command: command.to_owned(),
        deadline,
        admitted,
    };
    match requests.try_send(request) {
        Ok(()) => {}
        Err(TrySendError::Full(_)) => return stream.write_all(b"error Busy\n"),
        Err(TrySendError::Disconnected(_)) => return Err(io::ErrorKind::BrokenPipe.into()),
    }
    let response = start
        .recv_timeout(time_remaining(deadline)?)
        .map_err(|error| match error {
            mpsc::RecvTimeoutError::Timeout => io::ErrorKind::TimedOut,
            mpsc::RecvTimeoutError::Disconnected => io::ErrorKind::ConnectionAborted,
        })?;
    // Once dispatched, a storage operation can finish after the client deadline.
    let reply = response
        .recv()
        .map_err(|_| io::ErrorKind::ConnectionAborted)?;
    stream.write_all(format!("{reply}\n").as_bytes())
}

fn next_connection<T>(
    stopping: &AtomicBool,
    mut wait: impl FnMut() -> io::Result<bool>,
    mut accept: impl FnMut() -> io::Result<T>,
) -> io::Result<Option<T>> {
    while !stopping.load(Relaxed) {
        match wait() {
            Ok(true) => {}
            Ok(false) => continue,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
        if stopping.load(Relaxed) {
            break;
        }
        match accept() {
            Ok(connection) => return Ok(Some(connection)),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

fn join_workers<'a>(
    workers: impl IntoIterator<Item = ScopedJoinHandle<'a, ()>>,
    mut result: AppResult<()>,
) -> AppResult<()> {
    for worker in workers {
        if worker.join().is_err() && result.is_ok() {
            result = Err(io::Error::other("coordinator worker panicked during shutdown").into());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::io::{BufRead, BufReader, Read};
    use std::sync::mpsc::TryRecvError;
    use std::time::Duration;

    fn wait_for_worker(worker: &ScopedJoinHandle<'_, ()>) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !worker.is_finished() {
            assert!(Instant::now() < deadline, "worker did not finish");
            thread::yield_now();
        }
    }

    #[test]
    fn startup_preserves_registration_and_listener_setup_failures() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "coordinator-startup-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("coordinator.db");
        let address = SocketAddr::from(([127, 0, 0, 1], 0));
        let error = serve_with(
            &path,
            address,
            None,
            Profile::Legacy,
            || {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "fixture stop registration",
                ))
            },
            |_| panic!("listener configured after stop registration failed"),
        )
        .unwrap_err();
        assert_eq!(
            error.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(error.to_string(), "fixture stop registration");
        assert!(!path.exists());

        let database = Database::create_file(&path, Limits::default()).unwrap();
        super::super::initialize_legacy(&database).unwrap();
        drop(database);
        let image = fs::read(&path).unwrap();
        let bound = Cell::new(None);
        let error = serve_with(
            &path,
            address,
            None,
            Profile::Legacy,
            Stop::register,
            |listener| {
                bound.set(Some(listener.local_addr().unwrap()));
                Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "fixture listener mode",
                ))
            },
        )
        .unwrap_err();
        assert_eq!(
            error.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::Unsupported
        );
        assert_eq!(error.to_string(), "fixture listener mode");
        drop(TcpListener::bind(bound.get().unwrap()).unwrap());
        let reopened = Database::open_file(&path, Limits::default()).unwrap();
        assert_eq!(protocol::state(&reopened), Ok((2, 0)));
        drop(reopened);
        assert_eq!(fs::read(&path).unwrap(), image);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn database_launch_failure_closes_listener_and_queue() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let stopping = AtomicBool::new(false);
        let pending = RefCell::new(None);
        let error = serve_workers(
            listener,
            &stopping,
            |receiver| {
                pending.replace(Some(receiver));
                Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "fixture database launch",
                ))
            },
            |_, _, _| panic!("listener ran after database launch failed"),
        )
        .unwrap_err();
        assert_eq!(
            error.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(error.to_string(), "fixture database launch");
        assert!(matches!(
            pending.into_inner().unwrap().try_recv(),
            Err(TryRecvError::Disconnected)
        ));
        drop(TcpListener::bind(address).unwrap());
    }

    #[test]
    fn listener_failures_join_live_workers_and_preserve_the_error() {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Stage {
            Accept,
            Reap,
            Launch,
        }

        for (failure, kind, diagnostic) in [
            (
                Stage::Accept,
                io::ErrorKind::ConnectionAborted,
                "fixture accept",
            ),
            (
                Stage::Reap,
                io::ErrorKind::Other,
                "coordinator connection worker panicked",
            ),
            (
                Stage::Launch,
                io::ErrorKind::WouldBlock,
                "fixture connection launch",
            ),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let stopping = AtomicBool::new(false);
            let database_finished = AtomicBool::new(false);
            let connection_finished = AtomicBool::new(false);
            let launches = Cell::new(0);
            thread::scope(|scope| {
                let error = serve_workers(
                    listener,
                    &stopping,
                    |pending| {
                        let database_finished = &database_finished;
                        let stopping = &stopping;
                        Ok(scope.spawn(move || {
                            assert!(matches!(
                                pending.recv_timeout(TIMEOUT),
                                Err(mpsc::RecvTimeoutError::Disconnected)
                            ));
                            assert!(stopping.load(Relaxed));
                            database_finished.store(true, Relaxed);
                        }))
                    },
                    |_, _, workers| {
                        workers.push(scope.spawn(|| {
                            let deadline = Instant::now() + Duration::from_secs(15);
                            while !stopping.load(Relaxed) {
                                assert!(
                                    Instant::now() < deadline,
                                    "listener did not request shutdown"
                                );
                                thread::yield_now();
                            }
                            connection_finished.store(true, Relaxed);
                        }));
                        if failure == Stage::Reap {
                            let worker = scope.spawn(|| panic!("fixture connection worker"));
                            wait_for_worker(&worker);
                            workers.push(worker);
                        }
                        serve_connections(
                            workers,
                            || {
                                if failure == Stage::Accept {
                                    Err(io::Error::new(
                                        io::ErrorKind::ConnectionAborted,
                                        "fixture accept",
                                    ))
                                } else {
                                    Ok(Some(()))
                                }
                            },
                            |_| panic!("fixture did not fill the connection capacity"),
                            |(), _| {
                                launches.set(launches.get() + 1);
                                Err(io::Error::new(
                                    io::ErrorKind::WouldBlock,
                                    "fixture connection launch",
                                ))
                            },
                        )
                    },
                )
                .unwrap_err();
                assert_eq!(error.downcast_ref::<io::Error>().unwrap().kind(), kind);
                assert_eq!(error.to_string(), diagnostic);
                assert!(database_finished.load(Relaxed));
                assert!(connection_finished.load(Relaxed));
            });
            assert_eq!(launches.get(), usize::from(failure == Stage::Launch));
            drop(TcpListener::bind(address).unwrap());
        }
    }

    #[test]
    fn saturation_sends_a_reply_only_after_nonblocking_is_enabled() {
        let mut bytes = Vec::new();
        refuse_busy(&mut bytes, |_| Err(io::ErrorKind::Unsupported.into()));
        assert!(bytes.is_empty());
        refuse_busy(&mut bytes, |_| Ok(()));
        assert_eq!(bytes, b"error Busy\n");
    }

    #[test]
    fn connection_reporting_preserves_failure_and_stays_quiet_on_success() {
        assert_eq!(
            connection_notice(io::Error::other("closed"), 0),
            "client connection: closed\n"
        );
        assert_eq!(
            connection_notice(io::Error::other("closed"), 1),
            "client connection: closed (notices dropped=1)\n"
        );
        report_connection(Ok(()), |_| {
            panic!("successful connection produced a diagnostic")
        });
        let mut observed = None;
        report_connection(
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "fixture malformed frame",
            )),
            |error| observed = Some((error.kind(), error.to_string())),
        );
        assert_eq!(
            observed,
            Some((io::ErrorKind::InvalidData, "fixture malformed frame".into()))
        );
    }

    #[test]
    fn connection_setup_failures_leave_the_queue_empty() {
        let (requests, pending) = mpsc::sync_channel(1);
        for blocking_fails in [true, false] {
            let expected = if blocking_fails {
                "fixture blocking mode"
            } else {
                "fixture write timeout"
            };
            let mut bytes = Vec::new();
            let error = serve_connection_with(
                &mut bytes,
                Instant::now() + TIMEOUT,
                None,
                &requests,
                |_| {
                    if blocking_fails {
                        Err(io::Error::new(io::ErrorKind::Unsupported, expected))
                    } else {
                        Ok(())
                    }
                },
                |_| {
                    assert!(
                        !blocking_fails,
                        "write timeout followed failed blocking mode"
                    );
                    Err(io::Error::new(io::ErrorKind::Unsupported, expected))
                },
                |_, _| panic!("request read after failed socket configuration"),
            )
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Unsupported);
            assert_eq!(error.to_string(), expected);
            assert!(bytes.is_empty());
            assert!(matches!(pending.try_recv(), Err(TryRecvError::Empty)));
        }
    }

    #[test]
    fn deadline_expiring_after_framing_disconnects_pending_admission() {
        let (requests, pending) = mpsc::sync_channel(1);
        let deadline = Instant::now();
        let mut bytes = Vec::new();
        let error = serve_connection_with(
            &mut bytes,
            deadline,
            None,
            &requests,
            |_| Ok(()),
            |_| Ok(()),
            |_, supplied| {
                assert_eq!(supplied, deadline);
                Ok("get".into())
            },
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert_eq!(error.to_string(), "coordinator deadline exceeded");
        assert!(bytes.is_empty());
        let request = pending.try_recv().unwrap();
        assert_eq!(request.command, "get");
        assert_eq!(request.deadline, deadline);
        let (_, reply) = mpsc::sync_channel(1);
        assert!(matches!(
            request.admitted.try_send(reply),
            Err(TrySendError::Disconnected(_))
        ));
    }

    #[test]
    fn a_released_connection_slot_can_be_reused() {
        thread::scope(|scope| {
            let (release, resume) = mpsc::channel();
            let live = scope.spawn(move || {
                let _ = resume.recv_timeout(Duration::from_secs(15));
            });
            let first = scope.spawn(|| {});
            let second = scope.spawn(|| {});
            wait_for_worker(&first);
            wait_for_worker(&second);
            let mut connections = vec![first, live, second];
            reap_connections(&mut connections).unwrap();
            assert_eq!(connections.len(), 1);
            assert!(!connections[0].is_finished());
            release.send(()).unwrap();
            wait_for_worker(&connections[0]);
            reap_connections(&mut connections).unwrap();
            assert!(connections.is_empty());
        });
    }

    #[test]
    fn reap_reports_a_panicked_connection_worker() {
        thread::scope(|scope| {
            let worker = scope.spawn(|| panic!("connection test worker"));
            wait_for_worker(&worker);
            let mut workers = vec![worker];
            let error = reap_connections(&mut workers).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Other);
            assert_eq!(error.to_string(), "coordinator connection worker panicked");
            assert!(workers.is_empty());
        });
    }

    #[test]
    fn readiness_and_accept_retry_only_their_transient_outcomes() {
        use io::ErrorKind::{Interrupted, WouldBlock};

        enum Step {
            Wait(io::Result<bool>),
            Accept(io::Result<u8>),
        }
        let schedule = RefCell::new(
            [
                Step::Wait(Ok(false)),
                Step::Wait(Err(Interrupted.into())),
                Step::Wait(Ok(true)),
                Step::Accept(Err(WouldBlock.into())),
                Step::Wait(Ok(true)),
                Step::Accept(Err(Interrupted.into())),
                Step::Wait(Ok(true)),
                Step::Accept(Ok(42)),
            ]
            .into_iter(),
        );
        let stopping = AtomicBool::new(false);
        let connection = next_connection(
            &stopping,
            || match schedule.borrow_mut().next().expect("extra readiness wait") {
                Step::Wait(result) => result,
                Step::Accept(_) => panic!("accept must follow readiness"),
            },
            || match schedule.borrow_mut().next().expect("extra accept") {
                Step::Accept(result) => result,
                Step::Wait(_) => panic!("accept before readiness"),
            },
        );
        assert_eq!(connection.unwrap(), Some(42));
        assert!(schedule.borrow_mut().next().is_none());

        let error = next_connection::<u8>(
            &stopping,
            || Err(io::Error::new(WouldBlock, "readiness refusal")),
            || panic!("readiness failure must not accept"),
        )
        .unwrap_err();
        assert_eq!(error.kind(), WouldBlock);
        assert_eq!(error.to_string(), "readiness refusal");

        let error = next_connection::<u8>(
            &stopping,
            || Ok(true),
            || {
                Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "accept refusal",
                ))
            },
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::ConnectionAborted);
        assert_eq!(error.to_string(), "accept refusal");
    }

    #[test]
    fn stopping_before_wait_or_after_readiness_avoids_accept() {
        for stop_during_wait in [false, true] {
            let stopping = AtomicBool::new(!stop_during_wait);
            let mut waits = 0;
            let connection = next_connection::<u8>(
                &stopping,
                || {
                    waits += 1;
                    stopping.store(true, Relaxed);
                    Ok(true)
                },
                || panic!("shutdown must not accept another client"),
            );
            assert_eq!(connection.unwrap(), None);
            assert_eq!(waits, usize::from(stop_during_wait));
        }
    }

    #[test]
    fn worker_joins_preserve_the_first_service_error() {
        for (panics, prior_failure, expected) in [
            (false, false, None),
            (
                true,
                false,
                Some("coordinator worker panicked during shutdown"),
            ),
            (false, true, Some("earlier service error")),
            (true, true, Some("earlier service error")),
        ] {
            let survivor_finished = AtomicBool::new(false);
            thread::scope(|scope| {
                let first = scope.spawn(move || assert!(!panics, "worker fixture panic"));
                let last = scope.spawn(|| survivor_finished.store(true, Relaxed));
                let previous: AppResult<()> = if prior_failure {
                    Err(io::Error::new(io::ErrorKind::BrokenPipe, "earlier service error").into())
                } else {
                    Ok(())
                };
                let actual = join_workers([first, last], previous);
                assert!(survivor_finished.load(Relaxed));
                assert_eq!(
                    actual
                        .as_ref()
                        .err()
                        .map(|error| error.to_string())
                        .as_deref(),
                    expected
                );
                if prior_failure {
                    assert_eq!(
                        actual
                            .unwrap_err()
                            .downcast_ref::<io::Error>()
                            .unwrap()
                            .kind(),
                        io::ErrorKind::BrokenPipe
                    );
                }
            });
        }
    }

    #[test]
    fn connection_rejects_bad_input_or_expiry_before_dispatch() {
        use std::net::Shutdown;

        let secret = Secret([b'a'; 64]);
        for (line, expired, expected) in [
            (b"get".as_slice(), false, Some(io::ErrorKind::InvalidData)),
            (b"get\n".as_slice(), true, Some(io::ErrorKind::TimedOut)),
            (b"get\n".as_slice(), false, None),
        ] {
            let (requests, pending) = mpsc::sync_channel(1);
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
            peer.set_read_timeout(Some(TIMEOUT)).unwrap();
            peer.write_all(line).unwrap();
            peer.shutdown(Shutdown::Write).unwrap();
            let (socket, _) = listener.accept().unwrap();
            let deadline = Instant::now() + if expired { Duration::ZERO } else { TIMEOUT };
            let result = serve_connection(socket, deadline, Some(&secret), &requests);
            let mut reply = String::new();
            match peer.read_to_string(&mut reply) {
                Ok(_) => {}
                Err(error) if expired && error.kind() == io::ErrorKind::ConnectionReset => {}
                Err(error) => panic!("unexpected peer read result: {error}"),
            }
            if let Some(kind) = expected {
                assert_eq!(result.unwrap_err().kind(), kind);
                assert!(reply.is_empty());
            } else {
                result.unwrap();
                assert_eq!(reply, "error Unauthorized\n");
            }
            assert!(matches!(pending.try_recv(), Err(TryRecvError::Empty)));
        }
    }

    #[test]
    fn a_full_dispatch_queue_rejects_a_complete_request() {
        let (requests, pending) = mpsc::sync_channel(MAX_QUEUED_COMMANDS);
        for _ in 0..MAX_QUEUED_COMMANDS {
            let (admitted, _) = mpsc::sync_channel(1);
            assert!(
                requests
                    .try_send(Request {
                        command: "queued".into(),
                        deadline: Instant::now(),
                        admitted,
                    })
                    .is_ok()
            );
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        peer.set_read_timeout(Some(TIMEOUT)).unwrap();
        peer.write_all(b"get\n").unwrap();
        let (connection, _) = listener.accept().unwrap();
        serve_connection(connection, Instant::now() + TIMEOUT, None, &requests).unwrap();
        let mut reply = String::new();
        BufReader::new(peer).read_line(&mut reply).unwrap();
        assert_eq!(reply, "error Busy\n");
        assert_eq!(
            pending.try_iter().filter(|r| r.command == "queued").count(),
            MAX_QUEUED_COMMANDS
        );
    }

    #[test]
    fn connection_handoff_preserves_failure_and_reply_boundaries() {
        enum Handoff {
            QueueClosed,
            AdmissionClosed,
            AdmissionExpired,
            ReplyClosed,
            Reply,
        }

        for (handoff, expected) in [
            (Handoff::QueueClosed, Some(io::ErrorKind::BrokenPipe)),
            (
                Handoff::AdmissionClosed,
                Some(io::ErrorKind::ConnectionAborted),
            ),
            (Handoff::AdmissionExpired, Some(io::ErrorKind::TimedOut)),
            (Handoff::ReplyClosed, Some(io::ErrorKind::ConnectionAborted)),
            (Handoff::Reply, None),
        ] {
            let (requests, pending) = mpsc::sync_channel(1);
            let pending = (!matches!(handoff, Handoff::QueueClosed)).then_some(pending);
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
            peer.set_read_timeout(Some(TIMEOUT)).unwrap();
            peer.write_all(b"get\n").unwrap();
            let (connection, _) = listener.accept().unwrap();

            let result = thread::scope(|scope| {
                let worker = scope.spawn(|| {
                    serve_connection(connection, Instant::now() + TIMEOUT, None, &requests)
                });
                let held_admission = pending.and_then(|pending| {
                    let request = pending.recv_timeout(TIMEOUT).unwrap();
                    assert_eq!(request.command, "get");
                    match handoff {
                        Handoff::QueueClosed => unreachable!(),
                        Handoff::AdmissionClosed => None,
                        Handoff::AdmissionExpired => Some(request.admitted),
                        Handoff::ReplyClosed | Handoff::Reply => {
                            let (respond, response) = mpsc::sync_channel(1);
                            request.admitted.send(response).unwrap();
                            if matches!(handoff, Handoff::Reply) {
                                respond.send("value 2 0".into()).unwrap();
                            }
                            None
                        }
                    }
                });
                let result = worker.join().unwrap();
                drop(held_admission);
                result
            });

            let mut peer = BufReader::new(peer);
            let mut reply = String::new();
            if let Some(kind) = expected {
                assert_eq!(result.unwrap_err().kind(), kind);
                match peer.read_line(&mut reply) {
                    Ok(0) => {}
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted
                        ) => {}
                    result => panic!("failed handoff returned a reply: {result:?}"),
                }
                assert!(reply.is_empty());
            } else {
                result.unwrap();
                peer.read_to_string(&mut reply).unwrap();
                assert_eq!(reply, "value 2 0\n");
            }
        }
    }

    #[test]
    fn expired_queued_commands_are_skipped_before_dispatch() {
        let (requests, pending) = mpsc::sync_channel(MAX_QUEUED_COMMANDS);
        let (started, in_progress) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let mut db = Database::new().unwrap();
        protocol::sequenced::initialize(&db).unwrap();
        let wait = Duration::from_secs(5);
        let stopping = AtomicBool::new(false);
        thread::scope(|scope| {
            let enqueue = |command: &str, deadline| {
                let (admitted, start) = mpsc::sync_channel(1);
                requests
                    .send(Request {
                        command: command.to_owned(),
                        deadline,
                        admitted,
                    })
                    .unwrap();
                start
            };
            let database = &mut db;
            let stopping = &stopping;
            let worker = scope.spawn(move || {
                dispatch_requests(pending, stopping, |command| {
                    if command == "set-seq 0 1 3 11" {
                        started.send(()).unwrap();
                        resume.recv_timeout(wait).unwrap();
                    }
                    protocol::sequenced::handle(database, command)
                });
            });
            let first = enqueue("set-seq 0 1 3 11", Instant::now() + wait);
            in_progress.recv_timeout(wait).unwrap();
            let expired = enqueue("set-seq 1 1 4 99", Instant::now());
            drop(enqueue("set-seq 3 1 4 77", Instant::now() + wait));
            let fresh = enqueue("set-seq 2 1 4 42", Instant::now() + wait);
            release.send(()).unwrap();
            assert_eq!(
                first
                    .recv_timeout(wait)
                    .unwrap()
                    .recv_timeout(wait)
                    .unwrap(),
                "committed 4"
            );
            assert_eq!(
                fresh
                    .recv_timeout(wait)
                    .unwrap()
                    .recv_timeout(wait)
                    .unwrap(),
                "committed 5"
            );
            assert!(matches!(
                expired.try_recv(),
                Err(TryRecvError::Disconnected)
            ));
            drop(requests);
            worker.join().unwrap();
        });
        assert_eq!(
            protocol::sequenced::handle(&mut db, "get").unwrap(),
            "value 5 42"
        );
        assert_eq!(
            protocol::sequenced::handle(&mut db, "receipt 1").unwrap(),
            "receipt 0"
        );
        assert_eq!(
            protocol::sequenced::handle(&mut db, "receipt 3").unwrap(),
            "receipt 0"
        );
    }

    #[test]
    fn shutdown_completes_dispatched_write_and_drops_queued_write() {
        use weekend_db::storage::{Crash, SimulatedDisk};

        let (requests, pending) = mpsc::sync_channel(MAX_QUEUED_COMMANDS);
        let (release, resume) = mpsc::channel();
        let stopping = AtomicBool::new(false);
        let disk = SimulatedDisk::new().unwrap();
        let limits = Limits::default();
        let mut db = Database::create_on(disk.clone(), [7; 16], limits).unwrap();
        protocol::sequenced::initialize(&db).unwrap();
        let wait = Duration::from_secs(5);
        thread::scope(|scope| {
            let database = &mut db;
            let stop = &stopping;
            let worker = scope.spawn(move || {
                dispatch_requests(pending, stop, |command| {
                    resume.recv_timeout(wait).unwrap();
                    protocol::sequenced::handle(database, command)
                });
            });
            let submit = |command: &str| {
                let (admitted, start) = mpsc::sync_channel(1);
                requests
                    .send(Request {
                        command: command.into(),
                        deadline: Instant::now() + wait,
                        admitted,
                    })
                    .unwrap();
                start
            };
            let running = submit("set-seq 0 1 3 42").recv_timeout(wait).unwrap();
            let queued = submit("set-seq 1 1 4 99");
            drop(requests);
            stopping.store(true, Relaxed);
            release.send(()).unwrap();
            assert_eq!(running.recv_timeout(wait).unwrap(), "committed 4");
            assert!(matches!(
                queued.recv_timeout(wait),
                Err(mpsc::RecvTimeoutError::Disconnected)
            ));
            worker.join().unwrap();
        });
        drop(db);
        disk.crash(Crash::DropAll).unwrap();
        let mut db = Database::open_on(disk, limits).unwrap();
        assert_eq!(
            protocol::sequenced::handle(&mut db, "set-seq 0 1 3 42").unwrap(),
            "committed 4"
        );
        assert_eq!(
            protocol::sequenced::handle(&mut db, "get").unwrap(),
            "value 4 42"
        );
        assert_eq!(
            protocol::sequenced::handle(&mut db, "receipt 1").unwrap(),
            "receipt 0"
        );
    }

    #[test]
    fn dispatcher_unwind_requests_shutdown() {
        let stopping = AtomicBool::new(false);
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let _stop_on_exit = StopOnExit(&stopping);
                panic!("dispatcher failure");
            });
            assert!(worker.join().is_err());
        });
        assert!(stopping.load(Relaxed));
    }

    #[test]
    fn dispatcher_returns_when_the_empty_queue_closes() {
        let (requests, pending) = mpsc::sync_channel(MAX_QUEUED_COMMANDS);
        drop(requests);
        dispatch_requests(pending, &AtomicBool::new(false), |_| {
            panic!("a closed queue must not dispatch")
        });
    }
}

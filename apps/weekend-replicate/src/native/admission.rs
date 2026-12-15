use super::{
    AppResult,
    tls::{Incoming, Tls},
};
use crate::diagnostics::{self, Diagnostic, Phase};
use std::{
    io,
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{self, Receiver},
    },
    thread::{self, ScopedJoinHandle},
    time::{Duration, Instant},
};
use weekend_db::replication::{Follower, FollowerStatus};

#[path = "../../../support/listener_ready.rs"]
mod listener_ready;

const MAX_HANDSHAKES: usize = 4;
const MAX_READY: usize = 4;
const WAIT_MS: i32 = 10;
type FollowerThread<'scope> = ScopedJoinHandle<'scope, (AppResult<()>, Option<Diagnostic>)>;

fn reap(handshakes: &mut Vec<ScopedJoinHandle<'_, ()>>) -> io::Result<()> {
    while let Some(done) = handshakes.iter().position(ScopedJoinHandle::is_finished) {
        handshakes
            .swap_remove(done)
            .join()
            .map_err(|_| io::Error::other("snapshot TLS worker panicked"))?;
    }
    Ok(())
}

// This is a sample of the current owner, never a durable receipt.
#[derive(Default)]
struct Health {
    revision: Option<u64>,
    advanced: Option<Instant>,
    last_error: Option<weekend_db::Error>,
}

impl Health {
    fn sample(
        &mut self,
        status: weekend_db::Result<FollowerStatus>,
        error: Option<weekend_db::Error>,
        dropped: usize,
    ) -> String {
        if let Some(e) = error {
            self.last_error = Some(e);
        }
        let Ok(status) = status else {
            return "follower-status unavailable\n".into();
        };
        let revision = status.durable_ack.map(|ack| ack.revision);
        if revision > self.revision {
            self.advanced = Some(Instant::now());
        }
        self.revision = revision;
        let remaining = status
            .manifest_limit_bytes
            .saturating_sub(status.manifest_bytes);
        format!(
            "follower-status revision={revision:?} manifest_bytes={} remaining_bytes={remaining} maintenance_required={} requires_recovery={} last_error={:?} since_progress_ms={:?} dropped={dropped}\n",
            status.manifest_bytes,
            status.maintenance_required,
            status.requires_recovery,
            self.last_error,
            self.advanced.map(|t| t.elapsed().as_millis())
        )
    }
}

pub(super) fn serve(
    listener: TcpListener,
    mut follower: Follower,
    tls: &Tls,
    options: super::ServeOptions,
) -> AppResult<()> {
    admit(listener, tls, options.maximum, MAX_HANDSHAKES, |pending| {
        let report = options.report_status.then(|| {
            let notices = super::notices::Notices::stderr();
            let mut health = Health::default();
            move |follower: &Follower, error| {
                notices.report(health.sample(follower.status(), error, notices.dropped()));
            }
        });
        process_channels(&mut follower, pending, report, |follower, channel| {
            let mut error = None;
            let progress = diagnostics::storage(Phase::Replication, || {
                error = follower.serve_authenticated(channel).err();
                follower.progress().map(|_| ())
            });
            (error, progress)
        })
    })
}

// A refused exchange is reportable and retryable. Losing authoritative
// progress ends the loop, whether or not the operator requested notices.
fn process_channels<S, C>(
    owner: &mut S,
    pending: impl IntoIterator<Item = C>,
    mut report: Option<impl FnMut(&S, Option<weekend_db::Error>)>,
    mut exchange: impl FnMut(&mut S, C) -> (Option<weekend_db::Error>, weekend_db::Result<()>),
) -> AppResult<()> {
    if let Some(sample) = &mut report {
        sample(owner, None);
    }
    for channel in pending {
        let (error, progress) = exchange(owner, channel);
        if let Some(sample) = &mut report {
            sample(owner, error);
        }
        progress?;
    }
    Ok(())
}

fn admit(
    listener: TcpListener,
    tls: &Tls,
    maximum: usize,
    handshake_limit: usize,
    consume: impl FnOnce(Receiver<Incoming>) -> AppResult<()> + Send,
) -> AppResult<()> {
    admit_with(
        listener,
        tls,
        maximum,
        handshake_limit,
        consume,
        AdmissionIo {
            wait: wait_for_connection,
            accept: TcpListener::accept,
            worker: |name: &str| Ok(thread::Builder::new().name(name.into())),
            handshake: Tls::accept_at,
        },
    )
}

fn wait_for_connection(
    listener: &TcpListener,
    wait_ms: i32,
    _: &FollowerThread<'_>,
) -> io::Result<bool> {
    listener_ready::wait_for_connection(listener, wait_ms)
}

struct AdmissionIo<W, A, S, H> {
    wait: W,
    accept: A,
    worker: S,
    handshake: H,
}

fn admit_with(
    listener: TcpListener,
    tls: &Tls,
    maximum: usize,
    handshake_limit: usize,
    consume: impl FnOnce(Receiver<Incoming>) -> AppResult<()> + Send,
    mut operations: AdmissionIo<
        impl FnMut(&TcpListener, i32, &FollowerThread<'_>) -> io::Result<bool>,
        impl FnMut(&TcpListener) -> io::Result<(TcpStream, SocketAddr)>,
        impl FnMut(&str) -> io::Result<thread::Builder>,
        impl Fn(&Tls, TcpStream, Instant, Option<Arc<AtomicBool>>) -> AppResult<Incoming> + Sync,
    >,
) -> AppResult<()> {
    let settings = diagnostics::settings();
    let handshake = &operations.handshake;
    thread::scope(|scope| {
        let (ready, pending) = mpsc::sync_channel(MAX_READY);
        let follower = (operations.worker)("snapshot-follower").and_then(|worker| {
            worker.spawn_scoped(scope, move || {
                diagnostics::capture(settings, Phase::Replication, || consume(pending))
            })
        })?;
        let mut handshakes = Vec::with_capacity(handshake_limit);
        let cancellation = Arc::new(AtomicBool::new(false));
        let mut result = (|| -> io::Result<()> {
            let mut accepted = 0;
            while accepted < maximum && !follower.is_finished() {
                reap(&mut handshakes)?;
                match (operations.wait)(&listener, WAIT_MS, &follower) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                }
                if follower.is_finished() {
                    break;
                }
                let (socket, _) = match (operations.accept)(&listener) {
                    Ok(connection) => connection,
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                        ) =>
                    {
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                let started = Instant::now();
                accepted += 1;
                if handshakes.len() == handshake_limit {
                    continue;
                }
                let ready = ready.clone();
                let cancel = cancellation.clone();
                let worker = (operations.worker)("snapshot-tls").and_then(|worker| {
                    worker.spawn_scoped(scope, move || {
                        if let Ok(channel) = handshake(tls, socket, started, Some(cancel)) {
                            // An overloaded connection closes without a protocol reply.
                            let _ = ready.try_send(channel);
                        }
                    })
                })?;
                handshakes.push(worker);
            }
            drop(listener);
            drain_handshakes(&mut handshakes, &follower, || {
                thread::sleep(Duration::from_millis(WAIT_MS as u64));
            })
        })();
        cancel_handshakes(&result, &follower, &cancellation);
        join_handshakes(handshakes, &mut result);
        drop(ready);
        finish(result, follower.join())
    })
}

// A finite accept limit drains admitted work while the follower remains live.
fn drain_handshakes(
    handshakes: &mut Vec<ScopedJoinHandle<'_, ()>>,
    follower: &FollowerThread<'_>,
    mut pause: impl FnMut(),
) -> io::Result<()> {
    while !handshakes.is_empty() && !follower.is_finished() {
        reap(handshakes)?;
        if !handshakes.is_empty() {
            pause();
        }
    }
    Ok(())
}

fn cancel_handshakes(
    result: &io::Result<()>,
    follower: &FollowerThread<'_>,
    cancellation: &AtomicBool,
) {
    if result.is_err() || follower.is_finished() {
        cancellation.store(true, Relaxed);
    }
}

fn join_handshakes(handshakes: Vec<ScopedJoinHandle<'_, ()>>, result: &mut io::Result<()>) {
    for handshake in handshakes {
        if handshake.join().is_err() && result.is_ok() {
            *result = Err(io::Error::other(
                "snapshot TLS worker panicked during shutdown",
            ));
        }
    }
}

fn finish(
    admission: io::Result<()>,
    worker: thread::Result<(AppResult<()>, Option<Diagnostic>)>,
) -> AppResult<()> {
    // Preserve the existing precedence: worker panic, admission, worker error.
    let (serviced, diagnostic) =
        worker.map_err(|_| io::Error::other("snapshot follower worker panicked"))?;
    admission?;
    diagnostics::propagate(serviced, diagnostic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::tls::Credentials;
    use std::{
        fs,
        io::{Read, Write},
        net::TcpStream,
        path::PathBuf,
    };
    use weekend_db::Error;

    #[test]
    fn health_distinguishes_stale_progress_errors_and_unavailable_status() {
        use weekend_db::replication::{DurableAck, Enrollment};

        let mut health = Health::default();
        let mut status = FollowerStatus {
            enrollment: Enrollment {
                stream_id: [1; 16],
                file_identity: [2; 16],
            },
            durable_ack: None,
            requires_recovery: false,
            manifest_bytes: 8,
            manifest_limit_bytes: 9,
            maintenance_required: false,
            selected_slot: None,
        };
        assert_eq!(
            health.sample(Ok(status), None, 0),
            "follower-status revision=None manifest_bytes=8 remaining_bytes=1 maintenance_required=false requires_recovery=false last_error=None since_progress_ms=None dropped=0\n"
        );
        status.durable_ack = Some(DurableAck {
            stream_id: [1; 16],
            revision: 7,
            digest: [3; 32],
        });
        let line = health.sample(Ok(status), None, 0);
        assert!(line.contains("revision=Some(7)"));
        assert!(line.contains("since_progress_ms=Some("));
        let earlier = Instant::now() - Duration::from_secs(1);
        health.advanced = Some(earlier);
        assert_eq!(
            health.sample(Err(Error::Io), Some(Error::Conflict), 1),
            "follower-status unavailable\n"
        );
        assert_eq!(health.revision, Some(7));
        assert_eq!(health.advanced, Some(earlier));

        status.manifest_bytes = 10;
        status.maintenance_required = true;
        let retry = health.sample(Ok(status), None, 2);
        assert!(retry.contains("remaining_bytes=0 maintenance_required=true"));
        assert!(retry.contains("last_error=Some(Conflict)"));
        assert!(retry.ends_with(" dropped=2\n"));
        assert_eq!(health.advanced, Some(earlier));
        status.durable_ack.as_mut().unwrap().revision = 8;
        let next = health.sample(Ok(status), Some(Error::Io), 2);
        assert!(next.contains("revision=Some(8)"));
        assert!(next.contains("last_error=Some(Io)"));
        assert!(health.advanced.unwrap() > earlier);
        status.requires_recovery = true;
        status.durable_ack = None;
        let unavailable = health.sample(Ok(status), None, 2);
        assert!(unavailable.contains("revision=None"));
        assert!(unavailable.contains("requires_recovery=true"));
    }

    #[test]
    fn optional_notices_never_mask_lost_progress_or_stop_a_retry() {
        for enabled in [false, true] {
            let mut samples = Vec::new();
            let mut completed = 0;
            let result = process_channels(
                &mut completed,
                [Err(Error::Conflict), Ok(()), Err(Error::Io), Ok(())],
                enabled.then_some(|count: &usize, error| samples.push((*count, error))),
                |count, outcome| {
                    *count += 1;
                    let progress = if *count == 3 {
                        Err(Error::RecoveryRequired)
                    } else {
                        Ok(())
                    };
                    (outcome.err(), progress)
                },
            );
            assert_eq!(
                result.unwrap_err().downcast_ref::<Error>(),
                Some(&Error::RecoveryRequired)
            );
            assert_eq!(completed, 3);
            if enabled {
                assert_eq!(
                    samples,
                    [
                        (0, None),
                        (1, Some(Error::Conflict)),
                        (2, None),
                        (3, Some(Error::Io))
                    ]
                );
            } else {
                assert!(samples.is_empty());
            }
        }
    }

    fn listener() -> (TcpListener, std::net::SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        (listener, address)
    }

    fn pair() -> (Tls, Tls) {
        let client = Credentials::generate().unwrap();
        let server = Credentials::generate().unwrap();
        (
            Tls::new(&client, server.certificate()).unwrap(),
            Tls::new(&server, client.certificate()).unwrap(),
        )
    }

    fn settings(enabled: bool) -> diagnostics::Settings {
        let mut args = vec!["serve".into()];
        if enabled {
            args.insert(0, "--diagnostics=json".into());
        }
        diagnostics::settings_from_args(diagnostics::App::Snapshot, &mut args)
    }

    struct TruncatedImage(PathBuf);
    impl TruncatedImage {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let serial = NEXT.fetch_add(1, Relaxed);
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "snapshot-carrier-PRIVATE_CANARY-{}-{nonce}-{serial}",
                std::process::id()
            ));
            let mut file = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&path)
                .unwrap();
            let image = Self(path);
            file.write_all(b"PRIVATE_CANARY").unwrap();
            image
        }
    }
    impl Drop for TruncatedImage {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }
    fn inspect_truncated(image: &TruncatedImage) -> AppResult<()> {
        diagnostics::storage(Phase::StorageVerify, || {
            weekend_db::storage::inspect_file(&image.0, weekend_db::Limits::default()).map(|_| ())
        })?;
        Ok(())
    }

    // Tests the existing worker-result carrier with real inspection context;
    // the consumer is a fixture, not evidence of follower installation failure.
    #[test]
    fn worker_join_preserves_real_verification_context_and_original_error() {
        for enabled in [false, true] {
            let image = TruncatedImage::new();
            let config = settings(enabled);
            let (listener, address) = listener();
            let (client, server) = pair();
            let (finished, outcome) = mpsc::channel();
            thread::scope(|scope| {
                scope.spawn(|| {
                    finished
                        .send(diagnostics::capture(config, Phase::Replication, || {
                            admit(listener, &server, 1, MAX_HANDSHAKES, |pending| {
                                let mut channel = pending.recv_timeout(Duration::from_secs(5))?;
                                channel.read_exact(&mut [0])?;
                                inspect_truncated(&image)
                            })
                        }))
                        .unwrap()
                });
                let mut channel = client.connect(address).unwrap();
                channel.write_all(&[0]).unwrap();
                channel.flush().unwrap();
                let (result, diagnostic) = outcome.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    result.as_ref().err().unwrap().downcast_ref::<Error>(),
                    Some(&Error::Corrupt)
                );
                if enabled {
                    let json = diagnostic.unwrap().json(config).to_string();
                    assert!(json.len() < 1024 && !json.contains("PRIVATE_CANARY"));
                    assert!(json.contains(
                        "\"phase\":\"storage_verify\",\"category\":\"engine\",\"code\":\"Corrupt\""
                    ));
                    assert!(
                        json.contains(
                            "\"verification\":{\"stage\":\"image_length\",\"offset\":null}"
                        )
                    );
                } else {
                    assert!(diagnostic.is_none());
                }
            });
            assert_eq!(fs::read(&image.0).unwrap(), b"PRIVATE_CANARY");
        }
    }

    #[test]
    fn nonfatal_and_successful_channels_do_not_leak_context_to_a_later_failure() {
        let image = TruncatedImage::new();
        let config = settings(true);
        let (listener, address) = listener();
        let (client, server) = pair();
        let (finished, outcome) = mpsc::channel();
        thread::scope(|scope| {
            scope.spawn(|| {
                finished
                    .send(diagnostics::capture(config, Phase::Replication, || {
                        admit(listener, &server, 3, MAX_HANDSHAKES, |pending| {
                            for step in 0..3 {
                                let mut channel = pending.recv_timeout(Duration::from_secs(5))?;
                                channel.set_test_deadline(Instant::now() + Duration::from_secs(5));
                                let mut marker = [0];
                                channel.read_exact(&mut marker)?;
                                assert_eq!(marker[0], step);
                                diagnostics::storage(Phase::Replication, || {
                                    if step == 0 {
                                        // A failed peer operation with a healthy progress gate.
                                        assert_eq!(
                                            weekend_db::storage::inspect_file(
                                                &image.0,
                                                weekend_db::Limits::default()
                                            ),
                                            Err(Error::Corrupt)
                                        );
                                    }
                                    if step == 2 { Err(Error::Limit) } else { Ok(()) }
                                })?;
                                channel.write_all(&marker)?;
                                channel.flush()?;
                            }
                            Ok(())
                        })
                    }))
                    .unwrap()
            });
            let mut channels = Vec::new();
            for marker in 0..3 {
                let mut channel = client.connect(address).unwrap();
                channel.set_test_deadline(Instant::now() + Duration::from_secs(5));
                channel.write_all(&[marker]).unwrap();
                channel.flush().unwrap();
                if marker < 2 {
                    let mut acknowledged = [0];
                    channel.read_exact(&mut acknowledged).unwrap();
                    assert_eq!(acknowledged, [marker]);
                }
                channels.push(channel);
            }
            let (result, diagnostic) = outcome.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(
                result.as_ref().err().unwrap().downcast_ref::<Error>(),
                Some(&Error::Limit)
            );
            let json = diagnostic.unwrap().json(config).to_string();
            assert!(json.contains("\"code\":\"Limit\",\"native\":null,\"verification\":null"));
        });
    }

    #[test]
    fn admission_error_and_worker_panic_keep_their_existing_precedence() {
        for enabled in [false, true] {
            let image = TruncatedImage::new();
            let config = settings(enabled);
            let worker = thread::scope(|scope| {
                scope
                    .spawn(|| {
                        diagnostics::capture(config, Phase::Replication, || {
                            inspect_truncated(&image)
                        })
                    })
                    .join()
            });
            let (result, diagnostic) = diagnostics::capture(config, Phase::Replication, || {
                finish(Err(io::Error::from_raw_os_error(22)), worker)
            });
            assert_eq!(
                result
                    .as_ref()
                    .err()
                    .unwrap()
                    .downcast_ref::<io::Error>()
                    .unwrap()
                    .raw_os_error(),
                Some(22)
            );
            if enabled {
                let json = diagnostic.unwrap().json(config).to_string();
                assert!(json.contains("\"os_code\":22"));
                assert!(json.contains("\"verification\":null"));
                assert!(!json.contains("image_length") && !json.contains("Corrupt"));
            } else {
                assert!(diagnostic.is_none());
            }

            let (result, diagnostic) = diagnostics::capture(config, Phase::Replication, || {
                finish(
                    Err(io::Error::from_raw_os_error(22)),
                    Err(Box::new("PRIVATE_PANIC_CANARY")),
                )
            });
            let error = result
                .as_ref()
                .err()
                .unwrap()
                .downcast_ref::<io::Error>()
                .unwrap();
            assert_eq!(error.kind(), io::ErrorKind::Other);
            assert_eq!(error.to_string(), "snapshot follower worker panicked");
            if enabled {
                let json = diagnostic.unwrap().json(config).to_string();
                assert!(!json.contains("PRIVATE_PANIC_CANARY") && !json.contains("os_code\":22"));
                assert!(json.contains("\"native\":null,\"verification\":null"));
            } else {
                assert!(diagnostic.is_none());
            }
        }
    }

    fn assert_closed(mut socket: TcpStream) {
        socket.set_nonblocking(true).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match socket.read(&mut [0]) {
                Ok(0) => return,
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted
                    ) =>
                {
                    return;
                }
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5));
                }
                result => panic!("expected a closed socket, got {result:?}"),
            }
        }
    }

    #[test]
    fn listener_retries_temporary_readiness_and_accept_failures() {
        use std::cell::Cell;

        let (_, server) = pair();
        let (unused, _) = listener();
        admit_with(
            unused,
            &server,
            0,
            MAX_HANDSHAKES,
            |pending| {
                assert!(pending.into_iter().next().is_none());
                Ok(())
            },
            AdmissionIo {
                wait: |_: &TcpListener, _, _: &FollowerThread<'_>| {
                    panic!("an exhausted accept limit polled the listener")
                },
                accept: TcpListener::accept,
                worker: |_: &str| Ok(thread::Builder::new()),
                handshake: Tls::accept_at,
            },
        )
        .unwrap();

        for fail_readiness in [false, true] {
            let (listener, _) = listener();
            let next_wait = Cell::new(0);
            let mut accepted_at = Vec::new();
            let result = admit_with(
                listener,
                &server,
                1,
                MAX_HANDSHAKES,
                |pending| {
                    assert!(pending.into_iter().next().is_none());
                    Ok(())
                },
                AdmissionIo {
                    wait: |_: &TcpListener, wait, _: &FollowerThread<'_>| {
                        assert_eq!(wait, WAIT_MS);
                        let index = next_wait.get();
                        next_wait.set(index + 1);
                        match index {
                            0 => Ok(false),
                            1 => Err(io::ErrorKind::Interrupted.into()),
                            2 | 3 => Ok(true),
                            4 if fail_readiness => Err(io::Error::from_raw_os_error(22)),
                            4 => Ok(true),
                            _ => panic!("listener continued after a fatal error"),
                        }
                    },
                    accept: |_: &TcpListener| {
                        let index = next_wait.get() - 1;
                        accepted_at.push(index);
                        match index {
                            2 => Err(io::ErrorKind::WouldBlock.into()),
                            3 => Err(io::ErrorKind::Interrupted.into()),
                            4 if !fail_readiness => Err(io::Error::from_raw_os_error(5)),
                            _ => panic!("accept called without readiness at step {index}"),
                        }
                    },
                    worker: |_: &str| Ok(thread::Builder::new()),
                    handshake: Tls::accept_at,
                },
            );
            assert_eq!(
                result
                    .unwrap_err()
                    .downcast_ref::<io::Error>()
                    .unwrap()
                    .raw_os_error(),
                Some(if fail_readiness { 22 } else { 5 })
            );
            assert_eq!(next_wait.get(), 5);
            assert_eq!(
                accepted_at,
                if fail_readiness {
                    &[2, 3][..]
                } else {
                    &[2, 3, 4]
                }
            );
        }
    }

    #[test]
    fn failed_worker_launch_preserves_the_os_error_and_retires_sockets() {
        let (_, server) = pair();
        for fail_follower in [true, false] {
            let (listener, address) = listener();
            let stalled = TcpStream::connect(address).unwrap();
            let rejected = TcpStream::connect(address).unwrap();
            let mut launches = Vec::new();
            let error = admit_with(
                listener,
                &server,
                2,
                MAX_HANDSHAKES,
                |pending| {
                    assert!(pending.into_iter().next().is_none());
                    Ok(())
                },
                AdmissionIo {
                    wait: wait_for_connection,
                    accept: TcpListener::accept,
                    worker: |name: &str| {
                        launches.push(name.to_owned());
                        if fail_follower || launches.len() == 3 {
                            Err(io::Error::from_raw_os_error(22))
                        } else {
                            Ok(thread::Builder::new().name(name.into()))
                        }
                    },
                    handshake: Tls::accept_at,
                },
            )
            .unwrap_err();
            assert_eq!(
                error.downcast_ref::<io::Error>().unwrap().raw_os_error(),
                Some(22)
            );
            assert_eq!(
                launches,
                if fail_follower {
                    &["snapshot-follower"][..]
                } else {
                    &["snapshot-follower", "snapshot-tls", "snapshot-tls"]
                }
            );
            assert_closed(stalled);
            assert_closed(rejected);
        }
    }

    fn wait_for_thread<T>(worker: &ScopedJoinHandle<'_, T>) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !worker.is_finished() {
            assert!(Instant::now() < deadline, "worker did not finish");
            thread::yield_now();
        }
    }

    #[test]
    fn follower_exit_during_readiness_stops_accept_and_further_polls() {
        let (_, server) = pair();
        for ready in [false, true] {
            let (listener, _) = listener();
            let (release, stop) = mpsc::channel();
            let mut waited = false;
            let error = admit_with(
                listener,
                &server,
                1,
                MAX_HANDSHAKES,
                move |_| {
                    stop.recv_timeout(Duration::from_secs(5))?;
                    Err(Error::RecoveryRequired.into())
                },
                AdmissionIo {
                    wait: |_: &TcpListener, _, worker: &FollowerThread<'_>| {
                        assert!(!waited, "finished follower polled again");
                        assert!(!worker.is_finished());
                        waited = true;
                        release.send(()).unwrap();
                        wait_for_thread(worker);
                        Ok(ready)
                    },
                    accept: |_: &TcpListener| panic!("finished follower accepted a socket"),
                    worker: |_: &str| Ok(thread::Builder::new()),
                    handshake: Tls::accept_at,
                },
            )
            .unwrap_err();
            assert!(waited);
            assert_eq!(
                error.downcast_ref::<Error>(),
                Some(&Error::RecoveryRequired)
            );
        }
    }

    #[test]
    fn acceptance_propagates_a_reaped_handshake_panic() {
        let (_, server) = pair();
        let (listener, address) = listener();
        let connected = TcpStream::connect(address).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut force_retry = true;
        let error = admit_with(
            listener,
            &server,
            2,
            MAX_HANDSHAKES,
            |pending| {
                assert!(pending.into_iter().next().is_none());
                Ok(())
            },
            AdmissionIo {
                wait: |listener: &TcpListener, wait, worker: &FollowerThread<'_>| {
                    assert!(
                        Instant::now() < deadline,
                        "reaper left the listener running"
                    );
                    wait_for_connection(listener, wait, worker)
                },
                accept: |listener: &TcpListener| {
                    // Simulate readiness which disappears before accept.
                    if std::mem::take(&mut force_retry) {
                        Err(io::ErrorKind::WouldBlock.into())
                    } else {
                        listener.accept()
                    }
                },
                worker: |_: &str| Ok(thread::Builder::new()),
                handshake: |_: &Tls, _: TcpStream, _, _| panic!("controlled acceptance panic"),
            },
        )
        .unwrap_err();
        assert!(!force_retry, "the transient refusal was skipped");
        assert_eq!(error.to_string(), "snapshot TLS worker panicked");
        assert_closed(connected);
    }

    #[test]
    fn draining_and_cancellation_follow_live_and_finished_workers() {
        thread::scope(|scope| {
            let (stop_follower, stop) = mpsc::channel::<()>();
            let live = scope.spawn(move || {
                let _ = stop.recv_timeout(Duration::from_secs(5));
                (Ok(()), None)
            });
            let done = scope.spawn(|| ());
            wait_for_thread(&done);
            let mut handshakes = vec![done];
            drain_handshakes(&mut handshakes, &live, || panic!("empty drain paused")).unwrap();
            assert!(handshakes.is_empty(), "completed handshake stayed pending");
            drain_handshakes(&mut handshakes, &live, || panic!("empty drain paused")).unwrap();

            let (release, stop) = mpsc::channel::<()>();
            let mut release = Some(release);
            handshakes.push(scope.spawn(move || {
                let _ = stop.recv_timeout(Duration::from_secs(2));
            }));
            drain_handshakes(&mut handshakes, &live, || {
                if let Some(release) = release.take() {
                    release.send(()).unwrap();
                }
                thread::yield_now();
            })
            .unwrap();
            assert!(release.is_none(), "live handshake drain never paused");
            assert!(handshakes.is_empty());

            let panicked = scope.spawn(|| panic!("controlled drain panic"));
            wait_for_thread(&panicked);
            handshakes.push(panicked);
            let error = drain_handshakes(&mut handshakes, &live, || panic!("failed drain paused"))
                .unwrap_err();
            assert_eq!(error.to_string(), "snapshot TLS worker panicked");

            let canceled = AtomicBool::new(false);
            cancel_handshakes(&Ok(()), &live, &canceled);
            assert!(!canceled.load(Relaxed), "successful live follower canceled");
            cancel_handshakes(&Err(io::Error::other("test failure")), &live, &canceled);
            assert!(canceled.load(Relaxed), "failed admission did not cancel");
            stop_follower.send(()).unwrap();
            wait_for_thread(&live);

            let last = scope.spawn(|| ());
            wait_for_thread(&last);
            handshakes.push(last);
            drain_handshakes(&mut handshakes, &live, || panic!("stopped follower paused")).unwrap();
            assert_eq!(handshakes.len(), 1, "stopped follower drained a handshake");
            let canceled = AtomicBool::new(false);
            cancel_handshakes(&Ok(()), &live, &canceled);
            assert!(canceled.load(Relaxed), "stopped follower did not cancel");
            let mut joined = Ok(());
            join_handshakes(handshakes, &mut joined);
            joined.unwrap();
            live.join().unwrap().0.unwrap();
        });
    }

    #[test]
    fn completed_workers_are_reaped_and_panics_keep_the_first_shutdown_error() {
        thread::scope(|scope| {
            let (release, pending) = mpsc::channel::<()>();
            let waiting = scope.spawn(move || {
                let _ = pending.recv_timeout(Duration::from_secs(5));
            });
            let done = scope.spawn(|| ());
            wait_for_thread(&done);
            let mut handshakes = vec![waiting, done];
            reap(&mut handshakes).unwrap();
            assert_eq!(handshakes.len(), 1);
            assert!(!handshakes[0].is_finished());

            let doomed = scope.spawn(|| panic!("controlled reap panic"));
            wait_for_thread(&doomed);
            handshakes.push(doomed);
            let error = reap(&mut handshakes).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Other);
            assert_eq!(error.to_string(), "snapshot TLS worker panicked");
            release.send(()).unwrap();
            let mut clean = Ok(());
            join_handshakes(handshakes, &mut clean);
            assert!(clean.is_ok());

            for earlier in [Ok(()), Err(io::Error::from_raw_os_error(22))] {
                let mut result = earlier;
                let prior = result.as_ref().err().and_then(io::Error::raw_os_error);
                let doomed = scope.spawn(|| panic!("controlled shutdown panic"));
                let healthy = scope.spawn(|| ());
                join_handshakes(vec![doomed, healthy], &mut result);
                let error = result.unwrap_err();
                if let Some(prior) = prior {
                    assert_eq!(error.raw_os_error(), Some(prior));
                } else {
                    assert_eq!(
                        error.to_string(),
                        "snapshot TLS worker panicked during shutdown"
                    );
                }
            }
        });
    }

    #[test]
    fn excess_handshake_closes_while_admitted_sockets_are_stalled() {
        let (listener, address) = listener();
        let (_, server) = pair();
        thread::scope(|scope| {
            let run = scope.spawn(|| {
                admit(
                    listener,
                    &server,
                    MAX_HANDSHAKES + 1,
                    MAX_HANDSHAKES,
                    |pending| {
                        assert!(pending.into_iter().next().is_none());
                        Ok(())
                    },
                )
            });
            let stalled: Vec<_> = (0..MAX_HANDSHAKES)
                .map(|_| TcpStream::connect(address).unwrap())
                .collect();
            assert_closed(TcpStream::connect(address).unwrap());
            for mut socket in &stalled {
                socket.set_nonblocking(true).unwrap();
                assert_eq!(
                    socket.read(&mut [0]).unwrap_err().kind(),
                    io::ErrorKind::WouldBlock
                );
            }
            drop(stalled);
            run.join().unwrap().unwrap();
        });
    }

    #[test]
    fn follower_failure_cancels_stalled_handshakes() {
        for maximum in [2, usize::MAX] {
            let (listener, address) = listener();
            let (client, server) = pair();
            let (finished, result) = mpsc::channel();
            let (connected, fail) = mpsc::channel();
            thread::scope(|scope| {
                scope.spawn(|| {
                    finished
                        .send(admit(
                            listener,
                            &server,
                            maximum,
                            MAX_HANDSHAKES,
                            move |pending| {
                                let _channel = pending.recv_timeout(Duration::from_secs(5))?;
                                fail.recv_timeout(Duration::from_secs(5))?;
                                Err(Error::RecoveryRequired.into())
                            },
                        ))
                        .unwrap();
                });
                let stalled = TcpStream::connect(address).unwrap();
                let _authenticated = client.connect(address).unwrap();
                connected.send(()).unwrap();
                let error = result
                    .recv_timeout(Duration::from_secs(5))
                    .expect("admission waited for a stalled handshake after follower failure")
                    .unwrap_err();
                assert_eq!(
                    error.downcast_ref::<Error>(),
                    Some(&Error::RecoveryRequired)
                );
                assert_closed(stalled);
            });
        }
    }

    #[test]
    fn excess_authenticated_channel_closes_when_the_ready_queue_is_full() {
        let (listener, address) = listener();
        let (client, server) = pair();
        let (release, blocked) = mpsc::channel();
        thread::scope(|scope| {
            let attempts = MAX_READY + 1;
            let run = scope.spawn(move || {
                // Leave room for every handshake so saturation can occur
                // only at the authenticated queue.
                admit(listener, &server, attempts, attempts, move |pending| {
                    blocked.recv_timeout(Duration::from_secs(8))?;
                    assert_eq!(pending.try_iter().count(), MAX_READY);
                    Ok(())
                })
            });
            let mut connected = Vec::new();
            let mut closed_on_connect = 0;
            for _ in 0..attempts {
                match client.connect(address) {
                    Ok(channel) => connected.push(channel),
                    // The server may close immediately after accepting a
                    // handshake, before the client observes it as complete.
                    Err(_) => closed_on_connect += 1,
                }
            }
            let deadline = Instant::now() + Duration::from_secs(2);
            let closed = thread::scope(|probes| {
                connected
                    .into_iter()
                    .map(|mut channel| {
                        probes.spawn(move || {
                            channel.set_test_deadline(deadline);
                            match channel.read(&mut [0]) {
                                Ok(0) => true,
                                Err(error) => match error.kind() {
                                    io::ErrorKind::UnexpectedEof
                                    | io::ErrorKind::ConnectionReset
                                    | io::ErrorKind::ConnectionAborted => true,
                                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => false,
                                    _ => panic!("unexpected probe error: {error}"),
                                },
                                result => panic!("unexpected probe result: {result:?}"),
                            }
                        })
                    })
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|probe| probe.join().unwrap())
                    .filter(|closed| *closed)
                    .count()
            });
            assert_eq!(closed_on_connect + closed, 1);
            release.send(()).unwrap();
            run.join().unwrap().unwrap();
        });
    }
}

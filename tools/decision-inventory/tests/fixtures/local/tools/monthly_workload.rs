// In the disposable binary only, supply process arguments by value and
// distinguish the expected exit from all other unwinds.
use tests_local::{fixture_args, interrupted};

fn load(path: &Path) -> Store {
    assert!(path.is_file());
    open(path)
}
// Exercise the role and accept loop over a connected private pair. No
// network listener or DNS lookup is needed. Only the listener's first
// poll is scripted. Authentication and both databases are real.
#[cfg(unix)]
use std::os::unix::net::UnixStream as Socket;
#[cfg(unix)]
mod link {
    use super::*;
    use std::{
        cell::Cell,
        io::{self, ErrorKind},
        net::SocketAddr,
    };

    pub(super) const ADDR: &str = "127.0.0.1:1";
    thread_local! {
        static CHANNEL:Cell<Option<(Socket, Option<ErrorKind>)>> = const { Cell::new(None) };
    }
    pub(super) fn arm(socket: Socket, first: Option<ErrorKind>) {
        assert!(CHANNEL.replace(Some((socket, first))).is_none());
    }
    pub(super) fn clear() -> bool {
        CHANNEL.take().is_none()
    }
    pub(super) struct Listener(Cell<Option<ErrorKind>>, Cell<Option<Socket>>);
    pub(super) fn bind(addr: &str) -> io::Result<Listener> {
        assert_eq!(addr, ADDR);
        let (socket, first) = CHANNEL.take().unwrap();
        assert!(first.is_some());
        Ok(Listener(Cell::new(first), Cell::new(Some(socket))))
    }
    pub(super) fn connect(addr: &SocketAddr, wait: Duration) -> io::Result<Socket> {
        assert_eq!(addr.to_string(), ADDR);
        assert_eq!(wait, Duration::from_secs(10));
        let (socket, first) = CHANNEL.take().unwrap();
        assert_eq!(first, None);
        Ok(socket)
    }
    impl Listener {
        pub(super) fn set_nonblocking(&self, enabled: bool) -> io::Result<()> {
            assert!(enabled);
            Ok(())
        }
        pub(super) fn accept(&self) -> io::Result<(Socket, ())> {
            if let Some(kind) = self.0.take() {
                return Err(kind.into());
            }
            Ok((self.1.take().expect("socket already accepted"), ()))
        }
    }
}

mod tests_local {
    use super::*;
    #[test]
    fn review_checks_the_goal_before_writing() {
        assert_eq!(study::review_goal(policy()), Ok(()));
    }
    use std::cell::RefCell;
    thread_local! { static ARGS:RefCell<Vec<String>>=const{ RefCell::new(vec![]) }; }
    pub(super) fn fixture_args() -> std::vec::IntoIter<String> {
        ARGS.take().into_iter()
    }
    struct Interrupted;
    pub(super) fn interrupted() -> ! {
        std::panic::resume_unwind(Box::new(Interrupted))
    }

    struct Dir(std::path::PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    #[cfg(unix)]
    fn transfer(paths: &[std::path::PathBuf; 2], send: bool, first: Option<std::io::ErrorKind>) {
        let phase = if send { "sync" } else { "serve" };
        let role = usize::from(!send);
        let remote = 1 - role;
        let store = open(&paths[remote]);
        let db = store.database();
        let peer = Replica::<StudyProgress>::open(
            db,
            db.collection_id(6),
            policy(),
            policy().actors[remote],
        )
        .unwrap();
        let (local, other) = Socket::pair().unwrap();
        for socket in [&local, &other] {
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
        }
        link::arm(local, first);
        ARGS.replace(vec![
            "calendar".into(),
            phase.into(),
            paths[role].to_str().unwrap().into(),
            role.to_string(),
            "1".into(),
            link::ADDR.into(),
        ]);
        std::thread::scope(|scope| {
            let worker = scope.spawn(move || {
                if send {
                    peer.serve_authenticated(other).is_ok()
                } else {
                    peer.push_authenticated(other).is_ok()
                }
            });
            let outcome = std::panic::catch_unwind(main);
            let consumed = link::clear();
            let completed = worker.join().unwrap();
            if first == Some(std::io::ErrorKind::InvalidInput) {
                assert!(outcome.is_err());
                let error = outcome.unwrap_err();
                assert!(
                    error
                        .downcast_ref::<String>()
                        .is_some_and(|s| s.starts_with("accept failed:"))
                );
                assert!(!completed);
            } else {
                if let Err(error) = outcome {
                    std::panic::resume_unwind(error);
                }
                assert!(completed);
            }
            assert!(consumed);
        });
    }

    #[cfg(unix)]
    fn prepared(label: &str) -> (Dir, [std::path::PathBuf; 2]) {
        let root =
            std::env::temp_dir().join(format!("calendar-transport-{label}-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dir = Dir(root);
        let paths = [dir.0.join("a"), dir.0.join("b")];
        for (role, path) in paths.iter().enumerate() {
            for (phase, day) in [("init", "0"), ("day", "1")] {
                ARGS.replace(vec![
                    "calendar".into(),
                    phase.into(),
                    path.to_str().unwrap().into(),
                    role.to_string(),
                    day.into(),
                ]);
                main();
            }
        }
        (dir, paths)
    }
    #[cfg(unix)]
    #[test]
    fn day_with_a_peer_address_only_commits_locally() {
        let root = std::env::temp_dir().join(format!("calendar-local-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dir = Dir(root);
        let path = dir.0.join("local.db");
        let invoke = |phase: &str, day: &str| {
            ARGS.replace(vec![
                "calendar".into(),
                phase.into(),
                path.to_str().unwrap().into(),
                "0".into(),
                day.into(),
                link::ADDR.into(),
            ]);
            main();
        };
        invoke("init", "0");
        // The next listener poll is reserved for a future serve command.
        let (local, _peer) = Socket::pair().unwrap();
        link::arm(local, Some(std::io::ErrorKind::WouldBlock));
        invoke("day", "1");
        assert!(!link::clear());
        let mut store = open(&path);
        let receipt = store.table::<Receipt>("receipt").unwrap();
        assert_eq!(
            store
                .read(|r| Ok(r.get(&receipt, 1)?.unwrap().day))
                .unwrap(),
            1
        );
    }
    #[cfg(unix)]
    #[test]
    fn unknown_phase_does_not_advance_the_durable_day() {
        let (_dir, paths) = prepared("unknown");
        let revision = || open(&paths[0]).database().snapshot().revision();
        let before = revision();
        ARGS.replace(vec![
            "calendar".into(),
            "unexpected".into(),
            paths[0].to_str().unwrap().into(),
            "0".into(),
            "2".into(),
        ]);
        let error = std::panic::catch_unwind(main).err();
        assert_eq!(
            error.as_ref().and_then(|e| e.downcast_ref::<&str>()),
            Some(&"unknown phase")
        );
        assert_eq!(revision(), before);
    }
    #[cfg(unix)]
    #[test]
    fn serving_rejects_a_terminal_accept_error_before_writing() {
        let (_dir, paths) = prepared("failure");
        let revision = || open(&paths[1]).database().snapshot().revision();
        let before = revision();
        transfer(&paths, false, Some(std::io::ErrorKind::InvalidInput));
        assert_eq!(revision(), before);
    }
    #[cfg(unix)]
    #[test]
    fn serving_retries_a_transient_accept_and_sync_reuses_the_published_state() {
        let (_dir, paths) = prepared("success");
        let revision = || open(&paths[1]).database().snapshot().revision();
        let before = revision();
        transfer(&paths, false, Some(std::io::ErrorKind::WouldBlock));
        let published = revision();
        assert!(published > before);
        transfer(&paths, true, None);
        assert_eq!(revision(), published);
    }

    #[test]
    #[cfg(unix)]
    fn calendar_roundtrip() {
        let root = std::env::temp_dir().join(format!("calendar-fixture-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dir = Dir(root);
        let paths = [dir.0.join("left.db"), dir.0.join("right.db")];
        let invoke = |phase: &str, role: usize, day: u64, stop: bool| {
            let mut args = vec![
                "calendar".into(),
                phase.into(),
                paths[role].to_str().unwrap().into(),
                role.to_string(),
                day.to_string(),
            ];
            if stop {
                args.push("interrupt".into());
            }
            ARGS.replace(args);
            main();
        };
        for (role, path) in paths.iter().enumerate() {
            invoke("init", role, 0, false);
            let mut store = open(path);
            let tasks = store.table::<Task>("tasks").unwrap();
            assert_eq!(store.read(|r| Ok(r.list(&tasks)?.len())).unwrap(), 8);
        }
        for day in 1..=2 {
            for (role, path) in paths.iter().enumerate() {
                if role == 0 {
                    let outcome = std::panic::catch_unwind(|| invoke("day", role, day, true));
                    assert!(outcome.is_err());
                    let exit = outcome.unwrap_err();
                    if !exit.is::<Interrupted>() {
                        std::panic::resume_unwind(exit);
                    }
                    let mut store = open(path);
                    let receipt = store.table::<Receipt>("receipt").unwrap();
                    assert_eq!(
                        store
                            .read(|r| Ok(r.get(&receipt, 1)?.unwrap().day))
                            .unwrap(),
                        day
                    );
                }
                invoke("day", role, day, false);
                let committed = open(path).database().snapshot().revision();
                invoke("day", role, day, false);
                assert_eq!(open(path).database().snapshot().revision(), committed);
            }
            // Exercise convergence on a private connected pair. Neither
            // the listener nor the network phases are part of this fixture.
            {
                let stores = paths.each_ref().map(open);
                let peers = [0, 1].map(|role| {
                    let db = stores[role].database();
                    Replica::<StudyProgress>::open(
                        db,
                        db.collection_id(6),
                        policy(),
                        policy().actors[role],
                    )
                    .unwrap()
                });
                for sender in [0, 1, 0, 1] {
                    let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
                    std::thread::scope(|scope| {
                        let receiver = scope.spawn(|| peers[1 - sender].serve_authenticated(b));
                        peers[sender].push_authenticated(a).unwrap();
                        receiver.join().unwrap().unwrap();
                    });
                }
            }
            for role in 0..=1 {
                invoke("checkpoint", role, day, false);
                let checks = v::collect(|| invoke("verify", role, day, false));
                checks.expect("task.id()", 8);
                checks.expect("row.id()", 8 * day as usize);
                checks.expect("old.practice_minutes.total()", day as usize);
            }
        }
        invoke("backup", 0, 2, false);
        assert_eq!(
            open(paths[0].with_extension("restored")).history().unwrap(),
            [1, 2]
        );
    }
}

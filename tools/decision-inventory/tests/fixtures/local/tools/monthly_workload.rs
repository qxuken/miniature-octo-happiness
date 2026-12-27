// In the disposable binary only, supply process arguments by value and
// distinguish the expected exit from all other unwinds.
use tests_local::{fixture_args, interrupted};

fn load(path: &Path) -> Store {
    assert!(path.is_file());
    open(path)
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

    #[test]
    #[cfg(unix)]
    fn calendar_roundtrip() {
        struct Dir(std::path::PathBuf);
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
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

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
#[path = "../../../tests/support/coverage_child.rs"]
mod coverage_child;
use coverage_child::Capture;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
use fixture::coverage_child;
use std::process::Command;
#[test]
fn cli_dispatch_rejects_invalid_shapes_and_accepts_help() {
    let bin = env!("CARGO_BIN_EXE_study-peer");
    for args in [vec!["--help"], vec!["-h"]] {
        let output = Command::new(bin).args(args).captured().unwrap();
        assert!(output.status.success() && output.stderr.is_empty());
        assert!(output.stdout.starts_with(b"study-peer keygen "));
    }
    for args in [
        vec![],
        vec!["unknown"],
        vec!["wrong", "unused"],
        vec!["wrong", "p", "a", "11111111111111111111111111111111"],
        vec!["wrong", "p", "a", "id", "l", "r", "c", "pin"],
        vec!["run", "p", "a", "id", "l", "r", "c", "pin", "--bad"],
        vec!["init", "p", "c", "11111111111111111111111111111111"],
    ] {
        assert!(
            !Command::new(bin)
                .args(args)
                .captured()
                .unwrap()
                .status
                .success()
        );
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[allow(dead_code)]
#[path = "../../../tests/support/service_diagnostics.rs"]
mod fixture;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[allow(dead_code)]
#[path = "../../../examples/support/study.rs"]
mod study;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn repeated_init_cannot_replace_the_enrolled_actor_or_collection() {
    use study::StudyProgress;
    use weekend_db::{
        Database, Error, Limits,
        crdt::{Policy, Replica},
    };

    let root = fixture::Root::new("init");
    let file = root.0.join("study.wdb");
    let init = |actor: &str, id: &str| {
        Command::new(env!("CARGO_BIN_EXE_study-peer"))
            .arg("init")
            .arg(&file)
            .args([actor, id])
            .captured()
            .unwrap()
    };
    let id = "0123456789abcdef0123456789abcdef";
    assert!(init("b", id).status.success());
    let original = std::fs::read(&file).unwrap();
    assert!(!init("a", fixture::ID).status.success());
    assert_eq!(std::fs::read(&file).unwrap(), original);

    let db = Database::open_file(&file, Limits::default()).unwrap();
    let policy = Policy {
        collection: 0x0123456789abcdef0123456789abcdef_u128.to_be_bytes(),
        generation: 7,
        actors: [[1; 16], [2; 16]],
    };
    let open =
        |policy, actor| Replica::<StudyProgress>::open(&db, db.collection_id(1), policy, actor);
    assert_eq!(open(policy, [1; 16]).err(), Some(Error::ForeignStore));
    assert_eq!(
        open(
            Policy {
                collection: [0x11; 16],
                ..policy
            },
            [2; 16]
        )
        .err(),
        Some(Error::ForeignStore)
    );
    assert_eq!(
        open(
            Policy {
                generation: 8,
                ..policy
            },
            [2; 16]
        )
        .err(),
        Some(Error::Conflict)
    );
    let replica = open(policy, [2; 16]).unwrap();
    assert_eq!(db.snapshot().revision(), 2);
    assert_eq!(replica.read().unwrap(), StudyProgress::default());
}

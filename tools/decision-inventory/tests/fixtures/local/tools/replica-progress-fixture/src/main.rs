use tests_local::args as fixture_args;
#[cfg(test)]
mod tests_local {
    use std::cell::RefCell;
    thread_local! {static ARGS:RefCell<Vec<String>>=const { RefCell::new(Vec::new()) };}
    pub(super) fn args() -> std::vec::IntoIter<String> {
        ARGS.take().into_iter()
    }
    #[test]
    fn current_and_retained_rows() {
        let path = std::env::temp_dir().join(format!("replica-input-{}.wdb", std::process::id()));
        for (step, revision) in [("create", 3), ("check", 3), ("advance", 4), ("check", 4)] {
            ARGS.set(vec![
                "replica".into(),
                step.into(),
                path.to_str().unwrap().into(),
                revision.to_string(),
            ]);
            super::main();
        }
        std::fs::remove_file(&path).unwrap();
        ARGS.set(vec![
            "replica".into(),
            "unknown".into(),
            path.to_str().unwrap().into(),
        ]);
        let failure = std::panic::catch_unwind(super::main).err();
        assert_eq!(
            failure
                .as_ref()
                .and_then(|error| error.downcast_ref::<&str>()),
            Some(&"fixture command")
        );
        assert!(!path.exists());
    }

    // Dispatch transcript only. The controller owns the destination and
    // the platform-specific credential generation runs elsewhere.
    thread_local! {
        static DESTINATIONS: RefCell<Vec<std::path::PathBuf>> = const { RefCell::new(Vec::new()) };
    }
    pub(super) fn record(path: &std::path::Path) {
        DESTINATIONS.with_borrow_mut(|calls| calls.push(path.to_owned()));
    }

    #[test]
    fn all_commands_have_distinct_effects() {
        let path =
            std::env::temp_dir().join(format!("replica-dispatch-{}.wdb", std::process::id()));
        let command = |name: &str| {
            ARGS.set(vec![
                "replica".into(),
                name.into(),
                path.to_str().unwrap().into(),
                "4".into(),
            ]);
            super::main();
        };
        command("keygen");
        assert_eq!(DESTINATIONS.take(), [path.clone()]);
        assert!(!path.exists());
        command("create");
        assert!(path.is_file());
        command("advance");
        {
            let db = super::Database::open_file(&path, super::Limits::default()).unwrap();
            assert_eq!(db.snapshot().revision(), 4);
            assert_eq!(db.retained_snapshot(1).unwrap().revision(), 2);
        }
        // A stale expected revision must be rejected even on a healthy file.
        ARGS.set(vec![
            "replica".into(),
            "check".into(),
            path.to_str().unwrap().into(),
            "3".into(),
        ]);
        let response = std::panic::catch_unwind(super::main).err();
        std::fs::remove_file(path).unwrap();
        let failure = response.as_ref().and_then(|e| e.downcast_ref::<String>());
        assert!(failure.is_some_and(|s| s.contains("left: 4") && s.contains("right: 3")));
    }
}

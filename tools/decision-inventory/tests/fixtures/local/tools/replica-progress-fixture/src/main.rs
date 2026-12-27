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
}

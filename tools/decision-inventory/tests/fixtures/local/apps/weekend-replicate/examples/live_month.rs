// Only the diagnostic and termination calls in the native arm are recorded.
// The test calls main with the same private argv as the native fixtures.
#[cfg(all(test, unix))]
thread_local! {
    static EVENTS:std::cell::RefCell<Vec<String>>=const{std::cell::RefCell::new(Vec::new())};
}
#[cfg(all(test, unix))]
fn warn(error: &impl std::fmt::Display) {
    EVENTS.with_borrow_mut(|events| events.push(error.to_string()));
}
#[cfg(all(test, unix))]
fn stop(code: i32) {
    EVENTS.with_borrow_mut(|events| events.push(format!("exit {code}")));
}
#[cfg(all(test, unix))]
mod tests_local {
    use super::*;

    #[test]
    fn entry_records_the_native_error_and_only_then_exits() -> std::io::Result<()> {
        struct Private(std::path::PathBuf);
        impl Drop for Private {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root = std::env::temp_dir().join(format!("live-entry-{}", std::process::id()));
        std::fs::create_dir(&root)?;
        let tmp = Private(root);
        let source = tmp.0.join("source");
        native::example_args(vec![
            "live_month".into(),
            "verify-follower".into(),
            source.clone().into(),
            "invalid".into(),
        ]);
        main();
        assert_eq!(EVENTS.take(), ["expected 32 hexadecimal digits", "exit 1"]);
        assert!(!source.exists());

        native::example_args(vec![
            "live_month".into(),
            "seed".into(),
            source.clone().into(),
        ]);
        main();
        assert!(EVENTS.take().is_empty());
        assert!(source.is_file());
        Ok(())
    }
}

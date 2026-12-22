// Appended to both comparison binaries in disposable builds. Supply the same
// inputs and check the complete emitted samples against a shared fixed oracle.
use sim::record;
mod sim {
    use std::cell::RefCell;
    thread_local! {
        static ARGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        pub(super) static REPORT: RefCell<Option<String>> = const { RefCell::new(None) };
    }
    macro_rules! record {
        ($($arg:tt)*) => {
            assert!(crate::sim::REPORT.replace(Some(format!($($arg)*) )).is_none())
        }
    }
    pub(super) use record;

    pub(super) fn args() -> std::vec::IntoIter<String> {
        ARGS.take().into_iter()
    }
    #[allow(dead_code)]
    pub(super) fn args_os() -> impl Iterator<Item = std::ffi::OsString> {
        args().map(Into::into)
    }
    #[allow(dead_code)]
    pub(super) fn var(name: &str) -> Result<&'static str, ()> {
        assert_eq!(name, "WEEKEND_DB_SOURCE_ID");
        Ok(weekend_db::version::SOURCE_ID)
    }
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    // main returns () in the engine binary and Result in the comparator.
    trait Completed {
        fn check(self);
    }
    impl Completed for () {
        fn check(self) {}
    }
    impl<E: std::fmt::Debug> Completed for Result<(), E> {
        fn check(self) {
            assert!(self.is_ok(), "comparison failed: {self:?}");
        }
    }
    #[test]
    fn exact_history_and_samples_with_and_without_pacing() {
        let path = std::env::temp_dir().join(format!("comparison-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        let root = Scratch(path);
        for paced in [false, true] {
            let output = root.0.join(if paced { "scheduled" } else { "immediate" });
            let mut args = vec!["compare".to_owned(), output.to_str().unwrap().to_owned()];
            args.extend(["5", "5", "3", "32", "2", "2"].map(String::from));
            if paced {
                args.push("1000".into());
            }
            ARGS.set(args);
            super::main().check();
            let report = REPORT.take();
            assert!(report.is_some());
            let report: serde_json::Value = serde_json::from_str(&report.unwrap()).unwrap();
            // Epochs 5 (current), 2, 4, 5. The digest was computed by
            // replaying each three-key batch forward over a five-key array.
            assert_eq!(report["oracle_digest"], 7356208835827641349_u64);
            assert_eq!(report["history_count"], 3);
            for (key, count) in [
                ("commit_ns", 5),
                ("transaction_ns", 5),
                ("pin_ns", 3),
                ("reopen_ns", 2),
                ("reopen_verify_ns", 2),
                ("write_arrivals_ns", if paced { 5 } else { 0 }),
            ] {
                assert_eq!(report[key].as_array().map(Vec::len), Some(count), "{key}");
            }
            assert_eq!(report["write_period_us"].as_u64(), paced.then_some(1000));
        }
    }
}

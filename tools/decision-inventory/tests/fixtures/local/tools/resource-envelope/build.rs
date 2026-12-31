// Run the original decision on archived source files without enabling the cfg
// in any Cargo dependency or emitting directives to a parent process.
#[cfg(test)]
mod m {
    macro_rules! out {
        ($($arg:tt)*) => {crate::archived::record(format!($($arg)*))};
    }
    pub(super) use out;
}
#[cfg(test)]
mod archived {
    use std::{cell::RefCell, fs, path::PathBuf};
    thread_local! {
        static DIRECTIVES: RefCell<Vec<String>> = const {RefCell::new(Vec::new())};
    }
    pub fn record(s: String) {
        DIRECTIVES.with_borrow_mut(|d| d.push(s));
    }
    pub fn manifest() -> PathBuf {
        std::env::temp_dir()
            .join(format!("driver-{}", std::process::id()))
            .join("tools/resource-envelope")
    }
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn legacy_hook_only_for_the_archived_source() {
        let dir = manifest();
        let root = dir.parent().unwrap().parent().unwrap();
        fs::create_dir(root).unwrap();
        let _scratch = Scratch(root.to_owned());
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir(root.join("src")).unwrap();
        let path = dir.join("../../src/engine.rs");
        for (source, legacy) in [
            ("pub fn fail_allocations_after_n(n: usize) {}", false),
            ("pub fn fail_allocations_after(n: usize) {}", true),
        ] {
            fs::write(&path, source).unwrap();
            super::main();
            let mut expected = vec![
                format!("cargo:rerun-if-changed={}", path.display()),
                "cargo:rustc-check-cfg=cfg(legacy_allocation_hook)".to_owned(),
            ];
            if legacy {
                expected.push("cargo:rustc-cfg=legacy_allocation_hook".to_owned());
            }
            assert_eq!(DIRECTIVES.take(), expected);
        }
    }
}

#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn instrumentation_updates_only_the_requested_independent_copies() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "frozen-probe").unwrap();
        let root = temp.path();
        let memory = root.join("src/memory.rs");
        let codec = root.join("src/storage/codec.rs");
        let module = root.join("src/storage/mod.rs");
        fs::create_dir_all(codec.parent().unwrap()).unwrap();
        for mode in [Probe::Cache, Probe::Growth] {
            fs::write(&memory, include_str!("../../src/memory.rs")).unwrap();
            fs::write(&codec, include_str!("../../src/storage/codec.rs")).unwrap();
            fs::write(&module, "mod codec;\n").unwrap();
            assert!(instrument(root, mode).is_ok());
            let report = fs::read_to_string(&memory).unwrap();
            assert_eq!(report.matches("VEC_GROWS.fetch_add(").count(), 1);
            assert_eq!(
                report
                    .matches("crate::storage::report_cache_work();")
                    .count(),
                usize::from(mode == Probe::Cache)
            );
            let read = || [&memory, &codec, &module].map(|p| fs::read_to_string(p).unwrap());
            let current = read();
            assert_eq!(
                current[1].matches("CACHE_WORK").count(),
                usize::from(mode == Probe::Cache)
            );
            assert_eq!(
                current[2].contains("codec::report_cache_work()"),
                mode == Probe::Cache
            );
            assert!(instrument(root, mode).is_err());
            assert_eq!(current, read());
        }
        fs::write(&memory, include_str!("../../src/memory.rs")).unwrap();
        fs::write(&module, "fn report_cache_work() {}").unwrap();
        assert!(
            instrument(root, Probe::Cache)
                .unwrap_err()
                .to_string()
                .contains("already instrumented storage module")
        );
        assert_eq!(
            fs::read_to_string(&memory).unwrap(),
            include_str!("../../src/memory.rs")
        );
        assert_eq!(
            fs::read_to_string(&codec).unwrap(),
            include_str!("../../src/storage/codec.rs")
        );
    }
}

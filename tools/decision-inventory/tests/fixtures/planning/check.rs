#[cfg(test)]
mod tests_planning {
    use super::*;
    #[test]
    fn dry_run_never_invokes_a_command_or_creates_build_outputs() {
        let tmp = Scratch::new(&std::env::temp_dir(), "dry-run").unwrap();
        let root = tmp.path();
        let mut runner = Run::new(root.to_owned());
        runner.env.insert(path("PATH"), path(root.join("missing")));
        runner
            .env
            .insert(path("CARGO_TARGET_DIR"), path("relative target"));
        for platform in [Platform::Mac, Platform::Linux, Platform::Windows] {
            run(&mut runner, platform, false, true).unwrap();
            assert!(runner.commands.is_empty());
            assert_eq!(std::fs::read_dir(root).unwrap().count(), 0);
        }
    }
}

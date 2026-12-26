#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn unrecognized_platform_cannot_reuse_another_compiler_triple() {
        let text = "rustc 1.100.0 (build)\nhost: x86_64-unknown-linux-gnu\nrelease: 1.100.0";
        assert!(compiler(text, "linux").is_ok());
        let other = compiler(text, "unknown");
        assert_eq!(
            other.err().map(|e| e.to_string()).as_deref(),
            Some("unsupported host")
        );
    }
}

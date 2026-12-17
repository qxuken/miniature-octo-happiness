#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn each_target_uses_the_required_file_names_and_link_flags() {
        assert_eq!(
            artifacts(Platform::Mac).ok(),
            Some(vec!["libweekend_db.dylib"])
        );
        assert_eq!(
            artifacts(Platform::Linux).ok(),
            Some(vec!["libweekend_db.so"])
        );
        assert!(artifacts(Platform::Other).is_err());
        assert_eq!(
            artifacts(Platform::Windows).ok(),
            Some(vec!["weekend_db.dll", "weekend_db.dll.lib"])
        );
        assert_eq!(
            library_flags(Platform::Mac),
            cmd([
                "-C",
                "link-arg=-Wl,-install_name,@rpath/libweekend_db.dylib"
            ])
        );
        assert_eq!(
            library_flags(Platform::Linux),
            cmd(["-C", "link-arg=-Wl,-soname,libweekend_db.so"])
        );
        assert!(library_flags(Platform::Windows).is_empty());
    }
}

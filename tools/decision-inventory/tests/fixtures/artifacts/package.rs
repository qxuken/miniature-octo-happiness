#[cfg(test)]
mod tests_artifacts {
    use super::*;

    #[test]
    fn exports_and_command_words_preserve_exact_identity() -> Result<()> {
        let header = "enum wdb_code { A }; void wdb_open(void); int wdb_close (void);";
        verify_exports(header, "000 T _wdb_open\n004 T wdb_close\n")?;
        for symbols in [
            "wdb_open",
            "wdb_open wdb_close wdb_extra",
            "wdb_open2 wdb_close",
            "",
        ] {
            assert!(verify_exports(header, symbols).is_err(), "{symbols}");
        }
        assert!(verify_exports("struct wdb_code;", "").is_err());
        assert_eq!(strings(&json!(["a b", "", "c"]))?, cmd(["a b", "", "c"]));
        for bad in [json!(["ok", 1]), Value::Null] {
            assert!(strings(&bad).is_err())
        }
        Ok(())
    }

    #[test]
    fn package_review_keeps_prior_objections_and_requires_requested_profile() -> Result<()> {
        let mut e = json!({});
        for (complete, key) in [(true, "a"), (false, "b"), (true, "c")] {
            add_attribution(
                &mut e,
                &json!({"attribution_inputs_complete":complete,"review_items":[key]}),
            )?;
        }
        assert_eq!(
            e,
            json!({"attribution_inputs_complete":false,"attribution_review_items":["a","b","c"]})
        );
        for missing in [json!({}), json!({"attribution_inputs_complete":true})] {
            assert!(add_attribution(&mut e, &missing).is_err());
        }
        for native in [true, false] {
            for isolated in [true, false] {
                for requested in [true, false] {
                    let info = json!({"native_compile_verified":native,"linux_isolation_verified":isolated});
                    assert_eq!(
                        require_source_profile(&info, requested).is_ok(),
                        native && (!requested || isolated)
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn package_source_pins_include_untracked_inputs_and_skip_output() -> Result<()> {
        let dir = Scratch::new(&std::env::temp_dir(), "package-pins")?;
        let root = dir.path();
        let mut run = Run::new(root.to_path_buf());
        for key in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
        ] {
            run.env.remove(std::ffi::OsStr::new(key));
        }
        run.capture(&cmd(["git", "init", "-q"]))?;
        fs::write(root.join("tracked"), "first")?;
        run.capture(&cmd(["git", "add", "-f", "tracked"]))?;
        fs::write(root.join("untracked"), "second")?;
        let output = root.join("out");
        fs::create_dir(&output)?;
        fs::write(output.join("receipt"), "ignored")?;
        let pins = source_hashes(&mut run, &output)?;
        assert_eq!(
            pins,
            BTreeMap::from([
                ("tracked".into(), sha(&root.join("tracked"))?),
                ("untracked".into(), sha(&root.join("untracked"))?)
            ])
        );
        fs::write(root.join("tracked"), "changed")?;
        assert_ne!(source_hashes(&mut run, &output)?, pins);
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::coverage::tests_artifacts::script;

    #[test]
    fn discovery_parses_private_utf16_and_only_plans_packaged_consumers() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "discovery")?;
        let root = tmp.path();
        let installer = root.join("Microsoft Visual Studio/Installer/vswhere.exe");
        fs::create_dir_all(installer.parent().unwrap())?;
        let bin = root.join("private");
        let tools = root.join("tools with spaces");
        fs::create_dir(&bin)?;
        fs::create_dir(&tools)?;
        // Only the discovery protocol is simulated. No native compiler is invoked.
        script(&installer, r#"test "$1" = -utf8; printf '%s\n' "$FIXTURE""#)?;
        script(
            &bin.join("cmd.exe"),
            r#"test "$1 $2 $3" = '/d /u /c'; test -f "$4"; exec /bin/cat "$FIXTURE/environment.bin""#,
        )?;
        for name in ["cl.exe", "dumpbin.exe", "odin"] {
            script(&tools.join(name), "exit 11")?;
        }
        let text = format!(
            "Path={}\r\nVCToolsVersion=14.1\r\nWindowsSDKVersion=10\r\nUCRTVersion=7\r\nunrelated=private\r\n",
            tools.display()
        );
        let payload: Vec<_> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let mut driver = Run::new(root.to_owned());
        driver.env = BTreeMap::from([
            (path("PATH"), path(&bin)),
            (path("ProgramFiles(x86)"), path(root)),
            (path("FIXTURE"), path(root)),
        ]);
        assert!(plan(&driver, Platform::Windows, root, false).is_err());
        for malformed in [&payload[..1], &[0, 216][..]] {
            fs::write(root.join("environment.bin"), malformed)?;
            assert!(compiler_environment(&mut driver, root).is_err());
        }
        fs::write(root.join("environment.bin"), payload)?;
        driver.env = compiler_environment(&mut driver, root)?;
        assert_eq!(driver.env[&path("Path")], path(&tools));
        assert_eq!(compiler_environment(&mut driver, root)?, driver.env);
        let output = root.join("package");
        let result = plan(&driver, Platform::Windows, &output, true)?;
        assert_eq!(
            result["windows_toolchain"],
            json!({"vctoolsversion":"14.1","windowssdkversion":"10","ucrtversion":"7"})
        );
        assert!(!result["windows_toolchain"].to_string().contains("private"));
        assert_eq!(
            result["symbols"],
            json!([
                tools.join("dumpbin.exe"),
                "/nologo",
                "/exports",
                output.join("weekend_db.dll")
            ])
        );
        assert_eq!(result["dependencies"].as_array().unwrap().len(), 4);
        assert_eq!(
            result["runtime_dependencies"],
            json!([
                tools.join("dumpbin.exe"),
                "/nologo",
                "/dependents",
                output.join("weekend_db.dll")
            ])
        );
        for name in ["cl.exe", "dumpbin.exe"] {
            assert_eq!(result["windows_tool_sha256"][name], sha(&tools.join(name))?);
        }
        assert_eq!(
            result["odin"]["command"][5],
            "-define:WEEKEND_DB_LIBRARY=../../weekend_db.dll.lib"
        );
        let sdk = driver.env.remove(&path("WindowsSDKVersion")).unwrap();
        assert!(plan(&driver, Platform::Windows, &output, true).is_err());
        driver.env.insert(path("WindowsSDKVersion"), sdk);
        fs::remove_file(tools.join("dumpbin.exe"))?;
        assert!(plan(&driver, Platform::Windows, &output, true).is_err());
        Ok(())
    }

    #[test]
    fn overrides_require_utf8_and_distinct_config_precedence() -> Result<()> {
        use std::os::unix::ffi::OsStringExt;
        let tmp = Scratch::new(&std::env::temp_dir(), "config")?;
        let root = tmp.path();
        let home = root.join("home");
        let mut values = BTreeMap::from([(path("HOME"), path(&home))]);
        for (raw, expected) in [
            ("~", home.clone()),
            ("~/alt", home.join("alt")),
            (r"~\alt", home.join("alt")),
            ("local", root.join("local")),
        ] {
            values.insert(path("CARGO_HOME"), path(raw));
            assert_eq!(cargo_home(root, &values)?, expected);
        }
        let global = root.join("local/config");
        let project = root.join(".cargo/config.toml");
        for file in [&global, &project] {
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, "active")?;
        }
        fs::write(root.join("local/config.toml"), "ignored")?;
        let report = configuration(root, &values)?;
        for file in [&global, &project] {
            assert_eq!(
                report["cargo_config_sha256"][file.to_str().unwrap()],
                sha(file)?
            );
        }
        assert!(
            report["cargo_config_sha256"]
                .get(root.join("local/config.toml").to_str().unwrap())
                .is_none()
        );
        for key in ["CARGO_HOME", "RUSTFLAGS", "CARGO_TARGET_CUSTOM"] {
            let mut invalid = values.clone();
            invalid.insert(path(key), OsString::from_vec(vec![255]));
            assert!(configuration(root, &invalid).is_err());
        }
        Ok(())
    }
}

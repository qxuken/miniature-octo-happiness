#[cfg(unix)]
use crate::support::win_host;

#[cfg(all(test, unix))]
mod tests_artifacts {
    fn recorded_consumers(fail: usize) -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "private-consumers")?;
        let root = temp.path();
        let mut run = Run::new(root.to_owned());
        run.env = BTreeMap::from([
            (path("PATH"), path(root)),
            (path("PRIVATE_CONSUMERS"), path(root)),
            (path("FAIL_STEP"), path(fail.to_string())),
        ]);
        fs::create_dir(root.join("include"))?;
        fs::write(root.join("include/weekend_db.h"), "header")?;
        fs::write(root.join("weekend_db.dll"), "library")?;
        fs::write(root.join("weekend_db.dll.lib"), "import")?;
        script(&root.join("cl.exe"), "exit 97")?;
        let opts = WindowsConsumers {
            library: root.join("weekend_db.dll"),
        };
        let result = windows_consumers(&mut run, opts);
        assert_eq!(result.is_ok(), fail == 0, "{result:?}");
        assert_eq!(run.commands.len(), if fail == 0 { 4 } else { fail });
        for (i, command) in run.commands.iter().enumerate() {
            let args = command.as_array().unwrap();
            let c = i < 2;
            let exe = if c {
                "consumer-c.exe"
            } else {
                "consumer-cpp.exe"
            };
            if i % 2 == 0 {
                assert_eq!(args[0], json!(root.join("cl.exe")));
                assert_eq!(args[5], if c { "/TC" } else { "/TP" });
                assert_eq!(args[6], if c { "/std:c11" } else { "/std:c++17" });
                assert!(args[10].as_str().unwrap().ends_with(exe));
                let imports = Path::new(args.last().unwrap().as_str().unwrap());
                assert!(imports.ends_with("weekend_db.dll.lib"));
                assert!(!imports.parent().unwrap().try_exists()?);
            } else {
                assert_eq!(args.len(), 1);
                assert_eq!(
                    run.commands[i - 1][10],
                    format!("/Fe{}", args[0].as_str().unwrap())
                );
            }
        }
        Ok(())
    }

    #[test]
    fn windows_paths_search_all_declared_extensions_and_use_the_profile_directory() -> Result<()> {
        use crate::support::with_host;
        use std::os::unix::fs::PermissionsExt;
        let tmp = Scratch::new(&std::env::temp_dir(), "which-contract")?;
        let root = tmp.path();
        for name in ["app.CMD", "explicit.exe.CMD"] {
            fs::write(root.join(name), [])?;
            fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o700))?;
        }
        let mut config = BTreeMap::from([
            (path("Home"), path(root.join("unix"))),
            (path("HOME"), path(root.join("unix"))),
            (path("userprofile"), path(root.join("profile"))),
            (path("Path"), path(root)),
            (path("PathExt"), path(".EXE;.CMD")),
        ]);
        let search = |os, name: &str, values: &_| with_host(os, || which(OsStr::new(name), values));
        assert_eq!(
            search("windows", "app", &config),
            Some(root.join("app.CMD"))
        );
        assert_eq!(search("windows", "explicit.exe", &config), None);
        assert_eq!(search("linux", "app", &config), None);
        assert_eq!(
            with_host("windows", || cargo_home(root, &config)).ok(),
            Some(root.join("profile/.cargo"))
        );
        config.insert(path("cargo_home"), path("~/cache"));
        assert_eq!(
            with_host("windows", || cargo_home(root, &config)).ok(),
            Some(root.join("profile/cache"))
        );
        assert_eq!(
            with_host("linux", || cargo_home(root, &config)).ok(),
            Some(root.join("unix/.cargo"))
        );
        config.remove(OsStr::new("userprofile"));
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            let expected = root.join(profile).join("cache");
            assert_eq!(
                with_host("windows", || cargo_home(root, &config)).ok(),
                Some(expected)
            );
        } else {
            assert!(with_host("windows", || cargo_home(root, &config)).is_err());
        }
        config.insert(path("PathExt"), path(".EXE"));
        assert_eq!(search("windows", "app", &config), None);
        fs::rename(root.join("app.CMD"), root.join("app.EXE"))?;
        assert_eq!(
            search("windows", "app", &config),
            Some(root.join("app.EXE"))
        );
        Ok(())
    }
    #[test]
    fn offline_windows_consumers_stage_each_build_then_execute_in_order() -> Result<()> {
        recorded_consumers(0)
    }
    #[test]
    fn offline_windows_consumers_stop_after_first_unsuccessful_step() -> Result<()> {
        for n in 1..=4 {
            recorded_consumers(n)?;
        }
        Ok(())
    }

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

#[cfg(all(test, unix))]
use offline::Record;
#[cfg(all(test, unix))]
mod offline {
    use super::*;
    pub(super) fn allowed(run: &Run) -> bool {
        run.env
            .get(OsStr::new("PRIVATE_CONSUMERS"))
            .is_some_and(|dir| Path::new(dir) == run.root)
    }
    pub(super) fn env(run: &Run, dir: &Path) -> Result<BTreeMap<OsString, OsString>> {
        ensure!(
            allowed(run) && dir.is_dir(),
            "unexpected consumer environment"
        );
        Ok(run.env.clone())
    }
    pub(super) trait Record {
        fn record(&mut self, args: &[OsString]) -> Result<()>;
    }
    impl Record for Run {
        fn record(&mut self, args: &[OsString]) -> Result<()> {
            self.commands.push(command_json(args)?);
            let step = self.commands.len();
            ensure!(allowed(self) && step <= 4, "unexpected command");
            if step % 2 == 1 {
                let imports = Path::new(args.last().unwrap());
                let dir = imports.parent().unwrap();
                ensure!(
                    fs::read(imports)? == b"import"
                        && fs::read(dir.join("weekend_db.dll"))? == b"library"
                        && fs::read(dir.join("weekend_db.h"))? == b"header",
                    "wrong consumer inputs"
                );
            }
            ensure!(
                self.env.get(OsStr::new("FAIL_STEP")) != Some(&path(step.to_string())),
                "synthetic rejection at {step}"
            );
            Ok(())
        }
    }
}

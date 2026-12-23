#[cfg(all(test, unix))]
mod tests_planning {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn configuration_keeps_each_override_family_and_ancestor() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "compiler-env")?;
        let root = tmp.path().join("workspace/project");
        let project = root.join(".cargo/config.toml");
        let workspace = root.parent().unwrap().join(".cargo/config");
        let home = tmp.path().join("home/.cargo/config.toml");
        for file in [&project, &workspace, &home] {
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, file.to_string_lossy().as_bytes())?;
        }
        let mut env = BTreeMap::from([
            (path("HOME"), path(tmp.path().join("home"))),
            (path("UNRELATED"), path("ignored")),
        ]);
        let mut overrides = BTreeMap::new();
        for name in [
            "CC",
            "CARGO_PROFILE_DEV_DEBUG",
            "CARGO_BUILD_TARGET",
            "CARGO_TARGET_XYZ_LINKER",
        ] {
            let value = format!("value-{name}");
            env.insert(path(name), path(&value));
            overrides.insert(name, format!("{:x}", Sha256::digest(value.as_bytes())));
        }
        let record = configuration(&root, &env)?;
        assert_eq!(record["override_sha256"], json!(overrides));
        for file in [&project, &workspace, &home] {
            assert_eq!(
                record["cargo_config_sha256"][file.to_str().unwrap()],
                sha(file)?
            );
        }
        Ok(())
    }

    #[test]
    fn consumer_commands_bind_each_language_to_its_compiler_and_host() -> Result<()> {
        let root = Path::new("test tree");
        let output = root.join("output");
        for (explicit, c, cpp) in [(false, "cc", "c++"), (true, "custom-cc", "custom-cxx")] {
            let mut run = Run::new(root.into());
            run.env.clear();
            if explicit {
                run.env.insert(path("CC"), path(c));
                run.env.insert(path("CXX"), path(cpp));
            }
            for platform in [Platform::Mac, Platform::Linux] {
                let record = plan(&run, platform, &output, false)?;
                for (i, compiler) in [c, cpp].into_iter().enumerate() {
                    let row = &record["consumers"][i];
                    assert_eq!(row["version"], json!([compiler, "--version"]));
                    assert_eq!(row["command"][0], compiler);
                    assert_eq!(row["command"][2], ["c", "c++"][i]);
                    assert_eq!(row["command"][3], ["-std=c11", "-std=c++17"][i]);
                }
                let lib = output.join(platform.library());
                let symbols = if platform == Platform::Mac {
                    json!(["nm", "-gU", lib])
                } else {
                    json!(["nm", "-D", "--defined-only", lib])
                };
                assert_eq!(record["symbols"], symbols);
            }
            assert!(run.commands.is_empty());
        }
        Ok(())
    }

    #[test]
    fn path_search_skips_directories_and_nonexecutables_before_second_candidate() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "which")?;
        let first = tmp.path().join("one");
        let second = tmp.path().join("two");
        fs::create_dir(&first)?;
        fs::create_dir(&second)?;
        let values = BTreeMap::from([(path("PATH"), std::env::join_paths([&first, &second])?)]);
        let name = OsStr::new("probe");
        let candidate = second.join(name);
        fs::create_dir(first.join(name))?;
        fs::write(&candidate, "inert")?;
        fs::set_permissions(&candidate, fs::Permissions::from_mode(0o600))?;
        assert_eq!(which(name, &values), None);
        fs::set_permissions(&candidate, fs::Permissions::from_mode(0o700))?;
        assert_eq!(which(name, &values), Some(candidate));
        Ok(())
    }

    #[test]
    fn all_windows_identity_fields_survive_case_folding() {
        let values = BTreeMap::from([
            (path("VCToolsVersion"), path("14")),
            (path("WindowsSDKVersion"), path("10")),
            (path("UCRTVersion"), path("7")),
            (path("VSCMD_ARG_TGT_ARCH"), path("x64")),
        ]);
        let identity = windows_identity(&values);
        assert_eq!(
            identity.ok(),
            Some(
                json!({"vctoolsversion":"14","windowssdkversion":"10","ucrtversion":"7","vscmd_arg_tgt_arch":"x64"})
            )
        );
    }

    #[test]
    fn package_plans_bind_compilers_and_dependencies_without_executing_them() {
        let tmp = Scratch::new(&std::env::temp_dir(), "toolchain-plan").unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let output = root.join("output with spaces");
        let mut run = Run::new(root.clone());
        run.env = BTreeMap::from([
            (path("PATH"), path(&root)),
            (path("VCToolsVersion"), path("14")),
            (path("WindowsSDKVersion"), path("10")),
        ]);
        assert!(plan(&run, Platform::Linux, &output, true).is_err());
        assert!(plan(&run, Platform::Windows, &output, false).is_err());
        for name in ["cl.exe", "dumpbin.exe", "odin"] {
            let file = root.join(name);
            fs::write(&file, name).unwrap();
            fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
        }
        for (host, lib, odin_name) in [
            (Platform::Windows, "weekend_db.dll", "consumer-odin.exe"),
            (Platform::Mac, "libweekend_db.dylib", "consumer-odin"),
            (Platform::Linux, "libweekend_db.so", "consumer-odin"),
        ] {
            let info = plan(&run, host, &output, true).unwrap();
            assert_eq!(info["artifacts"][0], lib);
            assert_eq!(info["odin"]["compiler"], json!(root.join("odin")));
            assert_eq!(info["odin"]["executable"], json!(output.join(odin_name)));
            let deps = info["dependencies"].as_array().unwrap();
            assert_eq!(deps.len(), 4);
            assert_eq!(deps[0]["artifact"], lib);
            assert_eq!(deps[3]["artifact"], odin_name);
            assert_eq!(info["runtime_dependencies"], deps[0]["command"]);
            if host == Platform::Windows {
                for name in ["cl.exe", "dumpbin.exe"] {
                    assert_eq!(
                        info["windows_tool_sha256"][name],
                        sha(&root.join(name)).unwrap()
                    );
                }
            }
            assert_eq!(
                plan(&run, host, &output, false).unwrap()["dependencies"]
                    .as_array()
                    .unwrap()
                    .len(),
                3
            );
        }
        assert!(run.commands.is_empty());
    }
}

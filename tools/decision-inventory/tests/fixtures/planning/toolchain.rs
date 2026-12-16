#[cfg(all(test, unix))]
mod tests_planning {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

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

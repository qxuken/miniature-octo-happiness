//! Only in the disposable test compilation, select a second platform's
//! controller path with private inputs. Retain the original decision offsets,
//! and refuse to adapt unknown controller syntax.
pub(super) fn adapt(file: &str, src: &str) -> String {
    if !cfg!(unix) {
        return src.to_owned();
    }
    // Reuse the ordinary fixture paths unless a single test thread explicitly
    // requests the extra controller. No native Windows API is enabled.
    let edits: &[(&str, &str)] = match file {
        "xtask/src/support.rs" => &[
            (
                "#[cfg(windows)]\n        {\n            drop(self.command(args)?);",
                "if win()\n        {\n            drop(self.command(args)?);",
            ),
            ("self.private_deadline.map_or", "deadline().map_or"),
            (
                "#[cfg(not(windows))]\n        {\n            let out = self.command(args)?.output()?;",
                "else\n        {\n            let out = self.command(args)?.output()?;",
            ),
        ],
        "xtask/src/incident_recovery.rs" => &[
            (
                "#[cfg(unix)]\n    {\n        use std::os::unix::fs::PermissionsExt;",
                "if !win()\n    {\n        use std::os::unix::fs::PermissionsExt;",
            ),
            (
                "#[cfg(windows)]\n    {\n        let mut permissions = fs::metadata(file)?.permissions();",
                "else\n    {\n        let mut permissions = fs::metadata(file)?.permissions();",
            ),
            (
                "fs::OpenOptions::new()\n                .write(true)\n                .open(file)",
                "open_for_write(file)\n\n",
            ),
        ],
        "xtask/src/abi.rs" => &[
            (
                "#[cfg(not(unix))]\nuse anyhow::Context;",
                "#[cfg(test)]\nuse anyhow::Context;",
            ),
            (
                "#[cfg(unix)]\n            let bytes = {",
                "let bytes =\n            if !win() {",
            ),
            (
                "};\n            #[cfg(not(unix))]\n            let bytes = file",
                "}\n            else {\n                        file",
            ),
            (
                "                .to_vec();\n            raw = std::ptr::null_mut();",
                "               .to_vec()};\n            raw = std::ptr::null_mut();",
            ),
        ],
        "xtask/src/msrv.rs" => &[
            (
                "#[cfg(windows)]\n        c.command(",
                "if win() {\n        c.command(",
            ),
            (
                "    }\n    scratch.close()?;",
                "}   }\n    scratch.close()?;",
            ),
            (
                "#[cfg(target_os = \"linux\")]\n        let host = {",
                "let host = if linux()\n        {",
            ),
            (
                "};\n        #[cfg(target_os = \"macos\")]\n        let host = {",
                "}\n        else\n        {",
            ),
            (
                "\"aarch64-apple-darwin\"\n        };",
                "\"aarch64-apple-darwin\"\n.into() };",
            ),
        ],
        "xtask/src/mutations_windows.rs" => &[
            (
                "#[cfg(windows)]\n    let data = inventory()?;",
                "let data = if(\n    win()){    inventory()?}",
            ),
            (
                "#[cfg(not(windows))]\n    let data = parse_local_set(include_str!(\"../tests/mutations-windows.json\"))?;\n    ensure!(",
                "else {\n               parse_local_set(include_str!(\"../tests/mutations-windows.json\"))?}\n;   ensure!(",
            ),
        ],
        "xtask/src/study_upgrade.rs" => &[
            (
                "    #[cfg(unix)]\n    let mut c = Campaign::detached(",
                "    let mut c;\nif(!win()){ c = Campaign::detached(",
            ),
            (
                "    #[cfg(windows)]\n    let mut c = Campaign::new(",
                "    } else {\n            c = Campaign::new(",
            ),
            (
                "    #[cfg(unix)]\n    c.limits(8 * 1024 * 1024, None)?;\n    let runtime = work.join(",
                "    }\n    c.limits(8 * 1024 * 1024, None)?;\n    let runtime = work.join(",
            ),
            (
                "        #[cfg(windows)]\n        c.restrict_directories(",
                "        if(win()){\n        c.restrict_directories(",
            ),
            (
                "        c.evidence[\"compiler\"] = json!(c.command(cmd([\"rustc\", \"-vV\"])",
                "}       c.evidence[\"compiler\"] = json!(c.command(cmd([\"rustc\", \"-vV\"])",
            ),
            (
                "        #[cfg(unix)]\n        match options.docker_image {",
                "        if(!win()){\n        match options.docker_image {",
            ),
            (
                "        #[cfg(windows)]\n        native(&c)?;\n        ensure!(",
                "        } else {\n        native(&c)?;\n}       ensure!(",
            ),
        ],
        "xtask/src/snapshot_upgrade.rs" => &[
            (
                "    #[cfg(windows)]\n    let required = [\"weekend_db\", \"rcgen\"];\n    #[cfg(unix)]\n    let required = [\"weekend_db\"];",
                "    let required =\n    if win(){ &[\"weekend_db\",\"rcgen\"][..]\n    } else {\n    &[\"weekend_db\"][..] };",
            ),
            (
                "    #[cfg(windows)]\n    let credential_hash = sha(&link.libraries[\"rcgen\"])?;\n    let fixture_bin =",
                "let mut h=None;\n    if win(){h=Some(      sha(&link.libraries[\"rcgen\"])?)\n;}  let fixture_bin =",
            ),
            (
                "    #[cfg(windows)]\n    {\n        ensure!(\n            sha(&link.libraries[\"rcgen\"])? == credential_hash,",
                "if let Some(h)=h\n    {\n        ensure!(\n            sha(&link.libraries[\"rcgen\"])? == h,",
            ),
            (
                "[\"credential_rlib\"] = json!(credential_hash);",
                "[\"credential_rlib\"] = json!(h);",
            ),
            (
                "        #[cfg(unix)]\n        if let Some(linux) = &linux {",
                "        if !win() {\n        if let Some(linux) = &linux {",
            ),
            (
                "        #[cfg(windows)]\n        let scenario = Scenario {\n            endpoints: [&old, &new],\n            source,",
                "        } else {\n        let scenario = Scenario {\n            endpoints: [&old, &new],\n linux:None,source,",
            ),
            (
                "        #[cfg(windows)]\n        scenario.execute(&mut c)?;\n        ensure!(",
                "\n        scenario.execute(&mut c)?;\n}       ensure!(",
            ),
        ],
        _ => return src.to_owned(),
    };
    let mut out = src.to_owned();
    for &(from, to) in edits {
        assert_eq!(out.matches(from).count(), 1, "{file} {from}");
        assert_eq!(from.lines().count(), to.split('\n').count());
        let replacement = from
            .lines()
            .zip(to.split('\n'))
            .map(|(before, after)| {
                assert!(after.len() <= before.len(), "{file} {before} <- {after}");
                format!("{after:width$}", width = before.len())
            })
            .collect::<Vec<_>>()
            .join("\n");
        out = out.replace(from, &replacement);
    }
    assert!(
        src.match_indices("\n").eq(out.match_indices("\n")),
        "{file}"
    );
    assert!(src.match_indices('?').eq(out.match_indices('?')), "{file}");
    out
}

#[cfg(unix)]
#[test]
fn offline_controller_switches_only_accept_the_current_source_layout() {
    for (file, marker) in [
        ("xtask/src/msrv.rs", "#[cfg(windows)]\n        c.command("),
        (
            "xtask/src/incident_recovery.rs",
            "let mut permissions = fs::metadata(file)?.permissions();",
        ),
        ("xtask/src/study_upgrade.rs", "c.restrict_directories("),
        (
            "xtask/src/snapshot_upgrade.rs",
            "let required = [\"weekend_db\", \"rcgen\"];",
        ),
        (
            "xtask/src/mutations_windows.rs",
            "#[cfg(windows)]\n    let data = inventory()?;",
        ),
        ("xtask/src/support.rs", "self.private_deadline.map_or"),
        (
            "xtask/src/abi.rs",
            "#[cfg(not(unix))]\n            let bytes = file",
        ),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(file);
        let original = std::fs::read_to_string(path).unwrap();
        let adjusted = super::fixture_source(file, &original, &serde_json::Value::Null);
        let prefix = &adjusted[..original.len()];
        assert!(
            original.match_indices('?').eq(prefix.match_indices('?')),
            "{file}"
        );
        assert!(syn::parse_file(&adjusted).is_ok(), "{file}");
        let drift = original.replacen(marker, "changed", 1);
        assert!(
            std::panic::catch_unwind(|| super::fixture_source(
                file,
                &drift,
                &serde_json::Value::Null
            ))
            .is_err(),
            "{file}"
        );
    }
}

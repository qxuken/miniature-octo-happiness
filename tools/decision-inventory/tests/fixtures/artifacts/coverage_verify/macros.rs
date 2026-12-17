#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::{coverage::tests_artifacts::fixture, support::Scratch};

    fn export(root: &Path, active: &str) -> Value {
        let module = |name: &str| {
            let covered = u32::from(name == active);
            json!({"filename":root.join(format!("crates/weekend-db-macros/src/{name}.rs")),
                   "summary":{"functions":{"count":3,"covered":1},"branches":{"count":4,"covered":covered},"regions":{"count":8,"covered":covered*2}}})
        };
        json!({"data":[{"totals":{},"files":[module("lib"),module("model"),module("resolution"),module("record")]}]})
    }

    #[test]
    fn derive_summary_rejects_another_active_module_and_missing_entry() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "derive-summary")?;
        let root = temp.path();
        let driver = fixture(root)?;
        let mut c = Campaign::detached(&driver, Path::new("proof"), "derive fixture")?;
        let raw = root.join("123.profraw");
        fs::write(&raw, "raw")?;
        let lib = library(root);
        fs::write(&lib, "inert bytes")?;
        let mut verify = |name: &str, value: &Value| {
            fs::write(root.join("export"), value.to_string())?;
            measure(
                &mut c,
                &root.join("lib/rustlib/fixture/bin"),
                &lib,
                &raw,
                name,
                "Record",
                root,
            )
        };
        let good = export(root, "record");
        assert_eq!(
            verify("active", &good)?,
            json!({"branches":4,"covered_branches":1,"regions":8,"covered_regions":2})
        );
        let mut mixed = good.clone();
        mixed["data"][0]["files"][1]["summary"]["branches"]["covered"] = json!(1);
        assert!(
            verify("mixed", &mixed)
                .unwrap_err()
                .to_string()
                .contains("unexpected module coverage")
        );
        let mut wrong = good;
        wrong["data"][0]["files"].as_array_mut().unwrap().remove(0);
        assert!(
            verify("missing", &wrong)
                .unwrap_err()
                .to_string()
                .contains("missing derive entry")
        );
        Ok(())
    }

    // Supply a complete stage inventory but alter the first saved merged profile.
    // Replay must recheck the source, compiler, diagnostic, PID and regenerated
    // bytes before refusing the receipt. No archived executable is run.
    #[test]
    fn replay_rejects_changed_merged_profile_after_exact_diagnostic() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "derive-receipt")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let cases = root.join("crates/weekend-db-macros/tests/ui/cases.rs");
        fs::create_dir_all(cases.parent().unwrap())?;
        fs::write(
            cases,
            include_bytes!("../../../crates/weekend-db-macros/tests/ui/cases.rs"),
        )?;
        let dir = root.join("saved");
        fs::create_dir_all(dir.join("ui00"))?;
        fs::write(library(&dir), "not an executable")?;
        let version = "synthetic compiler\nhost: fixture";
        let rustc = root.join("bin/rustc");
        let llvm = root.join("lib/rustlib/fixture/bin");
        let tools = json!({"compiler":version,"rustc":sha(&rustc)?,"cov":sha(&llvm.join("llvm-cov"))?,
            "profdata":sha(&llvm.join("llvm-profdata"))?,"flags":Mode::Condition.flags()});
        let mut commands = Vec::new();
        let mut stage = |name: &str, args: Value, out: &str, err: &str| -> Result<()> {
            let code = i32::from(name.starts_with("ui"));
            let report = json!({"pid":23,"returncode":code,"stdout_bytes":out.len(),"stderr_bytes":err.len(),
                "cleanup_verified":true,"cleanup_failure":null,"failure":if code==1{Some("child exit Some(1)")}else{None},
                "cancelled":false,"timed_out":false,"stopped":false});
            let stdout = format!("{name}.stdout.log");
            let stderr = format!("{name}.stderr.log");
            fs::write(dir.join(&stdout), out)?;
            fs::write(dir.join(&stderr), err)?;
            fs::write(dir.join(format!("{name}.process.json")), report.to_string())?;
            commands.push(json!({"name":name,"passed":true,"cwd":root,"argv":args,"exit_code":code,"expected_exit":code,
                "invocation_error":null,"supervision":report,"stdout":stdout,"stderr":stderr}));
            Ok(())
        };
        stage("source", json!(["git", "rev-parse", "HEAD"]), "fixture", "")?;
        stage("dirty", json!(["git", "status", "--porcelain"]), "", "")?;
        stage("compiler", json!([rustc, "-vV"]), version, "")?;
        stage(
            "sysroot",
            json!(["rustc", NIGHTLY, "--print", "sysroot"]),
            root.to_str().unwrap(),
            "",
        )?;
        stage(
            "build",
            json!([
                "cargo",
                NIGHTLY,
                "build",
                "--locked",
                "--offline",
                "-p",
                "weekend-db-macros"
            ]),
            "",
            "",
        )?;
        for (i, (derive, src, message, line, col)) in ui::CASES.into_iter().enumerate() {
            let name = format!("ui{i:02}");
            let file = dir.join(format!("{name}.rs"));
            let error = json!({"level":"error","message":message,"spans":[{"is_primary":true,"file_name":file,"line_start":line,"column_start":col}]});
            let end =
                json!({"level":"error","message":"aborting due to 1 previous error","spans":[]});
            let args = invocation(&rustc, &dir, &name);
            stage(
                &name,
                json!(args.iter().map(|s| s.to_str()).collect::<Vec<_>>()),
                "",
                &format!("{error}\n{end}"),
            )?;
            stage(&format!("merge-{name}"), json!(["merge"]), "", "")?;
            stage(&format!("export-{name}"), json!(["export"]), "", "")?;
            if i == 0 {
                fs::write(
                    file,
                    format!("#[derive(weekend_db_macros::{derive})]\n{src}\n"),
                )?;
                fs::write(
                    root.join("export"),
                    export(root, &derive.to_ascii_lowercase()).to_string(),
                )?;
            }
        }
        fs::write(dir.join("ui00/23.profraw"), "compiler bytes")?;
        fs::write(dir.join("ui00.profdata"), "different")?;
        let original = json!({"passed":true,"cancelled":false,"dirty":false,"collection":true,"directory":dir,
            "source":"fixture","source_hashes":assurance::snapshot(root)?,"tools":tools,"llvm_diagnostics":[],
            "commands":commands,"report":{"library_sha256":sha(&library(&dir))?}});
        let saved = dir.join("evidence.json");
        fs::write(&saved, original.to_string())?;
        let output = root.join("replay");
        let result = run(
            &driver,
            Options {
                output: output.clone(),
                input: Some(dir),
                evidence_sha256: Some(sha(&saved)?),
            },
        );
        assert_eq!(
            result.unwrap_err().to_string(),
            "changed ui00 merged profile"
        );
        assert_eq!(fs::read_to_string(output.join("ui00.profdata"))?, "merged");
        let rejected: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(rejected["passed"], false);
        assert!(rejected.get("report").is_none());
        Ok(())
    }

    #[test]
    fn compiler_success_for_an_invalid_ui_case_stops_collection_at_that_case() -> Result<()> {
        use crate::coverage::tests_artifacts::script;
        let tmp = Scratch::new(&std::env::temp_dir(), "ui-collection")?;
        let root = tmp.path();
        let driver = fixture(root)?;
        let rustc = root.join("bin/rustc");
        script(
            &root.join("bin/cargo"),
            r#"test "$2 $3 $4 $5 $6" = 'build --locked --offline -p weekend-db-macros'
/bin/mkdir -p "$CARGO_TARGET_DIR/debug"
printf library > "$CARGO_TARGET_DIR/debug/$LIBRARY""#
                .replace("$LIBRARY", library(Path::new("")).to_str().unwrap())
                .as_str(),
        )?;
        script(
            &rustc,
            r#"case "$*" in *ui00.rs*) exit 1;; *ui01.rs*) exit 0;; *) exit 9;; esac"#,
        )?;
        let mut campaign =
            Campaign::detached(&driver, Path::new("receipt"), "compiler transcript")?;
        assert!(collect(&mut campaign, &rustc).is_err());
        let rows = campaign.evidence["commands"].as_array().unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1]["name"], "ui00");
        assert_eq!(rows[1]["exit_code"], 1);
        assert_eq!(rows[2]["name"], "ui01");
        assert_eq!(rows[2]["exit_code"], 0);
        assert_eq!(fs::read_to_string(library(&campaign.output))?, "library");
        for (i, (derive, src, ..)) in ui::CASES.iter().take(2).enumerate() {
            assert_eq!(
                fs::read_to_string(campaign.output.join(format!("ui{i:02}.rs")))?,
                format!("#[derive(weekend_db_macros::{derive})]\n{src}\n")
            );
        }
        assert!(!campaign.output.join("ui02.rs").exists());
        Ok(())
    }
}

#[cfg(all(test, unix))]
pub(crate) mod tests_workloads {
    use crate::support::{Run, cargo_build_env};
    use std::{
        io::Write,
        path::Path,
        process::{Command, Stdio},
    };
    #[test]
    fn extraction_labels_distinguish_the_engine_from_named_sources() -> anyhow::Result<()> {
        use crate::support::Scratch;
        let tmp = Scratch::new(&std::env::temp_dir(), "archive-labels")?;
        let (mut context, head) = frozen(tmp.path());
        for (label, extract, relative) in [
            (None, "extract-source", "source"),
            (Some("baseline"), "baseline-extract", "source/baseline"),
        ] {
            let output = tmp.path().join(extract);
            std::fs::create_dir(&output)?;
            let mut calls = Vec::new();
            let result = super::revision(&output, "HEAD", label, |argv, stage, _| {
                calls.push(stage.to_owned());
                context.capture(&argv)
            });
            assert!(result.is_ok());
            let (revision, tree, _) = result?;
            assert_eq!(revision, head);
            assert_eq!(tree, output.join(relative));
            assert!(tree.join("Cargo.lock").is_file());
            assert_eq!(calls.last().map(String::as_str), Some(extract));
        }
        Ok(())
    }

    // A complete private, dependency-free workspace. Import just these files
    // as Git objects so archives exercise the real source and lock checks.
    pub(crate) fn frozen(root: &Path) -> (Run, String) {
        let files = [
            (
                "Cargo.toml",
                r#"[package]
name="weekend-db"
version="0.1.0"
publish=false
edition="2024"
[workspace]
members=["replicate"]
[features]
replication=[]
"#,
            ),
            ("src/lib.rs", "pub mod version;\n"),
            (
                "src/version.rs",
                r#"pub const SOURCE_ID:&str=env!("WEEKEND_DB_SOURCE_ID");
pub const ABI_VERSION:u32=1;
pub const FORMAT_VERSION:u32=2;
pub const FEATURES:u32=cfg!(feature="replication") as u32;
"#,
            ),
            ("tools/README", "fixture examples\n"),
            (
                "replicate/Cargo.toml",
                r#"[package]
name="weekend-replicate"
version="0.1.0"
publish=false
edition="2024"
[dependencies]
weekend-db={path=".."}
"#,
            ),
            (
                "replicate/src/main.rs",
                r#"fn main(){println!("{}",weekend_db::version::SOURCE_ID);}"#,
            ),
            (
                "Cargo.lock",
                r#"version = 4

[[package]]
name = "weekend-db"
version = "0.1.0"

[[package]]
name = "weekend-replicate"
version = "0.1.0"
dependencies = [
 "weekend-db",
]
"#,
            ),
        ];
        let mut run = Run::new(root.to_owned());
        run.env = cargo_build_env(&run.env);
        run.env
            .retain(|name, _| !name.to_string_lossy().starts_with("GIT_"));
        run.env.insert("GIT_CONFIG_NOSYSTEM".into(), "1".into());
        run.env
            .insert("GIT_CONFIG_GLOBAL".into(), "/dev/null".into());
        let command = |args: &[&str]| {
            let mut cmd = Command::new("git");
            cmd.current_dir(root).env_clear().envs(&run.env).args(args);
            cmd
        };
        assert!(
            command(&[
                "init",
                "--quiet",
                "--template=",
                "--object-format=sha1",
                "--initial-branch=main"
            ])
            .status()
            .unwrap()
            .success()
        );
        let mut git = command(&["fast-import", "--quiet", "--done"])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut input = git.stdin.take().unwrap();
            writeln!(input,"commit refs/heads/main\ncommitter Fixture <fixture@example.invalid> 1700000000 +0000\ndata 4\nseed").unwrap();
            for (path, bytes) in files {
                writeln!(
                    input,
                    "M 100644 inline {path}\ndata {}\n{bytes}",
                    bytes.len()
                )
                .unwrap();
            }
            writeln!(input, "\ndone").unwrap();
        }
        assert!(git.wait().unwrap().success());
        let head = command(&["rev-parse", "HEAD"]).output().unwrap();
        assert!(head.status.success());
        let id = String::from_utf8(head.stdout).unwrap().trim().to_owned();
        assert_eq!(id.len(), 40);
        (run, id)
    }
}

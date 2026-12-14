//! Offline replay of the two private package jobs. Recorded executable
//! paths are compared as strings and never used for local file access.
use super::{FIXTURES, TEST, inventory, validate};
use crate::{
    delivery::{self, read_json_hashed},
    delivery_matrix::compare_inventory,
    incident_recovery::verify::{outcome, verify_streams},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub struct Options {
    /// Extracted coordinator-package-recovery artifact, including the package.
    #[arg(long)]
    original: PathBuf,
    /// Extracted coordinator-package-roundtrip artifact.
    #[arg(long)]
    roundtrip: PathBuf,
    /// Independently pinned SHA-256 of the original recovery evidence.json.
    #[arg(long)]
    original_sha256: String,
    /// Independently pinned SHA-256 of the second evidence.json.
    #[arg(long)]
    roundtrip_sha256: String,
    /// Git checkout used to build and test the package.
    #[arg(long)]
    revision: String,
    #[arg(long, value_parser=["x86_64-unknown-linux-gnu","aarch64-unknown-linux-gnu","aarch64-apple-darwin","x86_64-pc-windows-msvc"])]
    host: String,
}

fn package(opts: &Options, windows: bool) -> Result<(Value, String)> {
    let root = opts.original.join("coordinator-private-package");
    let files = delivery::inventory(&root)?;
    let (m, hash) = read_json_hashed(&root.join("manifest.json"))?;
    ensure!(
        files.get("manifest.json") == Some(&hash)
            && m["source"] == opts.revision
            && m["source_id"] == opts.revision
            && m["verified"] == true
            && m["candidate_eligible"] == true
            && m["relocation_verified"] == true
            && m["rust_source"]["native_compile_verified"] == true
            && m["cargo_feature_mask"] == 3
            && m["runtime_feature_mask"] == 3,
        "wrong coordinator package identity or profile"
    );
    compare_inventory(&files, "", "manifest.json", &m["sha256"], windows)?;
    for (name, expected) in FIXTURES {
        ensure!(
            fs::read(root.join("rust-source").join(name))? == *expected,
            "fixture mismatch at {name}"
        );
    }
    Ok((m, hash))
}

fn binding(e: &Value, manifest: &Value, hash: &str) -> bool {
    e["source"] == manifest["source"]
        && e["package"]["source"] == manifest["source"]
        && e["package"]["manifest_sha256"] == hash
        && e["rustc"] == manifest["toolchain"]
        && e["dirty"] == false
        && e["passed"] == true
        && e["package_unchanged"] == true
}

fn replay(
    dir: &Path,
    pin: &str,
    stage: &str,
    manifest: &Value,
    hash: &str,
    windows: bool,
) -> Result<()> {
    let files = delivery::inventory(dir)?;
    let (e, digest) = read_json_hashed(&dir.join("evidence.json"))?;
    ensure!(
        digest == pin && files.get("evidence.json") == Some(&digest),
        "incorrect {stage} pin"
    );
    compare_inventory(&files, "", "evidence.json", &e["artifact_sha256"], false)?;
    ensure!(
        binding(&e, manifest, hash),
        "wrong coordinator campaign or package binding"
    );
    let rows = e["commands"].as_array().context("missing commands")?;
    ensure!(rows.len() == 10, "expected ten commands");
    let workspace = rows[0]["cwd"].as_str().context("missing workspace")?;
    let native = |s: String| if windows { s.replace('/', "\\") } else { s };
    let output = native(format!("{workspace}/target/coordinator-package-{stage}"));
    let prefix = if stage == "roundtrip" {
        "coordinator-delivered/"
    } else {
        ""
    };
    let package = native(format!(
        "{workspace}/target/{prefix}coordinator-private-package"
    ));
    ensure!(e["package"]["path"] == package, "wrong package location");
    let suffix = if windows { "" } else { ".log" };
    let check = |i: usize, name: &str, argv: Value, cwd: &str| -> Result<()> {
        let row = &rows[i];
        outcome(row, name, "0", windows)?;
        verify_streams(dir, &e, row, name, windows)?;
        ensure!(
            row["argv"] == argv && row["cwd"] == cwd,
            "wrong invocation at {name}"
        );
        Ok(())
    };
    let stdout = |name: &str| fs::read_to_string(dir.join(format!("{name}.stdout{suffix}")));
    for (i, (name, argv, expected)) in [
        ("source", json!(["git", "rev-parse", "HEAD"]), &e["source"]),
        ("dirty", json!(["git", "status", "--porcelain"]), &json!("")),
        ("rustc", json!(["rustc", "-Vv"]), &e["rustc"]),
        ("cargo", json!(["cargo", "-V"]), &e["cargo"]),
    ]
    .into_iter()
    .enumerate()
    {
        check(i, name, argv, workspace)?;
        ensure!(stdout(name)?.trim() == *expected, "wrong {name} transcript");
    }
    ensure!(
        e["profiles"].as_object().is_some_and(|p| p.len() == 2),
        "wrong profiles"
    );
    for (i, mode) in [(4, "debug"), (7, "release")] {
        let profile = &e["profiles"][mode];
        ensure!(
            profile["verified"] == true && profile["build_paths_retired"] == true,
            "incomplete {mode}"
        );
        let ext = if windows { ".exe" } else { "" };
        for (role, stem) in [("driver", "writers"), ("cli", "write-coordinator")] {
            let path = format!("binaries/{mode}/{stem}{ext}");
            ensure!(
                profile[role] == native(format!("{output}/{path}"))
                    && files.get(&path).context("missing retained binary")?
                        == &profile[format!("{role}_sha256")],
                "wrong {mode} {role}"
            );
        }
        let source = native(format!("{package}/rust-source"));
        // The producer joins one relative path containing forward slashes on every host.
        let manifest_path = format!(
            "{}apps/write-coordinator/Cargo.toml",
            native(format!("{source}/"))
        );
        let mut build = json!([
            "cargo",
            "test",
            "--offline",
            "--locked",
            "--no-run",
            "--message-format=json",
            "--manifest-path",
            manifest_path,
            "--target-dir",
            native(format!("{output}/cargo-target")),
            "--test",
            "writers"
        ]);
        if mode == "release" {
            build.as_array_mut().unwrap().push(json!("--release"));
        }
        check(i, &format!("{mode}-build"), build, &source)?;
        let runtime = native(format!("{output}/runtime-{mode}"));
        let list = format!("{mode}-list");
        let run = format!("{mode}-recover");
        check(
            i + 1,
            &list,
            json!([
                profile["driver"],
                "--list",
                "--format=terse",
                "--exact",
                TEST
            ]),
            &runtime,
        )?;
        check(
            i + 2,
            &run,
            json!([profile["driver"], "--exact", TEST, "--nocapture"]),
            &runtime,
        )?;
        let stderr = |name: &str| fs::read(dir.join(format!("{name}.stderr{suffix}")));
        inventory(&stdout(&list)?, &stderr(&list)?)?;
        validate(&stdout(&run)?, &stderr(&run)?)?;
    }
    Ok(())
}

pub fn run(opts: Options) -> Result<()> {
    ensure!(
        opts.revision.len() == 40
            && opts
                .revision
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "invalid revision"
    );
    let windows = opts.host.contains("windows");
    let (m, hash) = package(&opts, windows)?;
    let hosts: Vec<_> = m["toolchain"]
        .as_str()
        .context("missing toolchain")?
        .lines()
        .filter_map(|l| l.strip_prefix("host: "))
        .collect();
    ensure!(hosts == [opts.host.as_str()], "wrong compiler host");
    replay(
        &opts.original.join("coordinator-package-recovery"),
        &opts.original_sha256,
        "recovery",
        &m,
        &hash,
        windows,
    )?;
    replay(
        &opts.roundtrip,
        &opts.roundtrip_sha256,
        "roundtrip",
        &m,
        &hash,
        windows,
    )?;
    println!(
        "{}",
        json!({"revision":opts.revision,"host":opts.host,"manifest_sha256":hash,"original_sha256":opts.original_sha256,"roundtrip_sha256":opts.roundtrip_sha256,"commands":20,"schedules":16})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_needs_the_same_clean_verified_build_and_unchanged_package() {
        let manifest = json!({"source":"commit", "toolchain":"compiler"});
        let evidence = json!({
            "source":"commit",
            "package":{"source":"commit","manifest_sha256":"pin"},
            "rustc":"compiler","dirty":false,"passed":true,"package_unchanged":true
        });
        assert!(binding(&evidence, &manifest, "pin"));
        for (path, value) in [
            ("/source", json!("other")),
            ("/package/source", json!("other")),
            ("/package/manifest_sha256", json!("other")),
            ("/rustc", json!("other")),
            ("/dirty", json!(true)),
            ("/passed", json!(false)),
            ("/package_unchanged", json!(false)),
        ] {
            let mut changed = evidence.clone();
            *changed.pointer_mut(path).unwrap() = value;
            assert!(!binding(&changed, &manifest, "pin"), "{path}");
        }
    }
}

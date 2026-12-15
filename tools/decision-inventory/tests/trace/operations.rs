//! Exercise operational tooling in a disposable copy. The generators
//! embed their manifest directory, so changing the working directory alone
//! would still overwrite the developer's corpus.
#![cfg(unix)]
use super::{EXAMPLES, copy_sources, example};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir_all(&self.0)
            && !std::thread::panicking()
        {
            panic!("cleanup {:?}: {e}", self.0);
        }
    }
}

fn cargo(copy: &Path, action: &str, manifest: &str) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(copy)
        .env("CARGO_TARGET_DIR", copy.join("target"))
        .args([action, "--locked", "--offline", "--manifest-path", manifest]);
    if !cfg!(debug_assertions) {
        cmd.arg("--release");
    }
    cmd
}

fn compare(dir: &Path, expected: &Path) -> usize {
    let mut count = 0;
    for item in fs::read_dir(dir).unwrap() {
        let entry = item.unwrap();
        let path = entry.path();
        let pinned = expected.join(entry.file_name());
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            count += compare(&path, &pinned);
        } else {
            assert!(kind.is_file());
            assert!(
                fs::read(&path).unwrap() == fs::read(&pinned).unwrap(),
                "stale seed {pinned:?}"
            );
            count += 1;
        }
    }
    count
}

fn seeds(copy: &Path, bin: &Path) {
    assert!(
        cargo(copy, "build", "fuzz/Cargo.toml")
            .arg("--examples")
            .status()
            .unwrap()
            .success()
    );
    let output = copy.join("fuzz/seeds");
    let pinned = copy.join("pinned");
    fs::rename(&output, &pinned).unwrap();
    for (name, count) in [
        ("seed_corpus", 70),
        ("crdt_seeds", 7),
        ("operations_seeds", 66),
        ("snapshot_seeds", 36),
    ] {
        let mut cmd = Command::new(bin.join("examples").join(name));
        cmd.current_dir(copy);
        fs::write(&output, b"blocked").unwrap();
        let failure = cmd.output().unwrap();
        assert_eq!(failure.status.code(), Some(1), "{name}: {failure:?}");
        assert_eq!(fs::read(&output).unwrap(), b"blocked");
        fs::remove_file(&output).unwrap();
        assert!(cmd.status().unwrap().success(), "{name}");
        assert_eq!(compare(&output, &pinned), count, "{name}");
        fs::remove_dir_all(&output).unwrap();
        println!("{name} rejected blocked output and reproduced {count} seeds");
    }
    fs::rename(pinned, output).unwrap();
}

fn cache(copy: &Path, bin: &Path) {
    assert!(
        cargo(copy, "build", "tools/serialization-scale/Cargo.toml")
            .args(["--example", "cache-forks"])
            .status()
            .unwrap()
            .success()
    );
    let exe = bin.join("examples/cache-forks");
    let run = |args: &[&str], db: &Path| -> Value {
        let out = Command::new(&exe)
            .current_dir(copy)
            .args(args)
            .arg(db)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    };
    for shape in ["shared", "independent"] {
        let seed = copy.join(shape);
        let initial = run(&["seed", shape], &seed);
        assert_eq!(initial["revision"], 138);
        assert_eq!(initial["retained"], 63);
        assert_eq!(initial["shared"], shape == "shared");
        let duplicate = Command::new(&exe)
            .current_dir(copy)
            .args(["seed", shape])
            .arg(&seed)
            .output()
            .unwrap();
        assert_eq!(duplicate.status.code(), Some(101), "{duplicate:?}");
        for mode in ["metadata", "reuse-value", "new-value"] {
            let db = copy.join("working.wdb");
            fs::copy(&seed, &db).unwrap();
            let report = run(&["measure", shape, mode], &db);
            assert_eq!(report["verified"], true);
            assert_eq!(report["publication"], mode);
            assert_eq!(report["before_bytes"], initial["bytes"]);
            let reopened = run(&["verify", mode], &db);
            assert_eq!(reopened["verified"], true);
            assert_eq!(reopened["revision"], 139);
            assert_eq!(
                reopened["retained"],
                if mode == "metadata" { 64 } else { 63 }
            );
            fs::remove_file(db).unwrap();
            println!("{shape} {mode} reopened and verified");
        }
        fs::remove_file(seed).unwrap();
    }
}

#[test]
#[ignore = "builds and runs the standalone generators, resource fixtures and examples"]
fn smoke() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let path = root.join(format!("target/operations-{}", std::process::id()));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::create_dir(&path).unwrap();
    let scratch = Scratch(path);
    let copy = &scratch.0;
    copy_sources(&root, copy);
    let bin = copy.join("target").join(if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    });
    for &(name, marker) in EXAMPLES {
        let runs = example(copy, name, marker, || {
            let mut cmd = cargo(copy, "run", "Cargo.toml");
            cmd.arg("--all-features");
            cmd
        });
        println!("{name} {runs} passed");
    }
    seeds(copy, &bin);
    cache(copy, &bin);
    let manifest = "tools/resource-envelope/Cargo.toml";
    let args = [
        "--features",
        "compound",
        "--bin",
        "weekend-compound-resource",
    ];
    assert!(
        cargo(copy, "test", manifest)
            .args(args)
            .status()
            .unwrap()
            .success()
    );
    let out = cargo(copy, "run", manifest)
        .args(args)
        .args(["--", "compound-run"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("\"drafts_released\""));
    let end: Value = serde_json::from_str(stdout.lines().last().unwrap()).unwrap();
    assert_eq!(end["complete"], true);
    assert_eq!(end["profile"], "native");
    interrupted_writes(copy);
}

// A real nonblocking pipe can demonstrate backpressure, but cannot
// deterministically deliver EINTR. Inject it once per call in the disposable
// copy, leaving the retry loops and all subsequent writes unchanged.
fn interrupted_writes(copy: &Path) {
    let mut cmd = cargo(copy, "test", "Cargo.toml");
    cmd.args([
        "-p",
        "xtask",
        "--bin",
        "xtask",
        "--",
        "--exact",
        "--nocapture",
    ]);
    let mut tests = Vec::new();
    let cases = [
        (
            "interactive",
            "let mut rest = bytes.as_bytes();",
            "self.input.write(rest)",
            "interactive::tests::one_command_consumes_one_bounded_reply_and_graceful_exit_is_reaped",
        ),
        #[cfg(target_os = "linux")]
        (
            "quota_guest",
            "while written < ceiling",
            "file.write(&block[..count])",
            "quota_guest::operations_ballast_boundaries_and_volume_identity",
        ),
    ];
    for (module, start, write, test) in cases {
        let path = copy.join(format!("xtask/src/{module}.rs"));
        let source = fs::read_to_string(&path).unwrap();
        assert_eq!(source.matches(start).count(), 1);
        assert_eq!(source.matches(write).count(), 1);
        let injected = format!(
            r#"if std::mem::take(&mut interrupt_once) {{
                eprintln!("injected EINTR in {module}");
                Err(io::Error::from(io::ErrorKind::Interrupted))
            }} else {{ {write} }}"#
        );
        let patched = source
            .replace(start, &format!("let mut interrupt_once = true; {start}"))
            .replace(write, &injected);
        fs::write(path, patched).unwrap();
        tests.push((module, test));
        cmd.arg(test);
    }
    let out = cmd.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    for (module, test) in tests {
        assert!(
            stderr
                .lines()
                .any(|line| line == format!("injected EINTR in {module}")),
            "{stderr}"
        );
        assert!(stdout.contains(&format!("test {test} ... ok")), "{stdout}");
        println!("{module} retried an interrupted write");
    }
}

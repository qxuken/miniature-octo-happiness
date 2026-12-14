//! Attribute negative downstream diagnostics to the compiler process that loaded
//! the exact instrumented derive library. Replay never executes saved programs.
use super::{check_dir, commands_with_exit, log, regular};
use crate::{
    assurance::{self, Campaign},
    coverage::{self, Mode},
    delivery, instrumentation,
    support::{Run, cmd, path, sha, text},
};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

mod ui {
    include!("../../../crates/weekend-db-macros/tests/ui/cases.rs");
}

const NIGHTLY: &str = "+nightly-2026-10-09";
const MODULES: [&str; 3] = ["model", "record", "resolution"];

#[derive(Debug, Args)]
pub struct Options {
    #[arg(long)]
    output: PathBuf,
    /// Replay a collection from the same clean commit with local LLVM tools.
    #[arg(long, requires = "evidence_sha256")]
    input: Option<PathBuf>,
    #[arg(long, requires = "input")]
    evidence_sha256: Option<String>,
}

fn library(root: &Path) -> PathBuf {
    root.join(format!(
        "libweekend_db_macros{}",
        std::env::consts::DLL_SUFFIX
    ))
}

fn invocation(rustc: &Path, root: &Path, name: &str) -> Vec<OsString> {
    let mut args = vec![path(rustc)];
    args.extend(cmd([
        "--crate-type",
        "lib",
        "--edition",
        "2024",
        "--emit",
        "metadata",
        "--error-format=json",
        "--extern",
    ]));
    args.push(path(format!(
        "weekend_db_macros={}",
        library(root).display()
    )));
    args.push(path(root.join(format!("{name}.rs"))));
    args.push(path("--out-dir"));
    args.push(path(root));
    args
}

fn diagnostic(stderr: &str, file: &Path, message: &str, line: u32, col: u32) -> Result<()> {
    let items = stderr
        .lines()
        .map(|s| delivery::json(s.as_bytes()))
        .collect::<Result<Vec<_>>>()?;
    let [error, end] = items.as_slice() else {
        anyhow::bail!("expected one diagnostic and compiler summary")
    };
    ensure!(
        error["level"] == "error"
            && error["message"] == message
            && error["code"].is_null()
            && end["level"] == "error"
            && end["message"] == "aborting due to 1 previous error"
            && end["spans"] == json!([]),
        "unexpected diagnostic"
    );
    let span = &error["spans"][0];
    ensure!(
        error["spans"].as_array().is_some_and(|a| a.len() == 1)
            && span["is_primary"] == true
            && span["file_name"] == json!(file)
            && span["line_start"] == line
            && span["column_start"] == col,
        "unexpected diagnostic location"
    );
    Ok(())
}

fn profile(dir: &Path, pid: u64) -> Result<PathBuf> {
    check_dir(dir)?;
    let files = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    let [file] = files.as_slice() else {
        anyhow::bail!("expected a single compiler profile")
    };
    let p = file.path();
    regular(&p)?;
    ensure!(
        pid > 0
            && file.file_name().to_string_lossy() == format!("{pid}.profraw")
            && p.metadata()?.len() > 0,
        "wrong compiler profile"
    );
    Ok(p)
}

fn collect(c: &mut Campaign<'_>, rustc: &Path) -> Result<()> {
    let out = c.output.clone();
    let build = out.join("build");
    c.env = instrumentation::environment(&c.run.env, &build, &Mode::Condition.flags());
    c.env.insert(path("RUSTC"), path(rustc));
    c.env
        .insert(path("LLVM_PROFILE_FILE"), path(build.join("%p-%m.profraw")));
    c.command(
        cmd([
            "cargo",
            NIGHTLY,
            "build",
            "--locked",
            "--offline",
            "-p",
            "weekend-db-macros",
        ]),
        "build",
        None,
        300.,
    )?;
    fs::copy(library(&build.join("debug")), library(&out))?;
    let hash = sha(&library(&out))?;
    for (i, (derive, source, ..)) in ui::CASES.iter().enumerate() {
        let name = format!("ui{i:02}");
        let dir = out.join(&name);
        fs::create_dir(&dir)?;
        fs::write(out.join(format!("{name}.rs")), input(derive, source))?;
        c.env
            .insert(path("LLVM_PROFILE_FILE"), path(dir.join("%p.profraw")));
        c.command_exit(invocation(rustc, &out, &name), &name, 1, 60.)?;
    }
    ensure!(sha(&library(&out))? == hash, "macro library changed");
    Ok(())
}

fn input(derive: &str, source: &str) -> String {
    format!("#[derive(weekend_db_macros::{derive})]\n{source}\n")
}

fn measure(
    c: &mut Campaign<'_>,
    llvm: &Path,
    lib: &Path,
    raw: &Path,
    name: &str,
    derive: &str,
    root: &Path,
) -> Result<Value> {
    let merged = c.output.join(format!("{name}.profdata"));
    coverage::checked_llvm(
        c,
        vec![
            path(llvm.join("llvm-profdata")),
            path("merge"),
            path("-sparse"),
            path(raw),
            path("-o"),
            path(&merged),
        ],
        &format!("merge-{name}"),
    )?;
    let export = coverage::checked_llvm(
        c,
        vec![
            path(llvm.join("llvm-cov")),
            path("export"),
            path("-summary-only"),
            path(lib),
            path(format!("-instr-profile={}", merged.display())),
        ],
        &format!("export-{name}"),
    )?;
    let export = delivery::json(export.as_bytes())?;
    let files = super::array(&coverage::export_data(&export)?["files"])?;
    let entry = root.join("crates/weekend-db-macros/src/lib.rs");
    let driver = files
        .iter()
        .find(|f| f["filename"] == json!(entry))
        .context("missing derive entry")?;
    ensure!(
        coverage::metric_counts(&driver["summary"], "functions")?.1 == 1,
        "expected one derive entry"
    );
    let mut result = Value::Null;
    for module in MODULES {
        let filename = root.join(format!("crates/weekend-db-macros/src/{module}.rs"));
        let mut rows = files
            .iter()
            .filter(|item| item["filename"] == json!(filename));
        let row = rows.next().context("missing derive module")?;
        let (count, hit) = coverage::metric_counts(&row["summary"], "branches")?;
        let (regions, executed) = coverage::metric_counts(&row["summary"], "regions")?;
        let active = module.eq_ignore_ascii_case(derive);
        // A shape rejection may return before the first conditional expression.
        ensure!(
            rows.next().is_none() && active == (executed > 0) && (active || hit == 0),
            "unexpected module coverage for {name}"
        );
        if active {
            result = json!({"covered_branches":hit,"branches":count,"covered_regions":executed,"regions":regions});
        }
    }
    ensure!(!result.is_null(), "unknown derive");
    Ok(result)
}

fn verify(c: &mut Campaign<'_>, opts: &Options) -> Result<()> {
    ensure!(
        fs::read(
            c.run
                .root
                .join("crates/weekend-db-macros/tests/ui/cases.rs")
        )? == include_bytes!("../../../crates/weekend-db-macros/tests/ui/cases.rs"),
        "stale diagnostic cases"
    );
    ensure!(c.evidence["dirty"] == false, "clean checkout required");
    let sys = PathBuf::from(c.command(
        cmd(["rustc", NIGHTLY, "--print", "sysroot"]),
        "sysroot",
        None,
        30.,
    )?);
    let rustc = sys.join("bin/rustc");
    let version = c.command(vec![path(&rustc), path("-vV")], "compiler", None, 30.)?;
    let llvm = sys
        .join("lib/rustlib")
        .join(assurance::host(&version)?)
        .join("bin");
    let tools = json!({"compiler":version,"rustc":sha(&rustc)?,"cov":sha(&llvm.join("llvm-cov"))?,
        "profdata":sha(&llvm.join("llvm-profdata"))?,"flags":Mode::Condition.flags()});
    c.evidence["tools"] = tools.clone();
    c.evidence["llvm_diagnostics"] = json!([]);
    let (dir, original) = if let Some(input) = &opts.input {
        let dir = assurance::absolute(&c.run.root, input);
        check_dir(&dir)?;
        let (saved, hash) = delivery::read_json_hashed(&dir.join("evidence.json"))?;
        ensure!(
            Some(&hash) == opts.evidence_sha256.as_ref()
                && saved["passed"] == true
                && saved["cancelled"] == false
                && saved["dirty"] == false
                && saved["tools"] == tools
                && saved["source"] == c.evidence["source"]
                && saved["source_hashes"] == c.evidence["source_hashes"]
                && saved["collection"] == true,
            "untrusted or mismatched macro campaign"
        );
        c.evidence["input_sha256"] = json!(hash);
        (dir, saved)
    } else {
        c.evidence["collection"] = json!(true);
        c.evidence["directory"] = json!(c.output);
        collect(c, &rustc)?;
        (c.output.clone(), c.evidence.clone())
    };
    let commands = commands_with_exit(&dir, &original, |name| i32::from(name.starts_with("ui")))?;
    let old = Path::new(text(&original["directory"])?);
    let recorded = PathBuf::from(log(&dir, "sysroot")?).join("bin/rustc");
    ensure!(
        recorded.is_absolute()
            && old.is_absolute()
            && log(&dir, "source")? == text(&original["source"])?
            && log(&dir, "dirty")?.is_empty()
            && log(&dir, "compiler")? == version
            && commands.get("compiler").context("missing compiler")?["argv"]
                == json!([recorded, "-vV"])
            && commands.get("sysroot").context("missing sysroot")?["argv"]
                == json!(["rustc", NIGHTLY, "--print", "sysroot"])
            && commands.contains_key("source")
            && commands.contains_key("dirty"),
        "inconsistent source or compiler"
    );
    let build = commands.get("build").context("missing build")?;
    let root = Path::new(text(&build["cwd"])?);
    ensure!(
        build["argv"]
            == json!([
                "cargo",
                NIGHTLY,
                "build",
                "--locked",
                "--offline",
                "-p",
                "weekend-db-macros"
            ])
            && commands.len() == 5 + ui::CASES.len() * (if opts.input.is_some() { 3 } else { 1 }),
        "unexpected campaign stages"
    );
    let lib = library(&dir);
    regular(&lib)?;
    let hash = sha(&lib)?;
    if opts.input.is_some() {
        ensure!(
            original["report"]["library_sha256"] == hash,
            "changed derive library"
        );
    }
    let mut rows = Vec::new();
    for (i, (derive, source, message, line, col)) in ui::CASES.into_iter().enumerate() {
        let name = format!("ui{i:02}");
        let record = commands
            .get(name.as_str())
            .context("missing compiler process")?;
        let pid = record["supervision"]["pid"]
            .as_u64()
            .context("compiler PID")?;
        let file = format!("{name}.rs");
        let src = dir.join(&file);
        regular(&src)?;
        let args = invocation(&recorded, old, &name);
        ensure!(
            record["argv"] == json!(args.iter().map(|s| s.to_str()).collect::<Vec<_>>())
                && record["cwd"] == build["cwd"]
                && record["expected_exit"] == 1
                && fs::read_to_string(&src)? == input(derive, source)
                && record["supervision"]["stdout_bytes"] == 0,
            "unexpected {name} invocation"
        );
        let diag = dir.join(format!("{name}.stderr.log"));
        diagnostic(
            &fs::read_to_string(&diag)?,
            &old.join(&file),
            message,
            line,
            col,
        )
        .with_context(|| name.clone())?;
        let raw = profile(&dir.join(&name), pid)?;
        let raw_hash = sha(&raw)?;
        let stats = measure(c, &llvm, &lib, &raw, &name, derive, root)?;
        if opts.input.is_some() {
            let saved = dir.join(format!("{name}.profdata"));
            regular(&saved)?;
            ensure!(
                sha(&saved)? == sha(&c.output.join(format!("{name}.profdata")))?,
                "changed {name} merged profile"
            );
        }
        ensure!(sha(&raw)? == raw_hash, "changed compiler profile");
        for stage in ["merge", "export"] {
            let stage = format!("{stage}-{name}");
            if opts.input.is_some() {
                ensure!(
                    commands.contains_key(stage.as_str())
                        && log(&dir, &stage)? == log(&c.output, &stage)?,
                    "changed {stage} result"
                );
            }
        }
        rows.push(json!({"case":name,"pid":pid,"derive":derive,"message":message,"line":line,"column":col,
            "input_sha256":sha(&src)?,"diagnostic_sha256":sha(&diag)?,"profile_sha256":raw_hash,"module":stats}));
    }
    let report = json!({"library_sha256":hash,"cases":rows});
    ensure!(
        sha(&lib)? == hash && (opts.input.is_none() || original["report"] == report),
        "macro report mismatch"
    );
    c.evidence["report"] = report;
    Ok(())
}

pub fn run(run: &Run, opts: Options) -> Result<()> {
    let mut c = Campaign::new_private(
        run,
        &opts.output,
        "Individual macro compiler diagnostics and per-process branch outcomes",
    )?;
    let result = verify(&mut c, &opts);
    c.finish(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostic_requires_exact_primary_error_and_no_extra_messages() {
        let error = json!({"level":"error","message":"bad","spans":[{"file_name":"case.rs","is_primary":true,"line_start":2,"column_start":7}]});
        let end = json!({"level":"error","message":"aborting due to 1 previous error","spans":[]});
        let matches = |s: &str| diagnostic(s, Path::new("case.rs"), "bad", 2, 7).is_ok();
        assert!(matches(&format!("{error}\n{end}")));
        assert!(!matches(&format!("{error}\n{error}\n{end}")));
        assert!(!matches(&format!("{error}")));
        for (field, value) in [
            ("/message", json!("bad input")),
            ("/level", json!("warning")),
            ("/spans/0/file_name", json!("other.rs")),
            ("/spans/0/is_primary", json!(false)),
            ("/spans/0/line_start", json!(3)),
            ("/spans/0/column_start", json!(6)),
        ] {
            let mut bad = error.clone();
            *bad.pointer_mut(field).unwrap() = value;
            assert!(!matches(&format!("{bad}\n{end}")));
        }
    }
    #[test]
    fn one_real_profile_must_belong_to_the_observed_process() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "macro-profile").unwrap();
        let path = temp.path().join("42.profraw");
        assert!(profile(temp.path(), 42).is_err());
        fs::write(&path, b"").unwrap();
        assert!(profile(temp.path(), 42).is_err());
        fs::write(&path, b"data").unwrap();
        assert_eq!(profile(temp.path(), 42).unwrap(), path);
        assert!(profile(temp.path(), 43).is_err());
        fs::write(temp.path().join("43.profraw"), b"data").unwrap();
        assert!(profile(temp.path(), 42).is_err());
    }
}

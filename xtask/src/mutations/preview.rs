//! Developer feedback only. The qualification worker always uses clean builds.
use super::*;
use std::{
    collections::BTreeMap,
    time::{Duration, SystemTime},
};

#[derive(Debug, Args)]
pub(crate) struct Options {
    /// Run existing cases whose names start with this prefix. Repeatable.
    #[arg(
        long = "case",
        required_unless_present = "draft",
        conflicts_with = "draft"
    )]
    prefixes: Vec<String>,
    /// Read proposed cases from TOML without editing the reviewed registry.
    #[arg(long)]
    draft: Option<PathBuf>,
    /// Print expanded, validated registry entries and stop before compilation.
    #[arg(long)]
    list: bool,
    /// New directory for the preview report and logs.
    #[arg(long)]
    output: Option<PathBuf>,
    /// Use a disposable Cargo build directory instead of the local preview cache.
    #[arg(long, conflicts_with = "list")]
    cold: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    like: String,
    old: String,
    new: String,
    line: Option<usize>,
    test: Option<String>,
}

impl Draft {
    fn expand(self, mut case: Case, name: String, source: &str) -> Result<Case> {
        ensure!(!self.old.is_empty(), "empty search text in {name}");
        let (production, _) = split_source(source);
        let (mut previous, mut line) = (0, 1);
        let lines = production
            .match_indices(&self.old)
            .map(|(at, _)| {
                line += production[previous..at]
                    .bytes()
                    .filter(|b| *b == b'\n')
                    .count();
                previous = at;
                line
            })
            .collect::<Vec<_>>();
        let mut candidates = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| self.line.is_none_or(|n| n == **line));
        let (Some((index, _)), None) = (candidates.next(), candidates.next()) else {
            anyhow::bail!(
                "{name}: specify one matching line in {} or use more context. Matching lines: {lines:?}",
                case.file.display()
            );
        };
        case.occurrence = index + 1;
        case.matches = Some(lines.len());
        case.name = name;
        case.old = self.old;
        case.new = self.new;
        if let Some(test) = self.test {
            if case.target == "--lib" {
                case.test = test.clone();
            }
            case.exact_test = Some(test);
        }
        ensure!(
            case.exact_test.is_some(),
            "supply an exact test name for {}",
            case.name
        );
        Ok(case)
    }
}

pub(crate) fn run(run: &Run, options: Options) -> Result<()> {
    let mut data = inventory()?;
    let host = std::env::consts::OS;
    ensure!(
        options.prefixes.iter().all(|p| !p.is_empty()),
        "empty case prefix"
    );
    if let Some(path) = options.draft {
        let drafts: BTreeMap<String, Draft> = toml::from_str(&fs::read_to_string(&path)?)?;
        let eligible = select_cases(&data.cases, &[], host);
        let mut cases = Vec::new();
        for (name, draft) in drafts {
            let template = eligible
                .iter()
                .find(|c| c.name == draft.like)
                .with_context(|| format!("unknown or ineligible template {}", draft.like))?;
            ensure!(
                !data.cases.iter().any(|c| c.name == name),
                "duplicate registry name {name}"
            );
            let source = fs::read_to_string(run.root.join(&template.file))?;
            cases.push(draft.expand(template.clone(), name, &source)?);
        }
        let draft = json!({
            "source_commit": data.source_commit,
            "source_sha256": data.source_sha256,
            "cases": cases,
        });
        data = parse_inventory(&draft.to_string())?;
    } else {
        data.cases = select_cases(&data.cases, &options.prefixes, host);
    }
    ensure!(!data.cases.is_empty(), "no preview cases selected");
    if options.list {
        for case in &data.cases {
            apply(case, &fs::read_to_string(run.root.join(&case.file))?)?;
        }
        println!("{}", serde_json::to_string_pretty(&data.cases)?);
        return Ok(());
    }
    campaign(
        run,
        super::Options {
            prefixes: Vec::new(),
            list: false,
            cases_file: None,
            output: options.output,
            toolchain: None,
            release: false,
            shard_index: 0,
            shard_count: 1,
        },
        data,
        Mode::Preview { cold: options.cold },
    )
}

// Cargo and rustc reuse more work at a stable path. Only the build directory
// survives. An interrupted owner leaves its lease in place, so even a child
// still compiling after the parent exits cannot race a subsequent preview.
pub(super) struct Cache {
    dir: PathBuf,
    previous: Option<SystemTime>,
}

impl Cache {
    pub(super) fn acquire(root: &Path, output: &Path) -> Result<Option<Self>> {
        use std::os::unix::fs::MetadataExt;
        let mut dir = root.to_owned();
        for name in ["target", "debug", "xtask-preview-v1"] {
            dir.push(name);
            if let Err(e) = fs::create_dir(&dir)
                && e.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(e.into());
            }
            if !fs::symlink_metadata(&dir)?.is_dir() {
                return Ok(None);
            }
        }
        if fs::metadata(output)?.dev() != fs::metadata(&dir)?.dev() || output.starts_with(&dir) {
            return Ok(None);
        }
        let lease = dir.join("active");
        match fs::create_dir(&lease) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                eprintln!("Preview cache busy or interrupted. Using a disposable build.");
                return Ok(None);
            }
            Err(e) => return Err(e.into()),
        }
        let ready = dir.join("ready");
        let previous = match (
            fs::symlink_metadata(dir.join("build")),
            fs::symlink_metadata(&ready),
        ) {
            (Err(build), Err(stamp))
                if build.kind() == std::io::ErrorKind::NotFound
                    && stamp.kind() == std::io::ErrorKind::NotFound =>
            {
                None
            }
            (Ok(build), Ok(stamp))
                if build.is_dir()
                    && stamp.is_dir()
                    && fs::metadata(&lease)?.modified()? > stamp.modified()? =>
            {
                Some(stamp.modified()?)
            }
            _ => {
                fs::remove_dir(lease)?;
                return Ok(None);
            }
        };
        Ok(Some(Self { dir, previous }))
    }

    pub(super) fn reused(&self) -> bool {
        self.previous.is_some()
    }

    pub(super) fn source(&self) -> PathBuf {
        self.dir.join("active/source")
    }

    pub(super) fn build(&self) -> PathBuf {
        self.dir.join("build")
    }

    pub(super) fn prepare(&self, source: &Path, hashes: &Value) -> Result<()> {
        fs::rename(source, self.source())?;
        if let Some(previous) = self.previous {
            // The last build may contain a mutant from any package. Force all
            // local inputs newer than the last completed session, even if the
            // original file's mtime was preserved or its contents reverted.
            let now = SystemTime::now();
            for name in hashes.as_object().context("preview inputs")?.keys() {
                let file = fs::File::open(self.source().join(name))?;
                file.set_modified(now)?;
                ensure!(
                    file.metadata()?.modified()? > previous,
                    "coarse preview timestamps, use --cold"
                );
            }
        }
        Ok(())
    }

    pub(super) fn release(self) -> Result<()> {
        let source = self.source();
        if source.exists() {
            fs::remove_dir_all(source)?;
        }
        let ready = self.dir.join("ready");
        if self.reused() {
            fs::remove_dir(&ready)?;
        }
        if self.build().is_dir() {
            fs::create_dir(ready)?;
        }
        fs::remove_dir(self.dir.join("active"))?;
        Ok(())
    }
}

// Only the private copy is touched. Cross coarse timestamp ticks on both
// mutation and restoration, including when consecutive cases edit different files.
pub(super) fn invalidate(file: &Path) -> Result<()> {
    fs::File::options()
        .write(true)
        .open(file)?
        .set_modified(SystemTime::now() + Duration::from_secs(3))?;
    Ok(())
}

pub(super) enum Builds<'a> {
    Baseline(&'a mut BTreeSet<String>),
    Mutant(&'a BTreeSet<String>),
}

pub(super) fn rebuilt(output: &Path, name: &str, case: &Case, built: Builds<'_>) -> Result<bool> {
    let stdout = fs::read(output.join(format!("{name}.stdout.log")))?;
    Ok(fresh_build(&String::from_utf8_lossy(&stdout), case, built))
}

// Keep hints separate from the verdict. A compiler error is never a detection.
pub(super) fn explain(output: &Path, case: &Case) {
    let name = &case.name;
    let log = |stream| {
        fs::read_to_string(output.join(format!("{name}.{stream}.log"))).unwrap_or_default()
    };
    if let Some(message) = log("stderr").lines().find(|line| line.starts_with("error")) {
        eprintln!("{name}: {message}");
    } else if log("stdout")
        .lines()
        .any(|line| line.starts_with("test result: ok."))
    {
        eprintln!("{name}: test still passed. Check the changed branch and assertion.");
    } else {
        eprintln!("{name}: check the rebuild, test selection and {name}.process.json");
    }
}

// Only baselines share a set. Every mutant must produce its own executable.
fn fresh_build(stdout: &str, case: &Case, mut built: Builds<'_>) -> bool {
    // Cargo can reuse a process-based integration test while rebuilding
    // the application it launches through CARGO_BIN_EXE_*.
    let launches_binary = case.target == "--test" && case.file.ends_with("src/main.rs");
    let mut application = false;
    let mut rebuilt = false;
    for line in stdout.lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        if row["reason"] == "build-finished" {
            return rebuilt && (!launches_binary || application) && row["success"] == true;
        }
        if row["reason"] != "compiler-artifact" || !row["executable"].is_string() {
            continue;
        }
        let name = &row["target"]["name"];
        let kind = |s: &str| {
            row["target"]["kind"]
                .as_array()
                .is_some_and(|k| k.iter().any(|v| v == s))
        };
        let child = launches_binary
            && kind("bin")
            && name == &case.package
            && row["profile"]["test"] == false
            && row["target"]["src_path"]
                .as_str()
                .is_some_and(|path| Path::new(path).ends_with(&case.file));
        let selected = row["profile"]["test"] == true
            && match case.target.as_str() {
                "--lib" => (kind("lib") || kind("rlib")) && name == &case.package.replace('-', "_"),
                "--bins" => kind("bin"),
                other => kind(other.trim_start_matches("--")) && name == &case.test,
            };
        if selected || child {
            let executable = row["executable"].as_str().unwrap();
            match (&mut built, row["fresh"].as_bool()) {
                (Builds::Baseline(seen), Some(false)) => {
                    seen.insert(executable.to_owned());
                }
                (Builds::Baseline(seen), Some(true)) if seen.contains(executable) => (),
                (Builds::Mutant(_), Some(false)) => (),
                (Builds::Mutant(seen), Some(true))
                    if launches_binary && selected && seen.contains(executable) => {}
                _ => return false,
            }
            rebuilt |= selected;
            application |= child;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template() -> Case {
        inventory()
            .unwrap()
            .cases
            .into_iter()
            .find(|c| c.name == "r1-observe-scan-collection-limit")
            .unwrap()
    }

    #[test]
    fn diagnostic_distinguishes_compile_error_survivor_and_missing_logs() -> Result<()> {
        let case = template();
        let name = &case.name;
        const FIXTURE: &str = "WDB_PREVIEW_DIAGNOSTIC_FIXTURE";
        if let Some(output) = std::env::var_os(FIXTURE) {
            explain(Path::new(&output), &case);
            return Ok(());
        }
        // Capture the real stderr without redirecting other tests in this process.
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "preview-message")?;
        let check = |expected: &str| -> Result<()> {
            let output = std::process::Command::new(std::env::current_exe()?)
                .args(["--exact", "mutations::preview::tests::diagnostic_distinguishes_compile_error_survivor_and_missing_logs", "--nocapture"])
                .env(FIXTURE, tmp.path())
                .output()?;
            assert!(output.status.success());
            let stderr = String::from_utf8(output.stderr)?;
            assert_eq!(stderr.trim(), format!("{name}: {expected}"));
            Ok(())
        };
        check(&format!(
            "check the rebuild, test selection and {name}.process.json"
        ))?;
        fs::write(
            tmp.path().join(format!("{name}.stdout.log")),
            "test result: ok. 1 passed",
        )?;
        check("test still passed. Check the changed branch and assertion.")?;
        fs::write(
            tmp.path().join(format!("{name}.stderr.log")),
            "warning\nerror: build failed\nerror: later",
        )?;
        check("error: build failed")
    }

    #[test]
    fn cache_leases_are_exclusive_and_refresh_even_backdated_inputs() -> Result<()> {
        use crate::support::Scratch;
        let t = Scratch::new(&std::env::temp_dir(), "preview")?;
        let root = t.path();
        let slot = Cache::acquire(root, root)?.unwrap();
        assert!(!slot.reused());
        assert!(Cache::acquire(root, root)?.is_none());
        fs::create_dir(slot.build())?;
        let marker = slot.dir.join("ready");
        let path = slot.source();
        slot.release()?;
        fs::File::open(&marker)?.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(60))?;
        let slot = Cache::acquire(root, root)?.unwrap();
        assert!(slot.reused());
        let copy = root.join("copy");
        fs::create_dir(&copy)?;
        fs::write(copy.join("test.rs"), "changed")?;
        fs::File::open(copy.join("test.rs"))?.set_modified(SystemTime::UNIX_EPOCH)?;
        slot.prepare(&copy, &json!({"test.rs":"hash"}))?;
        assert!(path.join("test.rs").metadata()?.modified()? > marker.metadata()?.modified()?);
        assert!(Cache::acquire(root, root)?.is_none());
        slot.release()?;
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn unowned_aliased_or_future_cache_is_never_reused() -> Result<()> {
        let t = crate::support::Scratch::new(&std::env::temp_dir(), "preview")?;
        let root = t.path();
        let dir = root.join("target/debug/xtask-preview-v1");
        fs::create_dir_all(dir.join("build"))?;
        assert!(Cache::acquire(root, root)?.is_none());
        fs::create_dir(dir.join("ready"))?;
        fs::File::open(dir.join("ready"))?
            .set_modified(SystemTime::now() + Duration::from_secs(60))?;
        assert!(Cache::acquire(root, root)?.is_none());
        fs::remove_dir(dir.join("build"))?;
        std::os::unix::fs::symlink(root, dir.join("build"))?;
        fs::File::open(dir.join("ready"))?.set_modified(SystemTime::UNIX_EPOCH)?;
        assert!(Cache::acquire(root, root)?.is_none());
        assert!(!dir.join("active").exists());
        Ok(())
    }
    fn draft(line: Option<usize>) -> Draft {
        Draft {
            like: template().name,
            old: "check()?".into(),
            new: "check().unwrap()".into(),
            line,
            test: None,
        }
    }

    #[test]
    fn draft_finds_only_a_unique_production_occurrence() {
        let source = "check()?;\nsecond();\ncheck()?;\n#[cfg(test)]\nmod tests { check()?; }";
        let make = |line| draft(line).expand(template(), "d".into(), source);
        assert!(make(None).is_err());
        assert!(make(Some(2)).is_err());
        assert!(make(Some(5)).is_err());
        assert!(
            draft(Some(1))
                .expand(template(), "d".into(), "check()?;check()?;")
                .is_err()
        );
        let case = make(Some(3)).unwrap();
        assert_eq!((case.occurrence, case.matches), (2, Some(2)));
        assert_eq!(
            apply(&case, source).unwrap(),
            "check()?;\nsecond();\ncheck().unwrap();\n#[cfg(test)]\nmod tests { check()?; }"
        );
    }

    #[test]
    fn test_override_keeps_integration_binary_and_updates_lib_filter() {
        let mut custom = draft(None);
        custom.test = Some("suite::new_test".into());
        let mut case = template();
        case.exact_test = None;
        let integration = custom.expand(case.clone(), "d".into(), "check()?").unwrap();
        assert_eq!(integration.test, case.test);
        assert_eq!(integration.exact_test.as_deref(), Some("suite::new_test"));
        case.target = "--lib".into();
        let mut replacement = draft(None);
        assert!(
            draft(None)
                .expand(case.clone(), "d".into(), "check()?")
                .is_err()
        );
        replacement.test = Some("new_test".into());
        let lib = replacement.expand(case, "d".into(), "check()?").unwrap();
        assert_eq!(lib.test, "new_test");
        assert_eq!(lib.exact_test.as_deref(), Some("new_test"));
    }

    #[test]
    fn process_test_requires_a_rebuilt_application_and_known_harness() {
        let mut case = template();
        case.file = "apps/example/src/main.rs".into();
        case.package = "example".into();
        case.test = "decisions".into();
        case.target = "--test".into();
        let mut driver = json!({"reason":"compiler-artifact","profile":{"test":true},
            "executable":"target/decisions","target":{"name":"decisions","kind":["test"]},"fresh":false});
        let mut app = json!({"reason":"compiler-artifact","profile":{"test":false},
            "executable":"target/example","target":{"name":"example","kind":["bin"],
            "src_path":"checkout/apps/example/src/main.rs"},"fresh":false});
        let log = |rows: &[&Value]| {
            let mut output = rows
                .iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>();
            output.push_str(r#"{"reason":"build-finished","success":true}"#);
            output
        };
        let mut seen = BTreeSet::new();
        assert!(fresh_build(
            &log(&[&driver, &app]),
            &case,
            Builds::Baseline(&mut seen)
        ));
        driver["fresh"] = json!(true);
        let check = |rows: &[&Value]| fresh_build(&log(rows), &case, Builds::Mutant(&seen));
        assert!(check(&[&app, &driver]));
        assert!(!check(&[&app]));
        assert!(!check(&[&driver]));
        driver["executable"] = json!("target/unknown");
        assert!(!check(&[&driver, &app]));
        driver["fresh"] = json!(false);
        app["fresh"] = json!(true);
        assert!(!check(&[&driver, &app]));
        app["fresh"] = json!(false);
        app["target"]["src_path"] = json!("another/src/main.rs");
        assert!(!check(&[&driver, &app]));
    }

    #[test]
    fn cached_or_unrelated_artifacts_and_failed_compilation_never_count() {
        let case = template();
        let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},
            "executable":"target/test","target":{"name":case.test,"kind":["test"]},"fresh":false});
        let run = |row: &Value, ok| {
            fresh_build(
                &format!(
                    "{row}\n{{\"reason\":\"build-finished\",\"success\":{ok}}}\nrunning 1 test"
                ),
                &case,
                Builds::Baseline(&mut BTreeSet::new()),
            )
        };
        assert!(run(&artifact, true));
        assert!(!run(&artifact, false));
        assert!(!fresh_build(
            &artifact.to_string(),
            &case,
            Builds::Baseline(&mut BTreeSet::new())
        ));
        for key in [
            "/fresh",
            "/target/name",
            "/target/kind",
            "/profile/test",
            "/executable",
        ] {
            let mut other = artifact.clone();
            *other.pointer_mut(key).unwrap() = Value::Null;
            assert!(!run(&other, true));
        }
        let mut cached = artifact;
        cached["fresh"] = json!(true);
        assert!(!run(&cached, true));
        let output =
            |row: &Value| format!("{row}\n{{\"reason\":\"build-finished\",\"success\":true}}");
        let mut built = BTreeSet::new();
        assert!(!fresh_build(
            &output(&cached),
            &case,
            Builds::Baseline(&mut built)
        ));
        let mut compiled = cached.clone();
        compiled["fresh"] = json!(false);
        assert!(fresh_build(
            &output(&compiled),
            &case,
            Builds::Baseline(&mut built)
        ));
        assert!(fresh_build(
            &output(&cached),
            &case,
            Builds::Baseline(&mut built)
        ));
        cached["executable"] = json!("target/another");
        assert!(!fresh_build(
            &output(&cached),
            &case,
            Builds::Baseline(&mut built)
        ));
    }
}

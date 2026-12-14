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
        true,
    )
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

pub(super) fn rebuilt(output: &Path, case: &Case) -> Result<bool> {
    let stdout = fs::read(output.join(format!("{}.stdout.log", case.name)))?;
    Ok(fresh_build(&String::from_utf8_lossy(&stdout), case))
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

fn fresh_build(stdout: &str, case: &Case) -> bool {
    let mut rebuilt = false;
    for line in stdout.lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        if row["reason"] == "build-finished" {
            return rebuilt && row["success"] == true;
        }
        if row["reason"] != "compiler-artifact"
            || row["profile"]["test"] != true
            || !row["executable"].is_string()
        {
            continue;
        }
        let name = &row["target"]["name"];
        let kind = |s: &str| {
            row["target"]["kind"]
                .as_array()
                .is_some_and(|k| k.iter().any(|v| v == s))
        };
        let selected = match case.target.as_str() {
            "--lib" => (kind("lib") || kind("rlib")) && name == &case.package.replace('-', "_"),
            "--bins" => kind("bin"),
            other => kind(other.trim_start_matches("--")) && name == &case.test,
        };
        if selected {
            if row["fresh"] != false {
                return false;
            }
            rebuilt = true;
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
            )
        };
        assert!(run(&artifact, true));
        assert!(!run(&artifact, false));
        assert!(!fresh_build(&artifact.to_string(), &case));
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
    }
}

//! Source-bound references and reviewed source pairs. Reference matching never
//! upgrades a historical disposition or claims test execution/compiler MC/DC.
use super::{Result, hash};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};
use syn::visit::Visit;

fn ensure(ok: bool, message: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into().into())
    }
}
fn strings(value: &Value) -> Result<Vec<&str>> {
    value
        .as_array()
        .ok_or("expected string array")?
        .iter()
        .map(|v| v.as_str().ok_or_else(|| "expected string".into()))
        .collect()
}
fn read(root: &Path, name: &str) -> Result<Vec<u8>> {
    let relative = Path::new(name);
    ensure(
        !name.is_empty()
            && relative
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
        "repository-relative file required",
    )?;
    let path = root.join(relative).canonicalize()?;
    ensure(path.starts_with(root), "reference outside source root")?;
    Ok(fs::read(path)?)
}
fn pins(root: &Path, value: &Value) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for (name, expected) in value.as_object().ok_or("file pins required")? {
        let actual = hash(&read(root, name)?);
        ensure(
            expected.as_str() == Some(&actual),
            format!("stale file pin: {name}"),
        )?;
        out.insert(name.clone(), actual);
    }
    Ok(out)
}
fn matches(file: &str, pattern: &str) -> bool {
    if pattern.ends_with('/') {
        file.starts_with(pattern)
    } else {
        file == pattern
    }
}
fn location(loc: &Value, sources: &BTreeMap<String, Vec<u8>>) -> Result<()> {
    let name = loc["file"]
        .as_str()
        .ok_or("source location file required")?;
    let bytes = sources
        .get(name)
        .ok_or("location outside inventoried source")?;
    let start = usize::try_from(loc["start_byte"].as_u64().ok_or("source start required")?)?;
    let end = usize::try_from(loc["end_byte"].as_u64().ok_or("source end required")?)?;
    let slice = bytes.get(start..end).ok_or("source range outside file")?;
    ensure(
        loc["source"].as_str().map(str::as_bytes) == Some(slice)
            && loc["sha256"].as_str() == Some(&hash(slice)),
        "source range text/hash mismatch",
    )
}
/// Mutation names correspond positionally to the source arm labels.
fn match_arms(control: &Value, decision: &Value) -> Result<()> {
    ensure(decision["kind"] == "match", "arm control requires a match")?;
    let arms = strings(&control["arms"])?;
    ensure(
        !arms.is_empty() && arms == strings(&decision["alternatives"])?,
        "arm labels must match all source alternatives in order",
    )?;
    let mutations = strings(&control["mutations"])?;
    ensure(
        mutations.len() == arms.len()
            && mutations.iter().collect::<BTreeSet<_>>().len() == arms.len(),
        "one distinct mutation required for each arm",
    )
}
fn table(control: &Value, width: usize) -> Result<()> {
    let rows = control["table"]
        .as_array()
        .ok_or("decision table required")?;
    let mut parsed = BTreeMap::new();
    for row in rows {
        let values = row["conditions"]
            .as_array()
            .ok_or("table conditions required")?;
        ensure(
            values.len() == width,
            "table width differs from source conditions",
        )?;
        let values = values
            .iter()
            .map(|v| v.as_bool().ok_or("Boolean table condition required"))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let outcome = row["outcome"].as_bool().ok_or("Boolean outcome required")?;
        ensure(
            parsed.insert(values, outcome).is_none(),
            "duplicate table input",
        )?;
    }
    ensure(width > 0, "empty source condition set")?;
    for i in 0..width {
        ensure(
            parsed.iter().any(|(inputs, outcome)| {
                // Only one input vector can witness independence with this row.
                let mut other = inputs.clone();
                other[i] = !other[i];
                parsed.get(&other).is_some_and(|value| value != outcome)
            }),
            format!("no independent pair for condition {i}"),
        )?;
    }
    Ok(())
}
#[derive(Default)]
struct Tests(BTreeMap<String, Vec<bool>>);
impl<'a> Visit<'a> for Tests {
    fn visit_item_fn(&mut self, node: &'a syn::ItemFn) {
        if node.attrs.iter().any(|a| a.path().is_ident("test")) {
            let ignored = node.attrs.iter().any(|a| a.path().is_ident("ignore"));
            self.0
                .entry(node.sig.ident.to_string())
                .or_default()
                .push(ignored);
        }
        // The test harness cannot discover functions nested inside a function.
    }
}

// A keyword hash alone cannot identify a decision: almost every residual has
// the same `?` hash. Reuse explicit rows only under an unchanged full-file pin,
// exact source position/range, kind and owner. Ambiguity remains manual work.
#[cfg(test)]
fn historical_rows(text: &str, file: &str, d: &Value) -> Vec<Value> {
    historical_rows_in_scope(text, file, d, false)
}
fn ledger_cells(row: &str) -> Option<Vec<&str>> {
    Some(
        row.strip_prefix('|')?
            .strip_suffix('|')?
            .split('|')
            .map(str::trim)
            .map(|s| {
                s.strip_prefix('`')
                    .and_then(|s| s.strip_suffix('`'))
                    .unwrap_or(s)
            })
            .collect(),
    )
}

// Some pin tables annotate the source with the fixture used for the run.
fn source_pin(row: &str) -> Option<(&str, &str)> {
    let cells = ledger_cells(row)?;
    let [path, digest] = cells.as_slice() else {
        return None;
    };
    let path = path
        .split_once("` with ")
        .map_or(*path, |(p, _)| p.trim_start_matches('`'));
    Some((path, digest))
}

// The typed appendix abbreviates paths. The caller already verified the
// source digest. A second pinned path with this basename makes it ambiguous.
fn unique_pin(text: &str, file: &str, basename: &str) -> bool {
    let mut paths = text
        .lines()
        .filter_map(source_pin)
        .map(|(path, _)| path)
        .filter(|path| path.rsplit('/').next() == Some(basename));
    paths.next() == Some(file) && paths.next().is_none()
}

fn historical_rows_in_scope(text: &str, file: &str, d: &Value, single_source: bool) -> Vec<Value> {
    let mut section = single_source.then_some(file);
    let basename = Path::new(file).file_name().unwrap().to_str().unwrap();
    let kind = d["kind"].as_str().unwrap();
    let owner = d["owner"].as_str().unwrap();
    let loc = &d["location"];
    let start = format!("{}:{}", loc["line"], loc["column"]);
    let end = format!("{}:{}", loc["end_line"], loc["end_column"]);
    let open = format!("{file}:{start}–");
    let full = format!("{open}{end}");
    let bytes = format!("{}..{}", loc["start_byte"], loc["end_byte"]);
    let appendix = format!(":{start} [{}–{}]", loc["start_byte"], loc["end_byte"]);
    let identity = format!("{kind} / `{owner}`");
    let short = format!("{start}–{} {kind}", loc["end_column"]);
    let mut out = Vec::new();
    let matches_span = |span: &str, range: &str, ast: &str, name: &str| {
        let position = span == open || span == full;
        position && range == bytes && ast == kind && name == owner
    };
    let mut targeted = false;
    for (line, row) in text.lines().enumerate() {
        if row.starts_with('#') {
            section = row
                .split_whitespace()
                .map(|s| s.trim_matches('`'))
                .find(|s| s.ends_with(".rs"))
                .or(single_source.then_some(file));
        }
        let Some(cells) = ledger_cells(row) else {
            targeted = false;
            continue;
        };
        if cells
            .get(1)
            .is_some_and(|s| s.eq_ignore_ascii_case("target"))
        {
            targeted = true;
            continue;
        }
        // Parse only known layouts. Notes never supply missing identity cells.
        let status = match cells.as_slice() {
            [status, target, span, range, ast, name, _] => {
                if d["target"] != *target {
                    continue;
                }
                if !matches_span(span, range, ast, name) {
                    continue;
                }
                status
            }
            _ if targeted => continue,
            [status, span, range, ast, name, _] => {
                if !matches_span(span, range, ast, name) {
                    continue;
                }
                status
            }
            [span, descriptor, status, _] => {
                if let Some(path) = span.strip_suffix(&appendix) {
                    if *descriptor != identity {
                        continue;
                    }
                    if path != file && !(path == basename && unique_pin(text, file, basename)) {
                        continue;
                    }
                } else if section != Some(file) || *span != short || *descriptor != owner {
                    continue;
                }
                status
            }
            _ => continue,
        };
        if !matches!(*status, "P" | "E" | "C" | "I" | "D" | "B" | "G") {
            continue;
        }
        out.push(json!({"ledger_line":line+1,"status":status,"row":row}));
    }
    if out.len() == 1 { out } else { Vec::new() }
}

// Scope the candidate set before comparing exact condition text and optional
// offsets. Preserve source order and every candidate so ambiguity still rejects.
fn decision_scope<'a>(node: &'a Value, file: &'a Value) -> (&'a str, &'a str, &'a str) {
    (
        node["target"].as_str().unwrap_or_default(),
        file.as_str().unwrap_or_default(),
        node["owner"].as_str().unwrap_or_default(),
    )
}

// A test reference is a source binding. Execution still requires the matching
// campaign log, including the fully qualified libtest name.
fn covers_test(case: &Value, target: &Value, tests: &[Value]) -> bool {
    if case["package"] != target["package"] {
        return false;
    }
    let kind = |name: &str| {
        target["kinds"]
            .as_array()
            .is_some_and(|kinds| kinds.iter().any(|k| k == name))
    };
    let mut integration = None;
    match case["target"].as_str() {
        Some("--test") => {
            // All integration targets used by the registry follow Cargo's
            // tests/<target>.rs convention within their own package.
            let Some(parent) = target["package_manifest"]
                .as_str()
                .and_then(|s| Path::new(s).parent())
            else {
                return false;
            };
            let Some(name) = case["test"].as_str() else {
                return false;
            };
            integration = Some(parent.join("tests").join(format!("{name}.rs")));
        }
        Some("--lib") if kind("lib") || kind("rlib") || kind("proc-macro") => {}
        Some("--bin") if kind("bin") && case["test"] == target["name"] => {}
        Some("--example") if kind("example") && case["test"] == target["name"] => {}
        Some("--bins") if kind("bin") => {}
        _ => return false,
    }
    let exact = case["exact_test"]
        .as_str()
        .and_then(|s| s.rsplit("::").next());
    tests.iter().any(|test| {
        test["ignored"] != true
            && exact.is_none_or(|name| test["name"] == name)
            && integration
                .as_ref()
                .is_none_or(|path| test["file"].as_str().map(Path::new) == Some(path.as_path()))
    })
}

pub(super) fn reconcile(root: &Path, report: &Value, manifest: &Value) -> Result<Value> {
    let catalog_review = match manifest["schema_version"].as_u64() {
        Some(1) => {
            ensure(
                !report["cargo_scope"].is_object(),
                "Cargo inventory requires review schema 2",
            )?;
            false
        }
        Some(2) => true,
        _ => return Err("unknown review schema".into()),
    };
    ensure(
        report["failures"].as_array().is_some_and(Vec::is_empty),
        "incomplete inventory cannot be reconciled",
    )?;
    let sources = pins(root, &manifest["source_files"])?;
    ensure(
        serde_json::to_value(&sources)? == report["files"],
        "source scope differs from pinned inventory",
    )?;
    ensure(
        report["source_set_sha256"].as_str() == Some(&hash(&serde_json::to_vec(&sources)?)),
        "source-set digest mismatch",
    )?;
    let references = pins(root, &manifest["reference_files"])?;
    let mut target_scopes = BTreeMap::new();
    let mut cargo_targets = BTreeMap::new();
    let mut target_counts = BTreeMap::<String, usize>::new();
    let mut historical_targets = BTreeSet::new();
    if catalog_review {
        ensure(
            report["cargo_scope"].is_object() && manifest["cargo_scope"] == report["cargo_scope"],
            "Cargo input scope differs from reviewed catalog",
        )?;
        for field in ["manifests_sha256", "lockfiles_sha256"] {
            pins(root, &report["cargo_scope"][field])?;
        }
        let catalog = &report["cargo_scope"]["catalog"];
        if !catalog.is_null() {
            let bytes = read(
                root,
                catalog["file"].as_str().ok_or("catalog file required")?,
            )?;
            ensure(
                catalog["sha256"].as_str() == Some(&hash(&bytes)),
                "workspace catalog changed during review",
            )?;
        }
        let targets = report["targets"]
            .as_array()
            .ok_or("target catalog required")?;
        ensure(
            !targets.is_empty() && manifest["targets"] == report["targets"],
            "Cargo target catalog differs from reviewed catalog",
        )?;
        let scopes = manifest["target_scopes"]
            .as_object()
            .ok_or("per-target review scopes required")?;
        ensure(
            scopes.len() == targets.len(),
            "target scope denominator differs",
        )?;
        for target in targets {
            let id = target["target"]
                .as_str()
                .ok_or("target identity required")?;
            cargo_targets.insert(id, target);
            ensure(
                target_counts.insert(id.to_owned(), 0).is_none(),
                "duplicate Cargo target identity",
            )?;
            ensure(
                target["entry"]
                    .as_str()
                    .is_some_and(|s| sources.contains_key(s)),
                "target entry outside source pins",
            )?;
            let scope = scopes
                .get(id)
                .and_then(Value::as_str)
                .ok_or("target scope required")?;
            ensure(
                matches!(scope, "runtime" | "driver" | "tooling"),
                "unknown target review scope",
            )?;
            target_scopes.insert(id.to_owned(), scope);
        }
        for target in strings(&manifest["historical_targets"])? {
            ensure(
                target_scopes.contains_key(target) && historical_targets.insert(target),
                "duplicate or unknown historical target",
            )?;
        }
    }
    let markdown_sources = references
        .keys()
        .filter(|name| name.ends_with(".md"))
        .map(|name| {
            let bytes = read(root, name)?;
            ensure(
                hash(&bytes) == references[name],
                "reference changed during review",
            )?;
            Ok((name.clone(), String::from_utf8(bytes)?))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;
    let groups = manifest["groups"]
        .as_array()
        .ok_or("review groups required")?;
    let mut names = BTreeSet::new();
    for g in groups {
        let name = g["name"].as_str().ok_or("group name required")?;
        ensure(
            !name.is_empty() && names.insert(name),
            "duplicate/empty review group",
        )?;
        ensure(
            matches!(g["scope"].as_str(), Some("runtime" | "driver" | "tooling")),
            "unknown review scope",
        )?;
        ensure(
            g["residual"].as_str().is_some_and(|s| !s.is_empty()),
            "explicit residual scope required",
        )?;
        let refs = strings(&g["references"])?;
        let paths = strings(&g["paths"])?;
        ensure(!paths.is_empty(), "empty source paths")?;
        if let Some(single) = g.get("single_source_ledgers") {
            ensure(
                paths.len() == 1 && !paths[0].ends_with('/'),
                "single-source ledger requires one explicit source",
            )?;
            for reference in strings(single)? {
                ensure(
                    refs.contains(&reference),
                    "single-source ledger must be a pinned group reference",
                )?;
            }
        }
        ensure(!refs.is_empty(), "empty group references")?;
        for name in refs {
            ensure(
                references.contains_key(name),
                format!("unpinned reference: {name}"),
            )?;
        }
    }
    let mut bindings = BTreeMap::new();
    for (file, sha) in &sources {
        let selected = groups
            .iter()
            .filter(|g| {
                strings(&g["paths"]).is_ok_and(|paths| paths.iter().any(|p| matches(file, p)))
            })
            .collect::<Vec<_>>();
        ensure(
            selected.len() == 1,
            format!("expected exactly one source disposition: {file}"),
        )?;
        let g = selected[0];
        let mut legacy_matches = Vec::new();
        for reference in strings(&g["references"])? {
            if reference.ends_with(".md") {
                let text = &markdown_sources[reference];
                if text
                    .lines()
                    .filter_map(source_pin)
                    .any(|(path, digest)| path == file && digest == sha)
                {
                    legacy_matches.push(reference);
                }
            }
        }
        bindings.insert(file.clone(), json!({"source_sha256":sha,"group":g["name"],"scope":g["scope"],"references":g["references"],"residual":g["residual"],"single_source_ledgers":g.get("single_source_ledgers").cloned().unwrap_or(json!([])),"matching_historical_full_file_pins":legacy_matches}));
    }
    // No basename matching: target, owner, kind and complete condition text all
    // have to match exactly once. A changed source pin rejects before this point.
    let mutations: Value = serde_json::from_slice(&read(root, "xtask/tests/mutations.json")?)?;
    ensure(
        references.contains_key("xtask/tests/mutations.json"),
        "mutation fixture must be pinned",
    )?;
    coordinator_source_pins(root, &mutations, &sources, &references)?;
    let decisions = report["decisions"].as_array().ok_or("decisions required")?;
    let mut ids = BTreeSet::new();
    let source_bytes = sources
        .keys()
        .map(|name| Ok((name.clone(), read(root, name)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    for (name, bytes) in &source_bytes {
        ensure(hash(bytes) == sources[name], "source changed during review")?;
    }
    for d in decisions {
        if catalog_review {
            ensure(
                d["target"]
                    .as_str()
                    .is_some_and(|t| target_counts.contains_key(t)),
                "decision outside target catalog",
            )?;
        }
        *target_counts
            .entry(d["target"].as_str().ok_or("target required")?.into())
            .or_default() += 1;
        location(&d["location"], &source_bytes)?;
        for condition in d["conditions"].as_array().ok_or("conditions required")? {
            location(condition, &source_bytes)?;
        }
        ensure(
            ids.insert(d["id"].as_str().ok_or("decision ID required")?),
            "duplicate decision ID",
        )?;
    }
    ensure(
        serde_json::to_value(&target_counts)? == manifest["target_records"],
        "source decision denominator changed",
    )?;
    for boundary in ["blind_spots", "exclusions"] {
        for record in report[boundary]
            .as_array()
            .ok_or("source boundaries required")?
        {
            if catalog_review {
                ensure(
                    record["target"]
                        .as_str()
                        .is_some_and(|t| target_counts.contains_key(t)),
                    "source boundary outside target catalog",
                )?;
            }
            location(&record["location"], &source_bytes)?;
        }
    }
    let mut mutations_by_name = BTreeMap::new();
    for case in mutations["cases"]
        .as_array()
        .ok_or("mutation cases required")?
    {
        let name = case["name"].as_str().ok_or("mutation name required")?;
        ensure(
            mutations_by_name.insert(name, case).is_none(),
            format!("duplicate mutation: {name}"),
        )?;
    }
    let mut by_scope = BTreeMap::<_, Vec<_>>::new();
    for d in decisions {
        by_scope
            .entry(decision_scope(d, &d["location"]["file"]))
            .or_default()
            .push(d);
    }
    let mut direct_names = BTreeMap::<_, Vec<_>>::new();
    let mut pairs = BTreeMap::<_, Vec<_>>::new();
    let mut tests_by_file = BTreeMap::new();
    let mut control_names = BTreeSet::new();
    let mut controls = Vec::new();
    for c in manifest["controls"].as_array().ok_or("controls required")? {
        let name = c["name"].as_str().ok_or("control name required")?;
        ensure(control_names.insert(name), "duplicate control name")?;
        let s = &c["selector"];
        let start_byte = s
            .get("start_byte")
            .map(|value| value.as_u64().ok_or("invalid control start byte"))
            .transpose()?;
        let key = decision_scope(s, &s["file"]);
        let selected = by_scope
            .get(&key)
            .into_iter()
            .flatten()
            .copied()
            .filter(|d| {
                d["target"] == s["target"]
                    && d["location"]["file"] == s["file"]
                    && d["owner"] == s["owner"]
                    && d["kind"] == s["kind"]
                    && start_byte
                        .is_none_or(|byte| d["location"]["start_byte"].as_u64() == Some(byte))
                    && json!(
                        d["conditions"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|x| x["source"].clone())
                            .collect::<Vec<_>>()
                    ) == s["conditions"]
            })
            .collect::<Vec<_>>();
        ensure(
            selected.len() == 1,
            format!("ambiguous or missing decision: {name}"),
        )?;
        let d = selected[0];
        match c["disposition"].as_str() {
            Some("directed_source_pair") => source_table(c, d)?,
            Some("match_arm_control") => match_arms(c, d)?,
            Some("propagation_control") => ensure(
                d["kind"] == "try_propagation",
                "propagation control must select a residual",
            )?,
            _ => return Err("unknown control disposition".into()),
        }
        let tests = c["tests"].as_array().ok_or("test references required")?;
        ensure(!tests.is_empty(), "empty test reference set")?;
        for test in tests {
            let file = test["file"].as_str().ok_or("test file required")?;
            let names = match tests_by_file.entry(file) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let reference;
                    let bytes = if let Some(source) = source_bytes.get(file) {
                        source.as_slice()
                    } else {
                        let expected = references.get(file).ok_or("unpinned test source")?;
                        reference = read(root, file)?;
                        ensure(
                            hash(&reference) == *expected,
                            "test source changed during review",
                        )?;
                        &reference
                    };
                    let mut names = Tests::default();
                    names.visit_file(&syn::parse_file(std::str::from_utf8(bytes)?)?);
                    entry.insert(names)
                }
            };
            let ignored = test.get("ignored").unwrap_or(&Value::Bool(false));
            ensure(
                test["name"]
                    .as_str()
                    .and_then(|n| names.0.get(n))
                    .is_some_and(|flags| flags.len() == 1 && ignored.as_bool() == Some(flags[0])),
                format!("missing/ambiguous #[test] for {name}"),
            )?;
        }
        let guards = strings(&c["mutations"])?;
        ensure(!guards.is_empty(), "mutation control required")?;
        for guard in guards {
            let case = mutations_by_name
                .get(guard)
                .ok_or_else(|| format!("missing mutation: {guard}"))?;
            ensure(
                case["file"] == s["file"],
                format!("wrong mutation source: {guard}"),
            )?;
            if let Some(target) = cargo_targets.get(key.0) {
                ensure(
                    covers_test(case, target, tests),
                    format!("mutation target or test mismatch: {guard}"),
                )?;
            }
        }
        direct_names
            .entry(d["id"].as_str().unwrap())
            .or_default()
            .push(c["name"].clone());
        if c["disposition"] == "directed_source_pair" {
            pairs.entry(key).or_default().push((c, d));
        }
        let mut c = c.clone();
        c["decision_id"] = d["id"].clone();
        c["execution"] = json!("not inferred from source references; see recorded campaigns");
        controls.push(c);
    }
    let arm_decisions: BTreeSet<_> = controls
        .iter()
        .filter(|control| control["disposition"] == "match_arm_control")
        .filter_map(|control| control["decision_id"].as_str())
        .collect();
    let mut counts = BTreeMap::<String, usize>::new();
    let mut reused = BTreeMap::<String, usize>::new();
    let mut gaps = BTreeMap::<String, usize>::new();
    let records = decisions.iter().map(|d| {
        let b = &bindings[d["location"]["file"].as_str().unwrap()];
        let scope = target_scopes.get(d["target"].as_str().unwrap()).copied().unwrap_or(b["scope"].as_str().unwrap());
        *counts.entry(scope.into()).or_default() += 1;
        let direct = direct_names.remove(d["id"].as_str().unwrap()).unwrap_or_default();
        let condition_sources = json!(d["conditions"].as_array().unwrap().iter().map(|c| c["source"].clone()).collect::<Vec<_>>());
        let mut historical = Vec::new();
        for reference in b["matching_historical_full_file_pins"].as_array().unwrap() {
            if catalog_review && !historical_targets.contains(d["target"].as_str().unwrap()) { continue; }
            let reference = reference.as_str().unwrap();
            let single = b["single_source_ledgers"].as_array().unwrap().iter().any(|v| v == reference);
            for mut row in historical_rows_in_scope(&markdown_sources[reference],d["location"]["file"].as_str().unwrap(),d,single) {
                row["reference"] = json!(reference);
                *reused.entry(row["status"].as_str().unwrap().into()).or_default() += 1;
                historical.push(row);
            }
        }
        let related = if matches!(d["kind"].as_str(),Some("short_circuit_and"|"short_circuit_or")) {
            pairs.get(&decision_scope(d,&d["location"]["file"])).into_iter().flatten().filter(|(c,parent)| {
                if c["selector"]["conditions"] != condition_sources { return false; }
                let atoms = parent["conditions"].as_array().unwrap();
                atoms.first().is_some_and(|a| a["start_byte"] == d["location"]["start_byte"]) && atoms.last().is_some_and(|a| a["end_byte"] == d["location"]["end_byte"])
            }).map(|(c,_)| c["name"].clone()).collect::<Vec<_>>()
        } else { Vec::new() };
        let partial_match = !direct.is_empty() && d["kind"] == "match"
            && d["alternatives"].as_array().is_some_and(|arms| arms.len() > 2)
            && !arm_decisions.contains(d["id"].as_str().unwrap());
        let disposition = if partial_match { "G" } else if !direct.is_empty() { "named_source_control" } else if related.len() == 1 { "C" } else if historical.iter().any(|row| row["status"] != "G") { "historical_scoped_disposition" } else { "G" };
        let reason = if partial_match {
            *gaps.entry(scope.into()).or_default() += 1;
            Some(format!("Named controls lack an explicit mapping for all match arms: {}", d["alternatives"]))
        } else if disposition == "G" {
            *gaps.entry(scope.into()).or_default() += 1;
            Some(format!("Current {} in {}::{} has no qualifying per-decision evidence or reviewed non-gap disposition; review conditions {} and alternatives {} using the pinned group references. This is an individual reconciliation gap, not predicate or propagation coverage.",d["kind"].as_str().unwrap(),d["target"].as_str().unwrap(),d["owner"].as_str().unwrap(),condition_sources,d["alternatives"]))
        } else { None };
        json!({"id":d["id"],"target":d["target"],"group":b["group"],"scope":scope,"source_scope":b["scope"],"disposition":disposition,"gap_reason":reason,"historical_rows":historical,"controls":direct,"overlap_controls":if related.len()==1 {related} else {Vec::new()}})
    }).collect::<Vec<_>>();
    let mut result = json!({"schema_version":manifest["schema_version"],"baseline":manifest["baseline"],"source_set_sha256":report["source_set_sha256"],"scope":"Current source bindings and explicit source pairs; no inferred execution, complete independence claim or compiler MC/DC percentage","source_files":bindings,"reference_files":references,"record_counts":counts,"historical_status_counts":reused,"individual_gap_counts":gaps,"records":records,"controls":controls,"blind_spots":report["blind_spots"],"exclusions":report["exclusions"],"compiler_mcdc_measured":false});
    if catalog_review {
        result["cargo_scope"] = report["cargo_scope"].clone();
        result["targets"] = report["targets"].clone();
        result["target_scopes"] = manifest["target_scopes"].clone();
        result["target_record_counts"] = json!(target_counts);
        result["historical_targets"] = manifest["historical_targets"].clone();
    }
    Ok(result)
}
const COORDINATOR_ORACLE: &str = "xtask/tests/coordinator-windows-oracle.json";

fn coordinator_source_pins(
    root: &Path,
    mutations: &Value,
    sources: &BTreeMap<String, String>,
    references: &BTreeMap<String, String>,
) -> Result<()> {
    let files = mutations["cases"]
        .as_array()
        .ok_or("mutation cases required")?
        .iter()
        .filter(|case| {
            case["name"]
                .as_str()
                .is_some_and(|name| name.starts_with("r1-coordinator-"))
        })
        .map(|case| {
            case["file"]
                .as_str()
                .ok_or("coordinator source path required")
        })
        .collect::<std::result::Result<BTreeSet<_>, _>>()?;
    if files.is_empty() && !references.contains_key(COORDINATOR_ORACLE) {
        return Ok(());
    }
    ensure(
        references.contains_key(COORDINATOR_ORACLE),
        "Windows coordinator oracle must be pinned",
    )?;
    let oracle: Value = serde_json::from_slice(&read(root, COORDINATOR_ORACLE)?)?;
    let pins = oracle["source_sha256"]
        .as_object()
        .ok_or("Windows coordinator source pins required")?;
    for file in &files {
        let current = sources
            .get(*file)
            .ok_or_else(|| format!("Windows coordinator source outside inventory: {file}"))?;
        ensure(
            pins.get(*file).and_then(Value::as_str) == Some(current.as_str()),
            format!("stale Windows coordinator source pin: {file}"),
        )?;
    }
    ensure(
        !files.is_empty() && files.len() == pins.len(),
        "Windows coordinator oracle source set differs from mutation inventory",
    )
}

pub(super) fn markdown(review: &Value) -> String {
    let mut out = format!(
        "# Current source reconciliation\n\nBaseline `{}`. References preserve their original scope; source matching does not establish test execution or compiler MC/DC.\n\n| Scope | Source records |\n|---|---:|\n",
        review["baseline"].as_str().unwrap()
    );
    for (name, count) in review["record_counts"].as_object().unwrap() {
        out.push_str(&format!("| {name} | {count} |\n"));
    }
    if let Some(targets) = review["targets"].as_array() {
        out.push_str("\n| Cargo target | Scope | Entry | Records |\n|---|---|---|---:|\n");
        for target in targets {
            let id = target["target"].as_str().unwrap();
            out.push_str(&format!(
                "| {id} | {} | {} | {} |\n",
                review["target_scopes"][id].as_str().unwrap(),
                target["entry"].as_str().unwrap(),
                review["target_record_counts"][id]
            ));
        }
    }
    out.push_str("\n| Source | Group | Matching historical file pin | Residual obligation |\n|---|---|---|---|\n");
    for (name, b) in review["source_files"].as_object().unwrap() {
        out.push_str(&format!(
            "| {name} | {} | {} | {} |\n",
            b["group"].as_str().unwrap(),
            !b["matching_historical_full_file_pins"]
                .as_array()
                .unwrap()
                .is_empty(),
            b["residual"].as_str().unwrap()
        ));
    }
    out
}

// A table can have independent pairs for every input and still describe the
// wrong expression. Check the truth value of every row, including extra rows.
// Non-Boolean decisions (e.g. iterator exhaustion) retain their own semantics.
fn source_table(control: &Value, decision: &Value) -> Result<()> {
    table(control, decision["conditions"].as_array().unwrap().len())?;
    if !matches!(
        decision["kind"].as_str(),
        Some("if" | "while" | "match_guard" | "short_circuit_and" | "short_circuit_or")
    ) {
        return Ok(());
    }
    let formula = decision["boolean_postfix"]
        .as_str()
        .ok_or("missing Boolean expression")?;
    for row in control["table"].as_array().unwrap() {
        let inputs = row["conditions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_bool().unwrap());
        ensure(
            evaluate(formula, inputs) == row["outcome"].as_bool(),
            format!(
                "source outcome mismatch for {} at {}",
                control["name"], row["conditions"]
            ),
        )?;
    }
    Ok(())
}

fn evaluate(formula: &str, mut inputs: impl Iterator<Item = bool>) -> Option<bool> {
    let mut stack = Vec::new();
    for token in formula.bytes() {
        let value = match token {
            b'x' => inputs.next()?,
            b'&' => stack.pop()? & stack.pop()?,
            b'|' => stack.pop()? | stack.pop()?,
            _ => return None,
        };
        stack.push(value);
    }
    let [answer] = stack.as_slice() else {
        return None;
    };
    inputs.next().is_none().then_some(*answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Fixture {
        root: std::path::PathBuf,
        report: Value,
        manifest: Value,
    }
    impl Fixture {
        fn new() -> Self {
            Self::from_source("fn check(a:bool,b:bool) { if a || b {} }\n#[test] fn pair() {}\n")
        }
        fn from_source(source: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "decision-review-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            let root = root.canonicalize().unwrap();
            fs::write(root.join("lib.rs"), source).unwrap();
            let mut audit = crate::Audit {
                root: root.clone(),
                ..Default::default()
            };
            audit.file(
                &root.join("lib.rs"),
                root.clone(),
                Vec::new(),
                "sample::lib",
            );
            let decision = audit.decisions.iter().find(|d| d["kind"] == "if").unwrap();
            let report = json!({"files":audit.files,"source_set_sha256":hash(&serde_json::to_vec(&audit.files).unwrap()),"decisions":audit.decisions,"blind_spots":audit.blind_spots,"exclusions":audit.exclusions,"failures":audit.failures});
            fs::write(
                root.join("ledger.md"),
                format!("| `lib.rs` | `{}` |\n", hash(source.as_bytes())),
            )
            .unwrap();
            fs::create_dir_all(root.join("xtask/tests")).unwrap();
            fs::write(
                root.join("xtask/tests/mutations.json"),
                r#"{"cases":[{"name":"a","file":"lib.rs","package":"sample","target":"--lib"},{"name":"b","file":"lib.rs","package":"sample","target":"--lib"}]}"#,
            )
            .unwrap();
            let mut refs = BTreeMap::new();
            for p in ["ledger.md", "xtask/tests/mutations.json"] {
                refs.insert(p, hash(&read(&root, p).unwrap()));
            }
            let manifest = json!({"schema_version":1,"baseline":"fixture","source_files":report["files"],"reference_files":refs,"target_records":{"sample::lib":report["decisions"].as_array().unwrap().len()},
                "groups":[{"name":"sample","scope":"runtime","paths":["lib.rs"],"references":["ledger.md"],"residual":"macro/dependency branches remain separate"}],
                "controls":[{"name":"or-pair","disposition":"directed_source_pair","selector":{"target":"sample::lib","file":"lib.rs","owner":"check","kind":"if","conditions":decision["conditions"].as_array().unwrap().iter().map(|c| c["source"].clone()).collect::<Vec<_>>()},"table":[{"conditions":[false,false],"outcome":false},{"conditions":[true,false],"outcome":true},{"conditions":[false,true],"outcome":true}],"tests":[{"file":"lib.rs","name":"pair"}],"mutations":["a","b"]}]});
            Self {
                root,
                report,
                manifest,
            }
        }
        fn review(&self) -> Result<Value> {
            reconcile(&self.root, &self.report, &self.manifest)
        }
        fn catalog(&mut self) {
            fs::write(
                self.root.join("Cargo.toml"),
                "[package]\nname='sample'\nversion='0.0.0'\n",
            )
            .unwrap();
            fs::write(self.root.join("Cargo.lock"), "version=4\n").unwrap();
            fs::write(
                self.root.join("catalog.json"),
                "{\"schema_version\":1,\"manifests\":[\"Cargo.toml\"]}",
            )
            .unwrap();
            self.report["cargo_scope"] = json!({"mode":"repository_catalog","manifests_sha256":{"Cargo.toml":hash(&read(&self.root,"Cargo.toml").unwrap())},"lockfiles_sha256":{"Cargo.lock":hash(&read(&self.root,"Cargo.lock").unwrap())},"catalog":{"file":"catalog.json","sha256":hash(&read(&self.root,"catalog.json").unwrap())}});
            self.report["targets"] = json!([{"target":"sample::lib","entry":"lib.rs","kinds":["lib"],"package":"sample","name":"lib","package_manifest":"Cargo.toml"}]);
            self.manifest["schema_version"] = json!(2);
            self.manifest["cargo_scope"] = self.report["cargo_scope"].clone();
            self.manifest["targets"] = self.report["targets"].clone();
            self.manifest["target_scopes"] = json!({"sample::lib":"runtime"});
            self.manifest["historical_targets"] = json!(["sample::lib"]);
        }
        fn zero_target(&mut self) {
            fs::write(self.root.join("zero.rs"), "fn main(){}\n").unwrap();
            self.report["files"]["zero.rs"] = json!(hash(&read(&self.root, "zero.rs").unwrap()));
            self.report["source_set_sha256"] =
                json!(hash(&serde_json::to_vec(&self.report["files"]).unwrap()));
            self.report["targets"]
                .as_array_mut()
                .unwrap()
                .push(json!({"target":"sample::zero","entry":"zero.rs","kinds":["bin"]}));
            self.manifest["source_files"] = self.report["files"].clone();
            self.manifest["groups"][0]["paths"]
                .as_array_mut()
                .unwrap()
                .push(json!("zero.rs"));
            self.manifest["targets"] = self.report["targets"].clone();
            self.manifest["target_scopes"]["sample::zero"] = json!("tooling");
            self.manifest["target_records"]["sample::zero"] = json!(0);
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }
    #[test]
    fn windows_coordinator_oracle_must_match_the_current_reviewed_source() {
        let mut fixture = Fixture::new();
        let mutation_path = "xtask/tests/mutations.json";
        let mut mutations: Value =
            serde_json::from_slice(&read(&fixture.root, mutation_path).unwrap()).unwrap();
        mutations["cases"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name":"r1-coordinator-fixture","file":"lib.rs"}));
        let bytes = serde_json::to_vec(&mutations).unwrap();
        fs::write(fixture.root.join(mutation_path), &bytes).unwrap();
        fixture.manifest["reference_files"][mutation_path] = json!(hash(&bytes));
        assert!(
            fixture
                .review()
                .unwrap_err()
                .to_string()
                .contains("oracle must be pinned")
        );

        let source = fixture.manifest["source_files"]["lib.rs"].clone();
        for (pins, expected_error) in [
            (json!({"lib.rs":source}), None),
            (
                json!({"lib.rs":"0".repeat(64)}),
                Some("stale Windows coordinator source pin: lib.rs"),
            ),
            (
                json!({"lib.rs":source, "unused.rs":"0".repeat(64)}),
                Some("source set differs"),
            ),
        ] {
            let bytes = serde_json::to_vec(&json!({"source_sha256":pins})).unwrap();
            fs::write(fixture.root.join(COORDINATOR_ORACLE), &bytes).unwrap();
            // Even a current outer pin must not authorize an obsolete inner pin.
            fixture.manifest["reference_files"][COORDINATOR_ORACLE] = json!(hash(&bytes));
            let result = fixture.review();
            if let Some(expected_error) = expected_error {
                assert!(result.unwrap_err().to_string().contains(expected_error));
            } else {
                result.unwrap();
            }
        }
    }

    #[test]
    fn historical_rows_require_exact_positions_owners_and_target_profiles() {
        let f = Fixture::new();
        let d = f.report["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["kind"] == "if")
            .unwrap();
        let row = format!(
            "| P | sample::lib | lib.rs:{}:{}– | {}..{} | if | check | pair |",
            d["location"]["line"],
            d["location"]["column"],
            d["location"]["start_byte"],
            d["location"]["end_byte"]
        );
        let text =
            format!("| Status | Target | Source span | Bytes | Kind | Owner | Evidence |\n{row}");
        assert_eq!(historical_rows(&text, "lib.rs", d)[0]["status"], "P");
        let range = format!(
            "{}..{}",
            d["location"]["start_byte"], d["location"]["end_byte"]
        );
        assert!(historical_rows(&text.replace(&range, "0..0"), "lib.rs", d).is_empty());
        assert!(
            historical_rows(&text.replace("sample::lib", "other::lib"), "lib.rs", d).is_empty()
        );
        assert!(
            historical_rows(&text.replace("| check |", "| different |"), "lib.rs", d).is_empty()
        );
        assert!(historical_rows(&text.replace("| if |", "| match |"), "lib.rs", d).is_empty());
        assert!(historical_rows(&format!("{text}\n{row}"), "lib.rs", d).is_empty());
        assert!(historical_rows("| P | if | check | 935f68319d4f |", "lib.rs", d).is_empty());
    }
    #[test]
    fn pin_requires_separate_path_and_digest_cells() {
        assert_eq!(
            source_pin("| `src/lib.rs` with a fixture | `abcd` |"),
            Some(("src/lib.rs", "abcd"))
        );
        assert_eq!(
            source_pin("| `src/lib.rs` | `abcd` |"),
            Some(("src/lib.rs", "abcd"))
        );
        for bad in [
            "| `src/lib.rs` | stale | abcd |",
            "| src/lib.rs |",
            "src/lib.rs | abcd |",
            "| src/lib.rs | abcd",
        ] {
            assert_eq!(source_pin(bad), None);
        }
    }

    fn historical_fixture() -> Value {
        json!({"target":"app::lib","kind":"if","owner":"check","location":{
            "line":12,"column":5,"end_line":12,"end_column":7,"start_byte":123,"end_byte":125
        }})
    }

    #[test]
    fn evidence_notes_cannot_supply_missing_identity_fields() {
        let d = historical_fixture();
        let row = "| P | app::lib | src/lib.rs:12:5–12:7 | 123..125 | if | check | note |";
        let count = |s: &str| historical_rows(s, "src/lib.rs", &d).len();
        let header = "| Status | Target | Position | Bytes | Kind | Owner | Evidence |";
        let plain = row.replace(" app::lib |", "");
        assert_eq!(count(&format!("{header}\n{plain}")), 0);
        assert_eq!(count(&format!("{header}\n\n{plain}")), 1);
        assert_eq!(count(&plain.replace("123..125", "0..1")), 0);
        assert_eq!(count(row), 1);
        assert_eq!(count(&row.replace("12:7", "")), 1);
        assert_eq!(count(&row.replace(" app::lib |", "")), 1);
        for (old, new, note) in [
            ("P", "X", "P"),
            ("app::lib", "other", "app::lib"),
            ("if", "for", "if"),
            ("check", "other", "`check`"),
            ("123..125", "123..oops", "note"),
            ("123..125", "0..1", "123..125"),
            ("123..125", "0..1", "[123–125]"),
            ("12:5", "12:5bad", "note"),
            ("12:7", "12:8", "note"),
            ("src/lib", "lib", "note"),
            ("12:5", "12:6", "note"),
            ("src/lib", "other/lib", "note"),
            ("if", "if other", "note"),
            ("check", "other `check`", "note"),
        ] {
            let bad = row.replace(old, new).replace("note", note);
            assert_eq!(count(&bad), 0, "{bad}");
        }
        assert_eq!(count(&format!("{row}\n{row}")), 0);
        assert_eq!(count(&row.replace("note |", "note | extra |")), 0);
        assert_eq!(count(&row.replace("note |", "note")), 0);
        assert_eq!(count(&row.replace("| P", "P")), 0);
    }

    #[test]
    fn abbreviated_appendix_needs_a_unique_file_pin() {
        let d = historical_fixture();
        let row = "| lib.rs:12:5 [123–125] | if / `check` | D | T2 |";
        let pin = format!("| `src/lib.rs` | `{}` |", "a".repeat(64));
        let count = |s: &str| historical_rows(s, "src/lib.rs", &d).len();
        let text = format!("{pin}\n{row}");
        assert_eq!(count(&text), 1);
        assert_eq!(count(row), 0);
        assert_eq!(
            count(&format!("{text}\n{}", pin.replace("src/", "other/"))),
            0
        );
        assert_eq!(count(&text.replace("src/", "else/")), 0);
        assert_eq!(
            count(&format!("{}\n{text}", pin.replace("src/", "other/"))),
            0
        );
        assert_eq!(
            count(&format!("{}\n{text}", pin.replace("lib.rs", "app.rs"))),
            1
        );
        assert_eq!(count(&row.replace("lib.rs", "src/lib.rs")), 1);
        for (old, new) in [
            ("lib.rs:", "other.rs:"),
            ("125", "oops"),
            ("if /", "for /"),
            ("D", "X"),
            ("12:5", "12:6"),
        ] {
            assert_eq!(count(&text.replace(old, new)), 0, "{old}");
        }
    }

    #[test]
    fn short_rows_are_bound_to_their_source_section() {
        let d = historical_fixture();
        let row = "| 12:5–7 if | `check` | P | pair |";
        let count = |s: &str| historical_rows(s, "src/lib.rs", &d).len();
        let text = format!("## `src/lib.rs`\n{row}");
        assert_eq!(count(row), 0);
        assert_eq!(count(&text), 1);
        assert_eq!(count(&text.replace("src/", "other/")), 0);
        assert_eq!(count(&text.replace("–7", "–8")), 0);
        assert_eq!(count(&text.replace("if", "for")), 0);
        assert_eq!(count(&text.replace("check", "other")), 0);
        assert_eq!(count(&text.replace("P", "X")), 0);
        assert_eq!(count(&format!("## src/lib.rs\n## Other\n{row}")), 0);
        assert_eq!(
            historical_rows_in_scope(row, "src/lib.rs", &d, true).len(),
            1
        );
    }

    #[test]
    fn typed_appendix_requires_the_exact_owner_position_and_byte_range() {
        let f = Fixture::new();
        let d = f.report["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["kind"] == "if")
            .unwrap();
        let l = &d["location"];
        let row = format!(
            "| lib.rs:{}:{} [{}–{}] | if / `check` | P | T2 |",
            l["line"], l["column"], l["start_byte"], l["end_byte"]
        );
        assert_eq!(historical_rows(&row, "lib.rs", d).len(), 1);
        for wrong in [
            row.replace("`check`", "`check_extra`"),
            row.replace("lib.rs:", "other.rs:"),
            row.replace("lib.rs:", "lib.rs:9"),
            row.replace(']', "0]"),
        ] {
            assert!(historical_rows(&wrong, "lib.rs", d).is_empty(), "{wrong}");
        }
    }

    #[test]
    fn exact_source_pairs_keep_references_residuals_and_execution_scope_separate() {
        let f = Fixture::new();
        let a = f.review().unwrap();
        assert_eq!(a, f.review().unwrap());
        assert_eq!(a["compiler_mcdc_measured"], false);
        assert_eq!(a["records"].as_array().unwrap().len(), 2);
        let overlap = a["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"].as_str().unwrap().ends_with(":short_circuit_or"))
            .unwrap();
        assert_eq!(overlap["disposition"], "C");
        assert_eq!(overlap["overlap_controls"], json!(["or-pair"]));
        assert_eq!(
            a["source_files"]["lib.rs"]["matching_historical_full_file_pins"],
            json!(["ledger.md"])
        );
        assert_eq!(
            a["controls"][0]["execution"],
            "not inferred from source references; see recorded campaigns"
        );
    }
    #[test]
    fn multiway_match_keeps_the_gap_until_every_arm_has_a_control() {
        let mut f = Fixture::from_source(
            "fn check(a:bool,b:bool,v:u8) { if a || b {} match v { 0 => (), 1 => (), _ => () } }\n#[test] fn pair() {}\n",
        );
        let mut control = f.manifest["controls"][0].clone();
        control["name"] = json!("dispatch");
        control["selector"]["kind"] = json!("match");
        control["selector"]["conditions"] = json!(["v"]);
        control["table"] = json!([
            {"conditions":[false],"outcome":false},{"conditions":[true],"outcome":true}
        ]);
        f.manifest["controls"].as_array_mut().unwrap().push(control);
        let partial = f.review().unwrap();
        assert_eq!(partial["individual_gap_counts"]["runtime"], 1);
        let row = partial["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"].as_str().unwrap().ends_with(":match"))
            .unwrap();
        assert_eq!(row["controls"], json!(["dispatch"]));
        assert_eq!(row["disposition"], "G");

        let path = "xtask/tests/mutations.json";
        let registry = br#"{"cases":[{"name":"a","file":"lib.rs"},{"name":"b","file":"lib.rs"},{"name":"c","file":"lib.rs"}]}"#;
        fs::write(f.root.join(path), registry).unwrap();
        f.manifest["reference_files"][path] = json!(hash(registry));
        f.manifest["controls"][1]["disposition"] = json!("match_arm_control");
        f.manifest["controls"][1]["arms"] = json!(["0", "1", "_"]);
        f.manifest["controls"][1]["mutations"] = json!(["a", "b", "c"]);
        let covered = f.review().unwrap();
        assert!(covered["individual_gap_counts"]["runtime"].is_null());
        for (arms, mutations) in [
            (json!(["0", "1"]), json!(["a", "b"])),
            (json!(["1", "0", "_"]), json!(["a", "b", "c"])),
            (json!(["0", "1", "_"]), json!(["a", "b", "a"])),
            (json!(["0", "1", "_"]), json!(["a", "b"])),
        ] {
            f.manifest["controls"][1]["arms"] = arms;
            f.manifest["controls"][1]["mutations"] = mutations;
            assert!(f.review().is_err());
        }
    }

    #[test]
    fn repeated_conditions_require_an_exact_control_start_byte() {
        let mut f = Fixture::from_source(
            "fn check(a:bool,b:bool) { if a || b {} if a || b {} }\n#[test] fn pair() {}\n",
        );
        let decisions: Vec<_> = f.report["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["kind"] == "if")
            .cloned()
            .collect();
        assert_eq!(decisions.len(), 2);
        assert!(f.review().unwrap_err().to_string().contains("ambiguous"));
        for d in decisions {
            f.manifest["controls"][0]["selector"]["start_byte"] =
                d["location"]["start_byte"].clone();
            assert_eq!(f.review().unwrap()["controls"][0]["decision_id"], d["id"]);
        }
        f.manifest["controls"][0]["selector"]["start_byte"] = json!(0);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("missing decision")
        );
        f.manifest["controls"][0]["selector"]["start_byte"] = Value::Null;
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("invalid control start byte")
        );
    }

    #[test]
    fn catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input() {
        let mut f = Fixture::new();
        f.catalog();
        f.zero_target();
        let a = f.review().unwrap();
        assert_eq!(a["schema_version"], 2);
        assert_eq!(a["target_record_counts"]["sample::zero"], 0);
        assert_eq!(a["targets"].as_array().unwrap().len(), 2);
        assert!(markdown(&a).contains("| sample::zero | tooling | zero.rs | 0 |"));
        for name in ["Cargo.toml", "Cargo.lock", "catalog.json"] {
            let original = fs::read(f.root.join(name)).unwrap();
            fs::write(f.root.join(name), b"changed").unwrap();
            assert!(f.review().is_err(), "changed {name} accepted");
            fs::write(f.root.join(name), original).unwrap();
        }
        f.manifest["schema_version"] = json!(1);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("requires review schema 2")
        );
    }
    #[test]
    fn live_root_workspace_reports_also_require_target_bound_review_schema() {
        let mut f = Fixture::new();
        f.catalog();
        f.report["cargo_scope"]["mode"] = json!("root_workspace");
        f.report["cargo_scope"]["catalog"] = Value::Null;
        f.manifest["schema_version"] = json!(1);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("requires review schema 2")
        );
    }
    #[test]
    fn catalog_review_rejects_target_omissions_unknown_scopes_and_zero_count_changes() {
        for mutation in 0..7 {
            let mut f = Fixture::new();
            f.catalog();
            f.zero_target();
            match mutation {
                0 => {
                    f.report["targets"].as_array_mut().unwrap().pop();
                }
                1 => {
                    f.manifest["target_scopes"]
                        .as_object_mut()
                        .unwrap()
                        .remove("sample::zero");
                }
                2 => f.manifest["target_scopes"]["sample::zero"] = json!("covered"),
                3 => {
                    f.manifest["target_records"]
                        .as_object_mut()
                        .unwrap()
                        .remove("sample::zero");
                }
                4 => f.manifest["historical_targets"] = json!(["not-a-target"]),
                5 => f.report["decisions"][0]["target"] = json!("not-a-target"),
                6 => {
                    f.report["targets"][1]["target"] = json!("sample::lib");
                    f.manifest["targets"] = f.report["targets"].clone();
                }
                _ => unreachable!(),
            }
            assert!(f.review().is_err(), "catalog mutation {mutation} accepted");
        }
    }
    #[test]
    fn shared_files_do_not_transfer_historical_rows_or_runtime_scope_to_new_targets() {
        let mut f = Fixture::new();
        f.catalog();
        f.manifest["controls"] = json!([]);
        let d = f.report["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["kind"] == "if")
            .unwrap();
        fs::write(
            f.root.join("ledger.md"),
            format!(
                "| `lib.rs` | `{}` |\n| P | lib.rs:{}:{}– | {}..{} | if | check | pair |\n",
                f.manifest["source_files"]["lib.rs"].as_str().unwrap(),
                d["location"]["line"],
                d["location"]["column"],
                d["location"]["start_byte"],
                d["location"]["end_byte"]
            ),
        )
        .unwrap();
        f.manifest["reference_files"]["ledger.md"] =
            json!(hash(&read(&f.root, "ledger.md").unwrap()));
        let mut added = f.report["decisions"].as_array().unwrap().clone();
        for d in &mut added {
            d["target"] = json!("fuzz::lib");
            d["id"] = json!(format!("fuzz-{}", d["id"].as_str().unwrap()));
        }
        f.manifest["target_records"]["fuzz::lib"] = json!(added.len());
        f.report["decisions"].as_array_mut().unwrap().extend(added);
        f.report["targets"]
            .as_array_mut()
            .unwrap()
            .push(json!({"target":"fuzz::lib","entry":"lib.rs","kinds":["lib"]}));
        f.manifest["targets"] = f.report["targets"].clone();
        f.manifest["target_scopes"]["fuzz::lib"] = json!("tooling");
        let a = f.review().unwrap();
        assert_eq!(a["historical_status_counts"]["P"], 1);
        assert_eq!(a["record_counts"]["runtime"], 2);
        assert_eq!(a["individual_gap_counts"]["tooling"], 2);
        for row in a["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"] == "fuzz::lib")
        {
            assert_eq!(row["scope"], "tooling");
            assert_eq!(row["source_scope"], "runtime");
            assert_eq!(row["disposition"], "G");
            assert!(row["historical_rows"].as_array().unwrap().is_empty());
        }
    }
    #[test]
    fn unmatched_records_receive_individual_condition_gap_reasons() {
        let mut f = Fixture::new();
        f.manifest["controls"] = json!([]);
        let a = f.review().unwrap();
        assert_eq!(a["individual_gap_counts"]["runtime"], 2);
        for r in a["records"].as_array().unwrap() {
            assert_eq!(r["disposition"], "G");
            let reason = r["gap_reason"].as_str().unwrap();
            assert!(reason.contains("sample::lib::check"));
            assert!(reason.contains("[\"a\",\"b\"]"));
        }
    }
    #[test]
    fn stale_source_pins_cannot_reuse_a_current_row() {
        let mut f = Fixture::new();
        let d = f.report["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["kind"] == "if")
            .unwrap();
        let l = &d["location"];
        let row = format!(
            "| P | lib.rs:{}:{}– | {}..{} | if | check | pair |",
            l["line"], l["column"], l["start_byte"], l["end_byte"]
        );
        let sha = f.manifest["source_files"]["lib.rs"]
            .as_str()
            .unwrap()
            .to_owned();
        for (path, digest, expected) in [
            ("lib.rs", sha.clone(), true),
            ("other.rs", sha.clone(), false),
            ("lib.rs", format!("{sha}0"), false),
            ("lib.rs", format!("stale | {sha}"), false),
        ] {
            let text = format!("| `{path}` | `{digest}` |\n{row}");
            fs::write(f.root.join("ledger.md"), &text).unwrap();
            f.manifest["reference_files"]["ledger.md"] = json!(hash(text.as_bytes()));
            assert_eq!(
                f.review().unwrap()["historical_status_counts"]["P"] == 1,
                expected,
                "{path} {digest}"
            );
        }
    }

    #[test]
    fn a_historical_gap_row_remains_an_individual_gap() {
        let mut f = Fixture::new();
        let d = f.report["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["kind"] == "if")
            .unwrap();
        fs::write(f.root.join("ledger.md"),format!("| `lib.rs` | `{}` |\n| G | lib.rs:{}:{}– | {}..{} | if | check | unresolved predicate |\n",f.manifest["source_files"]["lib.rs"].as_str().unwrap(),d["location"]["line"],d["location"]["column"],d["location"]["start_byte"],d["location"]["end_byte"])).unwrap();
        f.manifest["reference_files"]["ledger.md"] =
            json!(hash(&read(&f.root, "ledger.md").unwrap()));
        let with_control = f.review().unwrap();
        let qualified = with_control["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == d["id"])
            .unwrap();
        assert_eq!(qualified["historical_rows"][0]["status"], "G");
        assert_eq!(qualified["disposition"], "named_source_control");
        assert!(
            with_control["individual_gap_counts"]
                .as_object()
                .unwrap()
                .is_empty()
        );
        f.manifest["controls"] = json!([]);
        let review = f.review().unwrap();
        let row = review["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == d["id"])
            .unwrap();
        assert_eq!(row["historical_rows"][0]["status"], "G");
        assert_eq!(row["disposition"], "G");
        assert_eq!(review["individual_gap_counts"]["runtime"], 2);
        assert!(row["gap_reason"].as_str().is_some_and(|r| !r.is_empty()));
    }
    #[test]
    fn position_only_rows_need_an_explicit_single_source_ledger() {
        let mut f = Fixture::new();
        f.manifest["controls"] = json!([]);
        let d = f.report["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["kind"] == "if")
            .unwrap();
        let text = format!(
            "| `lib.rs` | `{}` |\n| Record | Owner | Status | Evidence |\n| {}:{}–{} if | `check` | P | pair |\n",
            f.manifest["source_files"]["lib.rs"].as_str().unwrap(),
            d["location"]["line"],
            d["location"]["column"],
            d["location"]["end_column"]
        );
        fs::write(f.root.join("ledger.md"), text).unwrap();
        f.manifest["reference_files"]["ledger.md"] =
            json!(hash(&read(&f.root, "ledger.md").unwrap()));
        assert_eq!(f.review().unwrap()["individual_gap_counts"]["runtime"], 2);
        f.manifest["groups"][0]["single_source_ledgers"] = json!(["ledger.md"]);
        let a = f.review().unwrap();
        assert_eq!(a["historical_status_counts"]["P"], 1);
        assert_eq!(a["individual_gap_counts"]["runtime"], 1);
        f.manifest["groups"][0]["paths"] = json!(["lib.rs", "other.rs"]);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("single-source ledger")
        );
    }
    #[test]
    fn changed_source_and_reference_bytes_reject() {
        let f = Fixture::new();
        fs::write(f.root.join("lib.rs"), "changed").unwrap();
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("stale file pin")
        );
        let f = Fixture::new();
        fs::write(f.root.join("ledger.md"), "changed").unwrap();
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("stale file pin")
        );
    }
    #[test]
    fn omitted_or_ambiguous_source_dispositions_reject() {
        let mut f = Fixture::new();
        f.manifest["groups"][0]["paths"] = json!(["other.rs"]);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("exactly one source disposition")
        );
        let mut f = Fixture::new();
        let mut g = f.manifest["groups"][0].clone();
        g["name"] = json!("duplicate-scope");
        f.manifest["groups"].as_array_mut().unwrap().push(g);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("exactly one source disposition")
        );
    }
    #[test]
    fn table_matches_exhaustive_partial_truth_tables() {
        // Every input vector is absent, false or true. Enumerate all partial
        // functions through three conditions, including constant outcomes.
        for width in 1..=3 {
            let count = 1usize << width;
            for mut encoding in 0..3usize.pow(count as u32) {
                let mut rows = Vec::new();
                let mut witnesses = 0;
                let mut seen = Vec::new();
                for input in 0..count {
                    let digit = encoding % 3;
                    encoding /= 3;
                    if digit == 0 {
                        continue;
                    }
                    let outcome = digit == 2;
                    for &(other, result) in &seen {
                        let changed: usize = input ^ other;
                        if outcome != result && changed.is_power_of_two() {
                            witnesses |= changed;
                        }
                    }
                    seen.push((input, outcome));
                    let bits: Vec<_> = (0..width).map(|i| input & (1 << i) != 0).collect();
                    rows.push(json!({"conditions":bits,"outcome":outcome}));
                }
                let control = json!({"table":rows});
                let result = table(&control, width);
                if witnesses == count - 1 {
                    result.unwrap();
                } else {
                    assert_eq!(
                        result.unwrap_err().to_string(),
                        format!(
                            "no independent pair for condition {}",
                            witnesses.trailing_ones()
                        ),
                        "{control}"
                    );
                }
            }
        }
    }

    #[test]
    fn malformed_tables_stop_at_the_first_invalid_row() {
        for (width, input, reason) in [
            (1, json!({}), "decision table required"),
            (0, json!({"table":[]}), "empty source condition set"),
            (1, json!({"table":[{}]}), "table conditions required"),
            (
                1,
                json!({"table":[{"conditions":[true,false]}]}),
                "table width differs from source conditions",
            ),
            (
                1,
                json!({"table":[{"conditions":[0]}]}),
                "Boolean table condition required",
            ),
            (
                1,
                json!({"table":[{"conditions":[true],"outcome":1}]}),
                "Boolean outcome required",
            ),
        ] {
            assert_eq!(table(&input, width).unwrap_err().to_string(), reason);
        }
        for outcome in [true, false] {
            let rows = json!({"table":[
                {"conditions":[false],"outcome":false},
                {"conditions":[true],"outcome":true},
                {"conditions":[true],"outcome":outcome}
            ]});
            assert_eq!(
                table(&rows, 1).unwrap_err().to_string(),
                "duplicate table input"
            );
        }
    }

    #[test]
    fn arm_controls_require_exact_order_and_distinct_one_to_one_names() {
        let d = json!({"kind":"match","alternatives":["a","b"]});
        let c = json!({"arms":["a","b"],"mutations":["first","second"]});
        match_arms(&c, &d).unwrap();
        for (field, value, reason) in [
            ("arms", json!(null), "expected string array"),
            (
                "arms",
                json!(["b", "a"]),
                "arm labels must match all source alternatives in order",
            ),
            ("mutations", json!([1]), "expected string"),
            (
                "mutations",
                json!(["first", "first"]),
                "one distinct mutation required for each arm",
            ),
            (
                "mutations",
                json!(["first", "second", "first"]),
                "one distinct mutation required for each arm",
            ),
        ] {
            let mut altered = c.clone();
            altered[field] = value;
            assert_eq!(match_arms(&altered, &d).unwrap_err().to_string(), reason);
        }
        let mut altered = d.clone();
        altered["kind"] = json!("if");
        assert_eq!(
            match_arms(&c, &altered).unwrap_err().to_string(),
            "arm control requires a match"
        );
        altered = d.clone();
        altered["alternatives"] = json!(null);
        assert_eq!(
            match_arms(&c, &altered).unwrap_err().to_string(),
            "expected string array"
        );
        altered["alternatives"] = json!([]);
        assert_eq!(
            match_arms(&json!({"arms":[],"mutations":[]}), &altered)
                .unwrap_err()
                .to_string(),
            "arm labels must match all source alternatives in order"
        );
    }

    #[test]
    fn source_locations_bind_both_text_and_digest_to_the_exact_range() {
        let sources = BTreeMap::from([("x.rs".into(), b"abc".to_vec())]);
        let loc =
            json!({"file":"x.rs","start_byte":1,"end_byte":3,"source":"bc","sha256":hash(b"bc")});
        location(&loc, &sources).unwrap();
        for (field, value, reason) in [
            ("file", json!(null), "source location file required"),
            ("file", json!("y.rs"), "location outside inventoried source"),
            ("start_byte", json!(-1), "source start required"),
            ("end_byte", json!(null), "source end required"),
            ("end_byte", json!(0), "source range outside file"),
            ("end_byte", json!(4), "source range outside file"),
            ("source", json!("ab"), "source range text/hash mismatch"),
            (
                "sha256",
                json!(hash(b"ab")),
                "source range text/hash mismatch",
            ),
        ] {
            let mut altered = loc.clone();
            altered[field] = value;
            assert_eq!(
                location(&altered, &sources).unwrap_err().to_string(),
                reason
            );
        }
    }

    #[test]
    fn wide_byte_offsets_never_alias_valid_source_ranges() {
        let sources = BTreeMap::from([("x.rs".into(), b"abc".to_vec())]);
        let mut loc =
            json!({"file":"x.rs","start_byte":1,"end_byte":3,"source":"bc","sha256":hash(b"bc")});
        location(&loc, &sources).unwrap();
        for (field, low) in [("start_byte", 1u64), ("end_byte", 3)] {
            let wide = (1u64 << 32) + low;
            loc[field] = json!(wide);
            let error = location(&loc, &sources).unwrap_err();
            if usize::BITS == 32 {
                assert!(error.is::<std::num::TryFromIntError>());
            } else {
                assert_eq!(error.to_string(), "source range outside file");
            }
            eprintln!("{}-bit {field} {wide}: {error}", usize::BITS);
            loc[field] = json!(low);
        }
    }

    #[test]
    fn every_boolean_decision_checks_every_row() {
        let mut f = Fixture::new();
        let mut decision = f.report["decisions"][0].clone();
        let control = &mut f.manifest["controls"][0];
        // The first three rows already witness both conditions. The fourth
        // must still describe the expression.
        control["table"]
            .as_array_mut()
            .unwrap()
            .push(json!({"conditions":[true,true],"outcome":false}));
        for kind in [
            "if",
            "while",
            "match_guard",
            "short_circuit_and",
            "short_circuit_or",
        ] {
            decision["kind"] = json!(kind);
            let err = source_table(control, &decision).unwrap_err();
            assert!(err.to_string().contains("source outcome"), "{kind}");
        }
        decision["kind"] = json!("for_iteration");
        source_table(control, &decision).unwrap();
        decision["kind"] = json!("if");
        decision["boolean_postfix"] = Value::Null;
        assert_eq!(
            source_table(control, &decision).unwrap_err().to_string(),
            "missing Boolean expression"
        );
        control["table"] = Value::Null;
        assert_eq!(
            source_table(control, &decision).unwrap_err().to_string(),
            "decision table required"
        );
    }

    #[test]
    fn malformed_boolean_expressions_have_no_truth_value() {
        for (formula, values, expected) in [
            ("x", vec![false], Some(false)),
            ("xx&", vec![true, false], Some(false)),
            ("xx|", vec![true, false], Some(true)),
            ("xx|x&", vec![true, false, false], Some(false)),
            ("", vec![], None),
            ("x", vec![], None),
            ("x", vec![true, false], None),
            ("xx", vec![true, false], None),
            ("x?", vec![true], None),
            ("&", vec![], None),
            ("x&", vec![true], None),
            ("|", vec![], None),
            ("x|", vec![true], None),
        ] {
            assert_eq!(evaluate(formula, values.into_iter()), expected, "{formula}");
        }
    }

    #[test]
    fn independent_pairs_must_also_agree_with_the_source() {
        let mut f = Fixture::new();
        f.review().unwrap();
        let and = json!([
            {"conditions":[true,true],"outcome":true},
            {"conditions":[false,true],"outcome":false},
            {"conditions":[true,false],"outcome":false}
        ]);
        f.manifest["controls"][0]["table"] = and.clone();
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("source outcome")
        );
        let mut f = Fixture::from_source(
            "fn check(a:bool,b:bool) { if a && b {} }\n#[test] fn pair() {}\n",
        );
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("source outcome")
        );
        f.manifest["controls"][0]["table"] = and;
        f.review().unwrap();
    }

    #[test]
    fn grouping_and_operand_order_change_the_expected_outcome() {
        for (expr, valid) in [
            ("a && (b || c)", true),
            ("a && b || c", false),
            ("(a || b) && c", false),
        ] {
            let mut f = Fixture::from_source(&format!(
                "fn check(a:bool,b:bool,c:bool) {{ if {expr} {{}} }}\n#[test] fn pair() {{}}\n"
            ));
            let rows: Vec<_> = (0..8)
                .map(|bits| {
                    let [a, b, c] = [1, 2, 4].map(|mask| bits & mask != 0);
                    json!({"conditions":[a,b,c],"outcome":a && (b || c)})
                })
                .collect();
            f.manifest["controls"][0]["table"] = json!(rows);
            let result = f.review();
            if valid {
                result.unwrap();
            } else {
                assert!(
                    result.unwrap_err().to_string().contains("source outcome"),
                    "{expr}"
                );
            }
        }
    }

    #[test]
    fn missing_independence_pair_and_inconsistent_table_reject() {
        let mut f = Fixture::new();
        f.manifest["controls"][0]["table"]
            .as_array_mut()
            .unwrap()
            .pop();
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("no independent pair")
        );
        let mut f = Fixture::new();
        f.manifest["controls"][0]["table"][1]["conditions"] = json!([false, false]);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("duplicate table input")
        );
    }
    #[test]
    fn target_kinds_and_names_select_only_the_intended_test_binary() {
        let tests = [json!({"file":"src/lib.rs","name":"pair"})];
        for (flag, kind, named, ok) in [
            ("--lib", "lib", true, true),
            ("--lib", "rlib", true, true),
            ("--lib", "proc-macro", true, true),
            ("--lib", "bin", true, false),
            ("--bin", "bin", true, true),
            ("--bin", "lib", true, false),
            ("--bin", "bin", false, false),
            ("--example", "example", true, true),
            ("--example", "bin", true, false),
            ("--example", "example", false, false),
            ("--bins", "bin", false, true),
            ("--bins", "example", false, false),
            ("--unknown", "bin", true, false),
        ] {
            let target = json!({"package":"sample","name":"worker","kinds":[kind]});
            let case = json!({"package":"sample","target":flag,"test":if named {"worker"} else {"peer"},"exact_test":"checks::pair"});
            assert_eq!(
                covers_test(&case, &target, &tests),
                ok,
                "{flag} {kind} {named}"
            );
        }
    }

    #[test]
    fn integration_guards_bind_package_path_name_and_opt_in_status() {
        let target = json!({"package":"sample","package_manifest":"app/Cargo.toml"});
        let case =
            json!({"package":"sample","target":"--test","test":"flow","exact_test":"checks::pair"});
        let t = json!({"file":"app/tests/flow.rs","name":"pair"});
        let check = |c: &Value, g: &Value, v: &Value| covers_test(c, g, std::slice::from_ref(v));
        assert!(check(&case, &target, &t));
        for (field, value) in [
            ("ignored", json!(true)),
            ("name", json!("other")),
            ("file", json!("tests/flow.rs")),
        ] {
            let mut wrong = t.clone();
            wrong[field] = value;
            assert!(!check(&case, &target, &wrong), "{field}");
        }
        let mut wrong = target.clone();
        wrong["package"] = json!("other");
        assert!(!check(&case, &wrong, &t));
        wrong = target.clone();
        wrong["package_manifest"] = Value::Null;
        assert!(!check(&case, &wrong, &t));
        wrong = case.clone();
        wrong["test"] = Value::Null;
        assert!(!check(&wrong, &target, &t));
    }

    #[test]
    fn invalid_control_lists_and_unmarked_functions_reject() {
        for (field, value, reason) in [
            ("mutations", json!([]), "mutation control required"),
            ("mutations", json!(null), "expected string array"),
            ("mutations", json!(["absent"]), "missing mutation"),
            ("tests", json!([]), "empty test reference set"),
            ("tests", json!(null), "test references required"),
            ("tests", json!([{}]), "test file required"),
            (
                "tests",
                json!([{"file":"untracked.rs","name":"pair"}]),
                "unpinned test source",
            ),
        ] {
            let mut f = Fixture::new();
            f.manifest["controls"][0][field] = value;
            let error = f.review().unwrap_err().to_string();
            assert!(
                error.contains(reason),
                "expected rejection containing {reason:?}, got {error:?}"
            );
        }
        let f = Fixture::from_source("fn check(a:bool,b:bool) { if a || b {} } fn pair() {}");
        assert!(f.review().unwrap_err().to_string().contains("#[test]"));
        let mut f = Fixture::new();
        let path = "xtask/tests/mutations.json";
        let mut registry: Value = serde_json::from_slice(&read(&f.root, path).unwrap()).unwrap();
        registry["cases"].as_array_mut().unwrap().push(json!({}));
        let bytes = serde_json::to_vec(&registry).unwrap();
        fs::write(f.root.join(path), &bytes).unwrap();
        f.manifest["reference_files"][path] = json!(hash(&bytes));
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("mutation name required")
        );
    }

    #[test]
    fn mutation_references_must_identify_the_reviewed_test_and_target() {
        let mut fixture = Fixture::new();
        fixture.catalog();
        let path = "xtask/tests/mutations.json";
        let original = json!({"name":"a","file":"lib.rs","package":"sample","target":"--lib","test":"pair","exact_test":"pair"});
        let mut check = |case: Value, duplicate: bool| {
            let mut registry = json!({"cases":[case,{"name":"b","file":"lib.rs","package":"sample","target":"--lib","test":"suite"}]});
            if duplicate {
                registry["cases"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"name":"a","file":"other.rs"}));
            }
            let bytes = serde_json::to_vec(&registry).unwrap();
            fs::write(fixture.root.join(path), &bytes).unwrap();
            fixture.manifest["reference_files"][path] = json!(hash(&bytes));
            fixture.review()
        };
        check(original.clone(), false).unwrap();
        assert!(check(original.clone(), true).is_err());
        for (field, value) in [
            ("file", "other.rs"),
            ("package", "another"),
            ("target", "--bin"),
            ("exact_test", "unrelated"),
            ("exact_test", "other::repair"),
        ] {
            let mut case = original.clone();
            case[field] = json!(value);
            assert!(check(case, false).is_err(), "{field}={value}");
        }
    }

    #[test]
    fn integration_guard_requires_the_name_and_target_in_the_same_reference() {
        let mut fixture = Fixture::new();
        fixture.catalog();
        let file = "tests/flow.rs";
        let source = "#[test] fn check_flow() {}";
        fs::create_dir(fixture.root.join("tests")).unwrap();
        fs::write(fixture.root.join(file), source).unwrap();
        fixture.manifest["reference_files"][file] = json!(hash(source.as_bytes()));
        fixture.manifest["controls"][0]["tests"]
            .as_array_mut()
            .unwrap()
            .push(json!({"file":file,"name":"check_flow"}));
        let path = "xtask/tests/mutations.json";
        for (target, exact, ok) in [
            ("flow", "check_flow", true),
            ("other", "check_flow", false),
            ("flow", "pair", false),
        ] {
            let bytes=serde_json::to_vec(&json!({"cases":[
                {"name":"a","file":"lib.rs","package":"sample","target":"--test","test":target,"exact_test":exact},
                {"name":"b","file":"lib.rs","package":"sample","target":"--lib","test":"suite"}
            ]})).unwrap();
            fs::write(fixture.root.join(path), &bytes).unwrap();
            fixture.manifest["reference_files"][path] = json!(hash(&bytes));
            assert_eq!(fixture.review().is_ok(), ok, "{target} / {exact}");
        }
    }

    #[test]
    fn ignored_tests_require_explicit_metadata_and_an_active_witness() {
        let f = Fixture::from_source(
            "fn check(a:bool,b:bool) { if a || b {} }\n#[test] #[ignore] fn pair() {}\n",
        );
        assert!(f.review().unwrap_err().to_string().contains("#[test]"));
    }

    #[test]
    fn opt_in_and_nested_tests_cannot_replace_a_regular_test() {
        let mut f = Fixture::from_source(
            "fn check(a:bool,b:bool) { if a || b {} } #[test] #[ignore] fn pair() {} #[test] fn regular() {}",
        );
        f.catalog();
        f.manifest["controls"][0]["tests"][0]["ignored"] = json!(true);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("mutation target or test mismatch")
        );
        f.manifest["controls"][0]["tests"]
            .as_array_mut()
            .unwrap()
            .push(json!({"file":"lib.rs","name":"regular"}));
        f.review().unwrap();
        f.manifest["controls"][0]["tests"][1]["ignored"] = json!(true);
        assert!(f.review().unwrap_err().to_string().contains("#[test]"));
        let nested =
            Fixture::from_source("fn check(a:bool,b:bool) { if a || b {} #[test] fn pair() {} }");
        assert!(nested.review().unwrap_err().to_string().contains("#[test]"));
    }

    #[test]
    fn missing_test_or_mutation_cannot_be_a_control() {
        let mut f = Fixture::new();
        f.manifest["controls"][0]["tests"][0]["name"] = json!("absent");
        assert!(f.review().unwrap_err().to_string().contains("#[test]"));
        let mut f = Fixture::new();
        f.manifest["controls"][0]["mutations"] = json!(["absent"]);
        assert!(f.review().unwrap_err().to_string().contains("mutation"));
    }
    #[test]
    fn cached_test_names_are_scoped_to_the_pinned_file_and_current_review() {
        let mut f = Fixture::new();
        let path = "integration.rs";
        let source = "#[test] fn separate() {}";
        fs::write(f.root.join(path), source).unwrap();
        f.manifest["reference_files"][path] = json!(hash(source.as_bytes()));
        let tests = &mut f.manifest["controls"][0]["tests"];
        tests
            .as_array_mut()
            .unwrap()
            .push(json!({"file":path,"name":"separate"}));
        tests
            .as_array_mut()
            .unwrap()
            .push(json!({"file":path,"name":"pair"}));
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("missing/ambiguous #[test]")
        );

        let source = "#[test] fn separate() {} mod nested { #[test] fn pair() {} }";
        fs::write(f.root.join(path), source).unwrap();
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("stale file pin")
        );
        f.manifest["reference_files"][path] = json!(hash(source.as_bytes()));
        f.review().unwrap();

        let source = format!("{source} #[test] fn pair() {{}}");
        fs::write(f.root.join(path), &source).unwrap();
        f.manifest["reference_files"][path] = json!(hash(source.as_bytes()));
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("missing/ambiguous #[test]")
        );
    }

    #[test]
    fn changed_record_identity_ranges_and_denominators_reject() {
        let mut f = Fixture::new();
        let d = f.report["decisions"][0].clone();
        f.report["decisions"].as_array_mut().unwrap().push(d);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("duplicate decision ID")
        );
        let mut f = Fixture::new();
        f.report["decisions"][0]["location"]["start_byte"] = json!(9999);
        assert!(f.review().unwrap_err().to_string().contains("source range"));
        let mut f = Fixture::new();
        f.report["decisions"].as_array_mut().unwrap().pop();
        assert!(f.review().unwrap_err().to_string().contains("denominator"));
    }
    #[test]
    fn renamed_decisions_and_unknown_schemas_reject() {
        let mut f = Fixture::new();
        f.manifest["controls"][0]["selector"]["owner"] = json!("other");
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("missing decision")
        );
        let mut f = Fixture::new();
        f.manifest["schema_version"] = json!(3);
        assert!(
            f.review()
                .unwrap_err()
                .to_string()
                .contains("unknown review schema")
        );
    }
}

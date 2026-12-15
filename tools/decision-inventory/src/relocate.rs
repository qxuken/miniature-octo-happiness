//! Propose byte offsets only. No evidence, test or file pins are transferred.
use super::*;
use std::collections::BTreeMap;

fn group(report: &Value) -> Result<BTreeMap<String, Vec<&Value>>> {
    let mut groups = BTreeMap::<String, Vec<&Value>>::new();
    if report["include_tests"] != false || report["failures"] != json!([]) {
        return Err("a complete production inventory is required".into());
    }
    for row in report["decisions"].as_array().ok_or("decisions required")? {
        let conditions = row["conditions"]
            .as_array()
            .ok_or("conditions required")?
            .iter()
            .map(|c| c["source"].as_str().ok_or("condition source required"))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let key = json!([
            row["target"],
            row["location"]["file"],
            row["owner"],
            row["kind"],
            conditions
        ]);
        groups.entry(key.to_string()).or_default().push(row);
    }
    Ok(groups)
}

pub(super) fn propose(old: &Value, current: &Value, manifest: &Value) -> Result<Value> {
    if old["files"] != manifest["source_files"]
        || old["targets"] != manifest["targets"]
        || old["cargo_scope"] != manifest["cargo_scope"]
        || !old["files"].is_object()
    {
        return Err("baseline inventory must match the reviewed manifest".into());
    }
    // An added integration test changes the excluded target catalog. It
    // cannot change the identity of any production target.
    let mut before_scope = old["cargo_scope"].clone();
    let mut after_scope = current["cargo_scope"].clone();
    for scope in [&mut before_scope, &mut after_scope] {
        if let Some(entries) = scope.as_object_mut() {
            entries.remove("excluded_targets");
        }
    }
    let same_targets = old["targets"] == current["targets"] && before_scope == after_scope;
    let before = group(old)?;
    let after = group(current)?;
    let mut offsets = Vec::new();
    let mut manual = Vec::new();
    for control in manifest["controls"].as_array().ok_or("controls required")? {
        let name = control["name"].as_str().ok_or("control name required")?;
        let s = &control["selector"];
        let key = json!([
            s["target"],
            s["file"],
            s["owner"],
            s["kind"],
            s["conditions"]
        ])
        .to_string();
        let rows = before.get(&key).ok_or("baseline selector missing")?;
        let pinned = s["start_byte"].as_u64();
        if rows
            .iter()
            .filter(|r| pinned.is_none() || r["location"]["start_byte"].as_u64() == pinned)
            .count()
            != 1
        {
            return Err(format!("invalid baseline selector {name}").into());
        }
        let file = s["file"].as_str().ok_or("missing selector file")?;
        let candidates = after.get(&key).map_or(&[][..], Vec::as_slice);
        if same_targets && old["files"][file] == current["files"][file] && rows == candidates {
            continue;
        }
        let ([a], [b]) = (rows.as_slice(), candidates) else {
            manual.push(name);
            continue;
        };
        // The keyword alone can be just "?" or "if". Require the complete
        // predicate, configuration, alternative set and expression structure.
        if ["cfg", "alternatives", "boolean_postfix"]
            .iter()
            .any(|&k| a[k] != b[k])
            || a["location"]["sha256"] != b["location"]["sha256"]
            || !same_targets
        {
            manual.push(name);
            continue;
        }
        if let Some(from) = pinned {
            let to = b["location"]["start_byte"]
                .as_u64()
                .ok_or("missing source offset")?;
            if from != to {
                offsets.push(json!({"name":name,"file":file,"from":from,"to":to}));
            }
        }
    }
    Ok(
        json!({"baseline":old["source_set_sha256"],"current":current["source_set_sha256"],
              "offsets":offsets,"manual":manual}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves_only_unique_unchanged_selectors() {
        let row = json!({"target":"t","owner":"f","kind":"if","conditions":[{"source":"ok"}],
            "location":{"file":"x","start_byte":1,"sha256":"keyword"},"cfg":[],"alternatives":[],"boolean_postfix":"x"});
        let old =
            json!({"files":{"x":"old"},"include_tests":false,"failures":[],"decisions":[row]});
        let m = json!({"source_files":old["files"],"controls":[{"name":"A","selector":{
            "file":"x","target":"t","owner":"f","kind":"if","conditions":["ok"],"start_byte":1}}]});
        let mut new = old.clone();
        new["files"]["x"] = json!("new");
        new["decisions"][0]["location"]["start_byte"] = json!(12);
        assert_eq!(propose(&old, &new, &m).unwrap()["offsets"][0]["to"], 12);
        let mut changed_target = new.clone();
        changed_target["targets"] = json!(["different"]);
        assert_eq!(
            propose(&old, &changed_target, &m).unwrap()["manual"],
            json!(["A"])
        );
        for (key, value) in [
            ("owner", json!("other")),
            ("target", json!("other")),
            ("cfg", json!(["unix"])),
            ("boolean_postfix", json!("x !")),
            ("conditions", json!([{"source":"other"}])),
        ] {
            let mut changed = new.clone();
            changed["decisions"][0][key] = value;
            assert_eq!(propose(&old, &changed, &m).unwrap()["manual"], json!(["A"]));
        }
        new["decisions"].as_array_mut().unwrap().push(row);
        assert_eq!(propose(&old, &new, &m).unwrap()["manual"], json!(["A"]));
        assert!(propose(&new, &old, &m).is_err());
    }
}

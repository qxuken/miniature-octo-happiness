#[cfg(test)]
mod tests_local {
    use super::*;

    // Keep two controls with different ownership but identical expression
    // text. Both offsets must move independently, in control order.
    fn sample() -> (Value, Value, Value) {
        let mut old = json!({
            "include_tests":false, "failures":[], "files":{"src.rs":"before"},
            "source_set_sha256":"base", "targets":["lib"],
            "cargo_scope":{"members":["app"],"excluded_targets":[]}, "decisions":[]
        });
        let mut pins = json!({
            "source_files":old["files"], "targets":old["targets"],
            "cargo_scope":old["cargo_scope"], "controls":[]
        });
        for (owner, start) in [("left", 3), ("right", 9)] {
            old["decisions"].as_array_mut().unwrap().push(json!({
                "target":"lib", "owner":owner, "kind":"if", "conditions":[{"source":"ok"}],
                "location":{"file":"src.rs","start_byte":start,"sha256":"if"},
                "alternatives":["yes","no"],"cfg":[],"boolean_postfix":"x"
            }));
            pins["controls"].as_array_mut().unwrap().push(json!({
                "name":owner,"selector":{"file":"src.rs","owner":owner,"kind":"if",
                    "target":"lib","conditions":["ok"],"start_byte":start}
            }));
        }
        let mut current = old.clone();
        current["source_set_sha256"] = json!("now");
        current["files"]["src.rs"] = json!("after");
        current["cargo_scope"]["excluded_targets"] = json!(["integration"]);
        current["decisions"][0]["location"]["start_byte"] = json!(13);
        current["decisions"][1]["location"]["start_byte"] = json!(19);
        (old, current, pins)
    }

    #[test]
    fn two_offsets_require_matching_production_context_and_exact_start() {
        let (old, mut current, mut pins) = sample();
        let left = json!({"name":"left","file":"src.rs","from":3,"to":13});
        let right = json!({"name":"right","file":"src.rs","from":9,"to":19});
        let expected = |offsets: Value, manual: Value| {
            json!({
                "baseline":"base","current":"now","offsets":offsets,"manual":manual
            })
        };
        for (key, val) in [
            ("targets", json!(["bin"])),
            ("cargo_scope", json!({"members":["changed"]})),
        ] {
            let mut next = current.clone();
            next[key] = val;
            assert_eq!(
                propose(&old, &next, &pins).ok(),
                Some(expected(json!([]), json!(["left", "right"])))
            );
        }
        for (key, val) in [
            ("cfg", json!(["unix"])),
            ("alternatives", json!(["no", "yes"])),
            ("boolean_postfix", json!("xx|")),
        ] {
            let mut next = current.clone();
            next["decisions"][1][key] = val;
            assert_eq!(
                propose(&old, &next, &pins).ok(),
                Some(expected(json!([left]), json!(["right"])))
            );
        }
        let mut changed = current.clone();
        changed["decisions"][0]["location"]["sha256"] = json!("different");
        assert_eq!(
            propose(&old, &changed, &pins).ok(),
            Some(expected(json!([right]), json!(["left"])))
        );
        // Neither equal file pins nor absent file changes alone imply equal rows.
        current["files"] = old["files"].clone();
        assert_eq!(
            propose(&old, &current, &pins).ok(),
            Some(expected(json!([left, right]), json!([])))
        );
        current["decisions"][1] = old["decisions"][1].clone();
        assert_eq!(
            propose(&old, &current, &pins).ok(),
            Some(expected(json!([left]), json!([])))
        );
        current["files"]["src.rs"] = json!("after");
        pins["controls"][0]["selector"]
            .as_object_mut()
            .unwrap()
            .remove("start_byte");
        assert_eq!(
            propose(&old, &current, &pins).ok(),
            Some(expected(json!([]), json!([])))
        );
    }

    #[test]
    fn malformed_baselines_and_ambiguous_candidates_cannot_propose_moves() {
        let (old, current, pins) = sample();
        for key in ["targets", "cargo_scope", "source_files"] {
            let mut stale = pins.clone();
            stale[key] = Value::Null;
            assert_eq!(
                propose(&old, &current, &stale)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("baseline inventory must match the reviewed manifest")
            );
        }
        let mut incomplete = old.clone();
        let mut missing = pins.clone();
        incomplete["files"] = Value::Null;
        missing["source_files"] = Value::Null;
        assert!(propose(&incomplete, &current, &missing).is_err());
        for (key, val) in [
            ("include_tests", json!(true)),
            ("failures", json!(["parse"])),
        ] {
            let mut bad = current.clone();
            bad[key] = val;
            assert_eq!(
                propose(&old, &bad, &pins)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some("a complete production inventory is required")
            );
        }
        let mut repeated = old.clone();
        let mut duplicate = old["decisions"][0].clone();
        duplicate["location"]["start_byte"] = json!(42);
        repeated["decisions"]
            .as_array_mut()
            .unwrap()
            .push(duplicate);
        assert_eq!(
            propose(&repeated, &current, &pins).unwrap()["manual"],
            json!(["left"])
        );
        let mut unpinned = pins.clone();
        unpinned["controls"][0]["selector"]["start_byte"] = Value::Null;
        assert_eq!(
            propose(&repeated, &current, &unpinned)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("invalid baseline selector left")
        );
        assert!(
            propose(&repeated, &repeated, &pins).unwrap()["manual"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
}

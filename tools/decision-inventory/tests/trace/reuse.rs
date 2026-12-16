//! Group open decisions by shared fixture setup without pooling observations.
//! A thread name is only a lead until a supervised replay verifies the test.
use super::{event, observations};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Reuse<'a> {
    // Qualify names by Cargo target. Two targets may share a test module.
    leads: BTreeMap<(&'a str, &'a str), BTreeSet<(&'a str, String)>>,
    gaps: BTreeMap<(&'a str, String), &'static str>,
    count: usize,
}

fn names<'a>(run: &'a Value, id: &str, code: u32) -> BTreeSet<&'a str> {
    let key = code.to_string();
    let names = run["witnesses"][id][&key].as_array().unwrap();
    assert!(names.contains(&run["rows"][id][&key]));
    names
        .iter()
        .map(|v| v.as_str().unwrap())
        .filter(|s| s.contains("::"))
        .collect()
}

impl<'a> Reuse<'a> {
    pub(super) fn add(&mut self, d: &'a Value, runs: &'a [Value; 2]) {
        let id = d["id"].as_str().unwrap();
        let target = d["target"].as_str().unwrap();
        let [debug, release] = runs.each_ref().map(|r| observations(r, id));
        if debug.is_empty() && release.is_empty() {
            self.count += 1;
            self.gaps.insert((id, String::new()), "unseen");
        }
        for &code in debug.union(&release) {
            self.count += 1;
            let key = (id, event(d, code));
            let reason = if !release.contains(&code) {
                "debug-only"
            } else if !debug.contains(&code) {
                "release-only"
            } else {
                let [a, b] = runs.each_ref().map(|r| names(r, id, code));
                if !a.is_disjoint(&b) {
                    for &test in a.intersection(&b) {
                        self.leads
                            .entry((target, test))
                            .or_default()
                            .insert(key.clone());
                    }
                    continue;
                }
                "no-common-test"
            };
            self.gaps.insert(key, reason);
        }
    }

    // Greedily take the largest remaining set, breaking ties lexically.
    // A row belongs to one batch even when many tests reached that event.
    pub(super) fn report(mut self) -> String {
        let mut out = String::from("batch\ttest\tid\tevent\n");
        let mut batch = 0;
        while let Some((&key, _)) = self
            .leads
            .iter()
            .min_by_key(|(_, rows)| std::cmp::Reverse(rows.len()))
        {
            batch += 1;
            let selected = self.leads.remove(&key).unwrap();
            for (id, code) in &selected {
                out.push_str(&format!("{batch}\t{}\t{id}\t{code}\n", key.1));
            }
            self.leads.retain(|_, rows| {
                rows.retain(|row| !selected.contains(row));
                !rows.is_empty()
            });
        }
        for ((id, code), reason) in self.gaps {
            out.push_str(&format!("{reason}\t\t{id}\t{code}\n"));
        }
        assert_eq!(out.lines().count(), self.count + 1);
        out
    }
}

#[test]
fn exact_common_events_only_and_stable_ties_within_each_target() {
    use serde_json::json;
    let a = json!({"id":"a","kind":"if","target":"A","conditions":[{}]});
    let b = json!({"id":"b","kind":"if","target":"B","conditions":[{}]});
    let c = json!({"id":"c","kind":"if","target":"A","conditions":[{}]});
    let runs = ["debug", "release"].map(|mode| {
        json!({
            "rows":{"a":{"0":"t::x","1":"t::z"},"b":{"0":"t::x","1":"main"}},
            "witnesses":{"a":{"0":["t::x","t::y","t::z"],"1":["t::z","t::y"]},
              "b":{"0":["t::x","t::y"],"1":["main",format!("t::{mode}")]}}
        })
    });
    let mut plan = Reuse::default();
    for d in [&b, &a, &c] {
        plan.add(d, &runs);
    }
    assert_eq!(
        plan.report(),
        "batch\ttest\tid\tevent\n1\tt::y\ta\t0\n1\tt::y\ta\t1\n2\tt::x\tb\t0\nno-common-test\t\tb\t1\nunseen\t\tc\t\n"
    );
}

#[test]
fn opposite_profiles_are_not_a_shared_witness() {
    use serde_json::json;
    let a = json!({"id":"a","kind":"if","target":"A","conditions":[{}]});
    let runs = ["0", "1"].map(|code| {
        json!({
            "rows":{"a":{(code):"t::x"}},"witnesses":{"a":{(code):["t::x"]}}
        })
    });
    let mut plan = Reuse::default();
    plan.add(&a, &runs);
    assert_eq!(
        plan.report(),
        "batch\ttest\tid\tevent\ndebug-only\t\ta\t0\nrelease-only\t\ta\t1\n"
    );
}

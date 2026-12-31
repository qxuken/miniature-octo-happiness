//! Cross-check the short replay against the exploration which supplied its
//! candidates. Discovery may try other tests first. A pin may not substitute
//! one of those tests when the reviewed test no longer catches the change.
use super::super::scope::{host, scope};
// Receipts are portable even where the subprocess runner isn't built.
#[cfg(unix)]
use super::super::tier_a::{flow_binding, loop_binding};
#[cfg(not(unix))]
#[path = "flow_binding.rs"]
mod flow_binding;
#[cfg(not(unix))]
#[path = "loop_binding.rs"]
mod loop_binding;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

type Pins = BTreeMap<(String, String), String>;

fn pins(records: &[Value], ledger: &str) -> Pins {
    let mut expected = Pins::new();
    for record in records {
        for h in record["historical_rows"].as_array().unwrap() {
            if h["reference"] != ledger {
                continue;
            }
            assert_eq!(h["status"], "E");
            let id = record["id"].as_str().unwrap();
            let cell = h["row"]
                .as_str()
                .unwrap()
                .strip_suffix(" |")
                .unwrap()
                .rsplit_once(" | ")
                .unwrap()
                .1;
            for field in cell.split(", ") {
                let (op, name) = field.split_once('=').unwrap();
                assert!(
                    expected
                        .insert((id.into(), op.into()), name.into())
                        .is_none()
                );
            }
        }
    }
    assert!(!expected.is_empty());
    expected
}

fn key(row: &Value) -> (String, String) {
    let op = match row["binding"].as_str() {
        Some(binding) => binding.into(),
        None => format!(
            "{}/{}",
            row["change"].as_str().unwrap(),
            row["slot"].as_u64().unwrap()
        ),
    };
    (row["id"].as_str().unwrap().into(), op)
}

fn completed(op: &str, name: &str, row: &Value) -> bool {
    let pass = json!(["survived", true]);
    let fail = json!(["assertion", true]);
    let trials = if let Some(n) = loop_binding::survivors(op) {
        if !loop_binding::matches_exit(row["id"].as_str().unwrap_or_default(), op, name) {
            return false;
        }
        let mut trials = vec![pass.clone(); 4];
        trials.extend([fail.clone(), fail.clone()]);
        if op.starts_with("ordered-") {
            trials.push(fail.clone());
        }
        trials.extend(std::iter::repeat_n(pass, n));
        trials.push(fail);
        Value::Array(trials)
    } else if flow_binding::valid(op) {
        json!([pass, pass, fail, fail])
    } else {
        return false;
    };

    row["test"] == name && row["outcomes"] == trials
}

// The two negative propagation controls and the loop omissions must be
// activated assertions. Later omissions also need all prior survivors.
fn agrees(expected: &Pins, full: &[Value], short: &[Value]) -> bool {
    let index = full
        .iter()
        .map(|row| (key(row), row))
        .collect::<BTreeMap<_, _>>();
    if index.len() != full.len() {
        return false;
    }
    let mut pending = expected.clone();
    for row in short {
        let k = key(row);
        let (Some(name), Some(&explored)) = (pending.remove(&k), index.get(&k)) else {
            return false;
        };
        if k.1.contains('/') {
            let hit = json!([name, "assertion"]);
            if row["trials"] != json!([hit])
                || explored["trials"].as_array().and_then(|a| a.last()) != Some(&hit)
            {
                return false;
            }
        } else if row != explored || !completed(&k.1, &name, row) {
            return false;
        }
    }
    pending.is_empty()
}

#[test]
fn replay_requires_exactly_one_detection_per_pin() {
    let pin = Pins::from([(("site".into(), "redirect/0".into()), "t::a".into())]);
    let full = [
        json!({"id":"site","change":"redirect","slot":0,"trials":[["t::b","survived"],["t::a","assertion"]]}),
    ];
    let short = [json!({"id":"site","change":"redirect","slot":0,"trials":[["t::a","assertion"]]})];
    assert!(agrees(&pin, &full, &short));
    assert!(!agrees(&pin, &full, &[]));
    assert!(!agrees(&pin, &[], &short));
    assert!(!agrees(&pin, &full, &full));
    assert!(!agrees(&pin, &full, &[short[0].clone(), short[0].clone()]));
    for bad in [json!(["t::a", "survived"]), json!(["t::b", "assertion"])] {
        let mut wrong = short.clone();
        wrong[0]["trials"][0] = bad;
        assert!(!agrees(&pin, &full, &wrong));
        assert!(!agrees(&pin, &wrong, &short));
    }
}

#[test]
fn matching_reports_cannot_hide_missing_activation() {
    let pin = Pins::from([(("site".into(), "propagate".into()), "t::a".into())]);
    let mut rows = [json!({"id":"site","binding":"propagate","test":"t::a",
        "outcomes":[["survived",true],["survived",true],["assertion",true],["assertion",true]]})];
    assert!(agrees(&pin, &rows, &rows));
    rows[0]["outcomes"][3][1] = json!(false);
    assert!(!agrees(&pin, &rows, &rows));
}

// Extend the natural fixture plan with the primary contract that was actually
// attempted. Omit-first and reject-only trials cannot discharge the stronger
// loop or propagation obligation. Never turn a diagnostic into a credit.
fn contract(kind: &str) -> &'static str {
    match kind {
        "for_iteration" => "loops",
        "try_propagation" => "propagation",
        _ => "results",
    }
}

fn gap_state(
    kind: &str,
    observed: &std::collections::BTreeSet<u32>,
    attempts: &[&Value],
) -> String {
    if attempts.is_empty() {
        return match kind {
            _ if observed.is_empty() => "unseen",
            "for_iteration" if !observed.contains(&5) => "need-multiple-exhaustion",
            "try_propagation" if !observed.contains(&1) => "need-success",
            _ => "no-primary-trial",
        }
        .to_owned();
    }
    if contract(kind) == "results" {
        return "inspect-operands".into();
    }
    let [row] = attempts else {
        panic!("multiple primary rows")
    };
    let outcomes = row["outcomes"].as_array().unwrap();
    assert!(!outcomes.is_empty());
    for (n, trial) in outcomes.iter().enumerate() {
        if !trial[1].as_bool().unwrap() {
            return format!("trial-{}-{}", n + 1, trial[0].as_str().unwrap());
        }
    }
    "inspect-profiles".into()
}

fn gap_rows(out: &mut String, review: &Value, obs: &Value, full: &str, rows: &[Value]) {
    use std::fmt::Write;
    let mut by_id = BTreeMap::<_, Vec<_>>::new();
    for row in rows {
        by_id
            .entry(row["id"].as_str().unwrap())
            .or_default()
            .push(row);
    }
    let profile = obs["profile"].as_str().unwrap();
    for record in review["records"].as_array().unwrap() {
        if record["tooling_tier"] != "A" || record["disposition"] != "G" {
            continue;
        }
        let id = record["id"].as_str().unwrap();
        let kind = id.rsplit_once(':').unwrap().1;
        if contract(kind) != full {
            continue;
        }
        let listed = review["historical_targets"]
            .as_array()
            .unwrap()
            .contains(&record["target"]);
        let attempts = by_id.remove(id).unwrap_or_default();
        let state = gap_state(kind, &super::observations(obs, id), &attempts);
        let mut details = Vec::new();
        for row in attempts {
            if full == "results" {
                let last = row["trials"].as_array().unwrap().last().unwrap();
                details.push(json!([row["change"], row["slot"], last[0], last[1]]));
            } else {
                details.push(json!([
                    row["binding"],
                    row["test"],
                    row["outcomes"].as_array().unwrap().len()
                ]));
            }
        }
        details.sort_by_cached_key(Value::to_string);
        assert!(!id.contains(['\t', '\n', '\r']));
        writeln!(
            out,
            "{id}\t{profile}\t{listed}\t{state}\t{}",
            Value::Array(details)
        )
        .unwrap();
    }
}

#[test]
fn open_trials_keep_profiles_and_scope_separate() {
    let id = "t:one:for_iteration";
    let review = json!({"historical_targets":[],"records":[
        {"id":id,"target":"t","tooling_tier":"A","disposition":"G"},
        {"id":"other:if","target":"t","tooling_tier":"A","disposition":"G"},
        {"id":"done:for_iteration","target":"t","tooling_tier":"A","disposition":"historical_scoped_disposition"}
    ]});
    let mut output = String::new();
    let mut obs = json!({"profile":"debug","rows":{(id):{"5":"a"}}});
    let trials = json!({"id":id,"test":"a","binding":"prefix-0","outcomes":[["survived",true],["inactive",false]]});
    gap_rows(&mut output, &review, &obs, "loops", &[trials]);
    obs["profile"] = json!("release");
    obs["rows"][id] = json!({"2":"b"});
    gap_rows(&mut output, &review, &obs, "loops", &[]);
    assert_eq!(
        output,
        format!(
            "{id}\tdebug\tfalse\ttrial-2-inactive\t[[\"prefix-0\",\"a\",2]]\n{id}\trelease\tfalse\tneed-multiple-exhaustion\t[]\n"
        )
    );
    assert_eq!(
        gap_state("try_propagation", &[0].into(), &[]),
        "need-success"
    );
}

#[test]
#[ignore = "requires the three full comparisons and reviewed replays in both profiles"]
fn check_replays() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let read = |file: &str| -> Value {
        serde_json::from_slice(&fs::read(root.join(file)).unwrap()).unwrap()
    };
    let mut review = read("review/review.json");
    review["records"]
        .as_array_mut()
        .unwrap()
        .retain(|r| scope().includes(r));
    let dir = scope().directory();
    let mut gaps = String::from("id\tprofile\thistorical_target\tstate\ttrials\n");
    let probe = super::super::fingerprint();
    let runner = runner_digest();
    for mode in ["debug", "release"] {
        let obs = read(&format!("observed/{mode}/observations.json"));
        assert_eq!(obs["profile"], mode);
        assert_eq!(obs["host"], host());
        assert_eq!(obs["probe"], probe);
        assert_eq!(obs["source"], review["source_set_sha256"]);
        let hash = format!("{:x}", Sha256::digest(serde_json::to_vec(&obs).unwrap()));
        for (ledger, full, short) in [
            ("observed-tier-a", "results", "reviewed"),
            ("loops", "loops", "loops-reviewed"),
            ("propagation", "propagation", "propagation-reviewed"),
        ] {
            let expected = pins(
                review["records"].as_array().unwrap(),
                &format!("docs/decisions/tooling-{ledger}.md"),
            );
            let [a, b] = [full, short].map(|name| {
                let report = read(&format!("{dir}/{mode}/{name}.json"));
                scope().verify(&report);
                for field in ["profile", "probe", "source"] {
                    assert_eq!(report[field], obs[field]);
                }
                assert_eq!(report["observations"], hash);
                assert_eq!(report["runner"], runner);
                report
            });
            assert!(
                agrees(
                    &expected,
                    a["cases"].as_array().unwrap(),
                    b["cases"].as_array().unwrap()
                ),
                "{mode} {ledger}"
            );
            gap_rows(
                &mut gaps,
                &review,
                &obs,
                full,
                a["cases"].as_array().unwrap(),
            );
            println!(
                "{mode} {ledger} matched {} reviewed controls",
                expected.len()
            );
        }
    }
    let open = review["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["tooling_tier"] == "A" && r["disposition"] == "G")
        .count();
    assert_eq!(gaps.lines().count(), 1 + open * 2);
    fs::write(root.join(dir).join("gap-trials.tsv"), gaps).unwrap();
}

#[cfg(unix)]
#[test]
fn receipt_inputs_match_the_compiled_campaign_runner() {
    assert_eq!(runner_digest(), super::super::tier_a::runner_hash());
}

fn runner_digest() -> String {
    // Independently pin the runner inputs so two equally stale reports fail.
    let mut runner = Sha256::new();
    for name in [
        "tier_a",
        "switches",
        "propagation",
        "flow_probe",
        "flow_binding",
        "loop_probe",
        "loops",
        "loop_binding",
        "diagnostics",
        "arm_value",
        "probe_guards",
        "allocator_inputs",
        "changed",
        "incremental",
        "supervisor_clock",
        "costs",
        "redirect",
    ] {
        runner.update(
            fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/trace/{name}.rs")))
                .unwrap(),
        );
    }
    format!("{:x}", runner.finalize())
}

#[path = "queue.rs"]
mod queue;

#[test]
fn calls_need_every_activated_survivor_and_the_same_invocations() {
    let pin = Pins::from([(("site".into(), "calls-0-2-4".into()), "t::a".into())]);
    let rows = [json!({"id":"site","binding":"calls-0-2-4","test":"t::a",
        "outcomes":[["survived",true],["survived",true],["survived",true],["survived",true],
        ["assertion",true],["assertion",true],["survived",true],["survived",true],["assertion",true]]})];
    assert!(agrees(&pin, &rows, &rows));
    let mut other = rows.clone();
    other[0]["binding"] = json!("calls-0-2-5");
    assert!(!agrees(&pin, &rows, &other));
    for i in 6..=8 {
        let mut incomplete = rows.clone();
        incomplete[0]["outcomes"][i][1] = json!(false);
        assert!(!agrees(&pin, &incomplete, &incomplete));
        incomplete[0]["outcomes"].as_array_mut().unwrap().remove(i);
        assert!(!agrees(&pin, &incomplete, &incomplete));
    }
}

#[test]
fn ordered_rejection_requires_both_first_omissions_and_a_second_omission() {
    let op = format!("ordered-0-{}", "f".repeat(64));
    let mut row = json!({"binding":op,"test":"x","outcomes":[
        ["survived",true],["survived",true],["survived",true],["survived",true],
        ["assertion",true],["assertion",true],["assertion",true],["assertion",true]]});
    assert!(completed(&op, "x", &row));
    assert!(!completed("prefix-0", "x", &row));
    for i in 4..8 {
        row["outcomes"][i][0] = json!("survived");
        assert!(!completed(&op, "x", &row));
        row["outcomes"][i][0] = json!("assertion");
    }
    row["outcomes"].as_array_mut().unwrap().pop();
    assert!(!completed(&op, "x", &row));
}

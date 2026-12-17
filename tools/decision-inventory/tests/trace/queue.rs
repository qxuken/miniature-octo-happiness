//! Join discovery with both sets of natural inputs. A candidate is a
//! suggestion for review. Only the ledger and replay can close a site.
use super::super::{Model, observations};
use super::*;

fn witnessed(obs: &Value, id: &str, binding: &str) -> bool {
    let Some(by_code) = obs["witnesses"][id].as_object() else {
        return false;
    };
    binding.split(", ").all(|field| {
        let Some((op, test)) = field.split_once('=') else {
            return false;
        };
        let code = match contract(id.rsplit_once(':').unwrap().1) {
            "loops" => Some("5"),
            "propagation" => Some("1"),
            _ => op.strip_prefix("redirect/"),
        };
        by_code.iter().any(|(k, names)| {
            code.is_none_or(|n| n == k) && names.as_array().unwrap().iter().any(|n| n == test)
        })
    })
}

// A comparison file may be left from another run. Require every
// proposed operator to have a unique detecting trial on this input.
fn detected(d: &Value, binding: &str, trials: &[Value]) -> bool {
    let width = match d["kind"].as_str().unwrap() {
        "match" => d["alternatives"].as_array().unwrap().len(),
        "short_circuit_and" | "short_circuit_or" | "if" | "match_guard" => {
            d["conditions"].as_array().unwrap().len()
        }
        _ => 1,
    };
    width > 0
        && binding.split(", ").count() == width
        && binding.split(", ").enumerate().all(|(slot, field)| {
            let Some((op, test)) = field.split_once('=') else {
                return false;
            };
            let mut hits = trials.iter().filter(|r| key(r).1 == op);
            let Some(row) = hits.next() else { return false };
            if hits.next().is_some() {
                return false;
            }
            if op.contains('/') {
                row["slot"] == slot
                    && row["trials"].as_array().and_then(|a| a.last())
                        == Some(&json!([test, "assertion"]))
            } else {
                completed(op, test, row)
            }
        })
}

#[test]
fn missing_slots_changed_tests_and_stale_outcomes_block_review() {
    let d = json!({"kind":"match","alternatives":["A","B"]});
    let binding = "redirect/0=t::a, redirect/1=t::b";
    let mut rows = [
        json!({"id":"id","change":"redirect","slot":0,"trials":[["t::a","assertion"]]}),
        json!({"id":"id","change":"redirect","slot":1,"trials":[["t::b","assertion"]]}),
    ];
    assert!(detected(&d, binding, &rows));
    assert!(!detected(&d, binding, &rows[..1]));
    assert!(!detected(&d, "redirect/0=t::a", &rows));
    assert!(!detected(&d, &binding.replace("t::a", "t::b"), &rows));
    rows[1]["trials"][0][1] = json!("survived");
    assert!(!detected(&d, binding, &rows));
}

fn action(
    listed: bool,
    binding: Option<&str>,
    witnessed: bool,
    states: &[String; 2],
    missing: &[String; 2],
) -> &'static str {
    if !listed {
        "review-target"
    } else if binding.is_some() {
        if witnessed {
            "review-binding"
        } else {
            "check-witness"
        }
    } else if states.iter().any(|s| s == "unseen") {
        "reach-site"
    } else if states.iter().any(|s| s.starts_with("need-"))
        || (states.iter().any(|s| s == "no-primary-trial") && missing.iter().any(|s| !s.is_empty()))
    {
        "add-input"
    } else if states.iter().any(|s| s == "no-primary-trial") {
        "add-control"
    } else {
        "inspect-trial"
    }
}

#[test]
fn queue_requires_the_named_test_at_the_required_outcome_in_both_builds() {
    for (kind, op, code) in [
        ("match", "redirect/1", "1"),
        ("try_propagation", "propagate", "1"),
        ("for_iteration", "prefix-0", "5"),
    ] {
        let id = format!("t::bin:file.rs:5:6:{kind}");
        let binding = format!("{op}=tests::good");
        let obs = json!({"witnesses":{&id:{code:["tests::good"],"0":["tests::other"]}}});
        assert!(witnessed(&obs, &id, &binding));
        assert!(!witnessed(&obs, &id, &format!("{op}=tests::other")));
        assert!(!witnessed(&Value::Null, &id, &binding));
        if kind == "match" {
            assert!(!witnessed(
                &obs,
                &id,
                &format!("redirect/0=tests::good, {binding}")
            ));
        }
    }
    let states = ["inspect-profiles".into(), "unseen".into()];
    let missing = ["".into(), "first".into()];
    assert_eq!(action(true, None, false, &states, &missing), "reach-site");
    assert_eq!(
        action(true, Some("op=t"), false, &states, &missing),
        "check-witness"
    );
    assert_eq!(
        action(false, Some("op=t"), true, &states, &missing),
        "review-target"
    );
}

#[test]
#[ignore = "after all three discovery comparisons, before editing the ledgers"]
fn review_queue() {
    use std::fmt::Write;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let read = |p: &Path| -> Value { serde_json::from_slice(&fs::read(p).unwrap()).unwrap() };
    let inv = read(&root.join("review/inventory.json"));
    let review = read(&root.join("review/review.json"));
    let dir = root.join(scope().directory());
    let src = &inv["source_set_sha256"];
    assert_eq!(*src, review["source_set_sha256"]);
    let probe = super::super::super::fingerprint();
    let runner = runner_digest();
    let inputs = ["debug", "release"].map(|p| {
        let obs = read(&root.join(format!("observed/{p}/observations.json")));
        assert_eq!(obs["profile"], p);
        assert_eq!(obs["host"], host());
        assert_eq!(obs["probe"], probe);
        assert_eq!(obs["source"], *src);
        let hash = format!("{:x}", Sha256::digest(serde_json::to_vec(&obs).unwrap()));
        let mut trials = BTreeMap::<String, Vec<Value>>::new();
        for name in ["results", "loops", "propagation"] {
            let mut full = read(&dir.join(p).join(format!("{name}.json")));
            scope().verify(&full);
            assert_eq!(full["profile"], p);
            assert_eq!(full["source"], *src);
            assert_eq!(full["probe"], probe);
            assert_eq!(full["runner"], runner);
            assert_eq!(full["observations"], hash);
            for case in full["cases"].take().as_array_mut().unwrap().drain(..) {
                let id = case["id"].as_str().unwrap();
                if contract(id.rsplit_once(':').unwrap().1) == name {
                    trials.entry(id.to_owned()).or_default().push(case);
                }
            }
        }
        (obs, trials)
    });
    let proposals = BTreeMap::from([
        ("results", read(&dir.join("candidates.json"))),
        ("loops", read(&dir.join("loop-candidates.json"))),
        (
            "propagation",
            read(&dir.join("propagation-candidates.json")),
        ),
    ]);
    let mut output = String::from(
        "id\towner\taction\tdebug\trelease\tdebug_missing\trelease_missing\tproposal\n",
    );
    let mut counts = BTreeMap::new();
    let decisions = inv["decisions"].as_array().unwrap();
    let records = review["records"].as_array().unwrap();
    assert_eq!(decisions.len(), records.len());
    for (d, r) in decisions.iter().zip(records) {
        assert_eq!(d["id"], r["id"]);
        if !scope().includes(r) || r["tooling_tier"] != "A" || r["disposition"] != "G" {
            continue;
        }
        let id = d["id"].as_str().unwrap();
        let kind = d["kind"].as_str().unwrap();
        let proposal = proposals[contract(kind)][id].as_str();
        let listed = review["historical_targets"]
            .as_array()
            .unwrap()
            .contains(&r["target"]);
        let model = Model::new(d);
        let [a, b] = inputs.each_ref().map(|(obs, rows)| {
            let hits = observations(obs, id);
            let trials = rows.get(id).into_iter().flatten().collect::<Vec<_>>();
            let state = gap_state(kind, &hits, &trials);
            (state, model.missing(&hits).join(","))
        });
        let states = [a.0, b.0];
        let missing = [a.1, b.1];
        let observed = proposal.is_some_and(|v| {
            inputs.iter().all(|(o, rows)| {
                witnessed(o, id, v) && rows.get(id).is_some_and(|t| detected(d, v, t))
            }) && (contract(kind) != "results" || missing.iter().all(String::is_empty))
        });
        let next = action(listed, proposal, observed, &states, &missing);
        *counts.entry(next).or_insert(0usize) += 1;
        let owner = d["owner"].as_str().unwrap();
        let proposal = proposal.unwrap_or("");
        assert!(
            [id, owner, proposal]
                .iter()
                .all(|v| !v.contains(['\t', '\r', '\n']))
        );
        writeln!(
            output,
            "{id}\t{owner}\t{next}\t{}\t{}\t{}\t{}\t{proposal}",
            states[0], states[1], missing[0], missing[1]
        )
        .unwrap();
    }
    println!("Review queue {counts:?}");
    fs::write(dir.join("review-queue.tsv"), output).unwrap();
}

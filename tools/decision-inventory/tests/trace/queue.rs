//! Join discovery with both sets of natural inputs. A candidate is a
//! suggestion for review. Only the ledger and replay can close a site.
use super::super::{Model, observations};
use super::*;
use std::fmt::Write;

// Split the already checked queue into review material and follow-up work.
// A draft is local text only. Recording it still requires review and the
// independently supervised pinned replay.
#[derive(Default)]
struct Work {
    drafts: Vec<String>,
    pending: BTreeMap<(String, String, String, String), Vec<String>>,
}

impl Work {
    fn add(&mut self, d: &Value, next: &str, missing: &[String; 2], proposal: &str, files: &Value) {
        let id = d["id"].as_str().unwrap();
        let loc = &d["location"];
        let file = loc["file"].as_str().unwrap();
        let target = d["target"].as_str().unwrap();
        let owner = d["owner"].as_str().unwrap();
        let kind = d["kind"].as_str().unwrap();
        if next != "review-binding" {
            self.pending
                .entry((next.into(), target.into(), file.into(), owner.into()))
                .or_default()
                .push(id.into());
            return;
        }
        let ledger = match review_contract(kind, proposal) {
            "loops" => "tooling-loops.md",
            "propagation" => "tooling-propagation.md",
            "results" => "tooling-observed-tier-a.md",
            _ => unreachable!(),
        };
        assert!(!proposal.is_empty());
        for field in [target, file, owner, kind, proposal] {
            assert!(!field.contains(['|', '\t', '\r', '\n']));
        }
        let span = format!(
            "{}:{}–{}:{} | {}..{}",
            loc["line"],
            loc["column"],
            loc["end_line"],
            loc["end_column"],
            loc["start_byte"],
            loc["end_byte"]
        );
        let hash = files[file].as_str().unwrap();
        self.drafts.push(format!(
            "{ledger}\t{id}\t{hash}\t{}\t{}\t| E | {target} | {file}:{span} | {kind} | {owner} | {proposal} |\n",
            missing[0], missing[1]
        ));
    }

    fn reports(self) -> (String, String) {
        let mut drafts =
            String::from("ledger\tid\tfile_sha256\tdebug_missing\trelease_missing\tdraft\n");
        drafts.extend(self.drafts);
        let mut batches = String::from("batch\tsites\taction\ttarget\tfile\towner\tid\n");
        let mut groups = self.pending.into_iter().collect::<Vec<_>>();
        // Stable ties preserve the target, file and owner ordering.
        groups.sort_by_key(|(_, ids)| std::cmp::Reverse(ids.len()));
        for (i, ((action, target, file, owner), ids)) in groups.into_iter().enumerate() {
            for id in &ids {
                writeln!(
                    batches,
                    "{}\t{}\t{action}\t{target}\t{file}\t{owner}\t{id}",
                    i + 1,
                    ids.len()
                )
                .unwrap();
            }
        }
        (drafts, batches)
    }
}

#[test]
fn stale_proposals_and_same_named_owners_in_other_targets_stay_separate() {
    let mut work = Work::default();
    let files = json!({"file.rs":"digest"});
    for (id, target, next) in [
        ("a", "one", "add-input"),
        ("b", "two", "add-input"),
        ("c", "two", "add-input"),
        ("d", "two", "check-witness"),
        ("e", "two", "review-binding"),
    ] {
        let d = json!({"id":id,"target":target,"kind":"try_propagation","owner":"run",
            "location":{"file":"file.rs","line":1,"column":3,"end_line":1,"end_column":4,"start_byte":2,"end_byte":3}});
        work.add(
            &d,
            next,
            &["residual".into(), "".into()],
            "propagate=t::x",
            &files,
        );
    }
    let (drafts, batches) = work.reports();
    assert_eq!(drafts.lines().count(), 2);
    assert!(drafts.ends_with("tooling-propagation.md\te\tdigest\tresidual\t\t| E | two | file.rs:1:3–1:4 | 2..3 | try_propagation | run | propagate=t::x |\n"));
    assert_eq!(batches.lines().count(), 5);
    assert!(
        batches
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("1\t2\tadd-input\ttwo\t")
    );
    assert!(batches.contains("3\t1\tcheck-witness\ttwo\tfile.rs\trun\td\n"));
}

// A naturally two-sided ? may have assertion evidence instead of an
// injected propagation contract. Never substitute just one direction.
fn review_contract(kind: &str, binding: &str) -> &'static str {
    if kind == "try_propagation"
        && let Some((reject, accept)) = binding.split_once(", ")
        && [("reject/0=", reject), ("accept/1=", accept)]
            .iter()
            .all(|(prefix, part)| {
                part.strip_prefix(*prefix)
                    .is_some_and(|name| !name.is_empty() && !name.contains([',', '=']))
            })
    {
        "results"
    } else {
        contract(kind)
    }
}

fn witnessed(obs: &Value, id: &str, binding: &str) -> bool {
    let Some(by_code) = obs["witnesses"][id].as_object() else {
        return false;
    };
    binding.split(", ").all(|field| {
        let Some((op, test)) = field.split_once('=') else {
            return false;
        };
        let code = match review_contract(id.rsplit_once(':').unwrap().1, binding) {
            "loops" if loop_binding::break_witness(id).is_some() => {
                if !loop_binding::matches_exit(id, op, test) || by_code.contains_key("5") {
                    return false;
                }
                Some("2")
            }
            "loops" => Some("5"),
            "propagation" => Some("1"),
            "results" if op == "reject/0" => Some("1"),
            "results" if op == "accept/1" => Some("0"),
            _ => op
                .strip_prefix("redirect/")
                .or_else(|| op.strip_prefix("previous/"))
                .or_else(|| op.strip_prefix("arm-value/")),
        };
        by_code.iter().any(|(k, names)| {
            code.is_none_or(|n| n == k) && names.as_array().unwrap().iter().any(|n| n == test)
        })
    })
}

fn width(d: &Value) -> usize {
    match d["kind"].as_str().unwrap() {
        "match" => d["alternatives"].as_array().unwrap().len(),
        "short_circuit_and" | "short_circuit_or" | "if" | "while" | "match_guard" => {
            d["conditions"].as_array().unwrap().len()
        }
        _ => 1,
    }
}

// Explain where to look in the raw trials. A shared assertion can still
// lack a natural witness or use an operator the comparator won't admit.
fn operand_report(out: &mut String, d: &Value, rows: [&[Value]; 2]) {
    let id = d["id"].as_str().unwrap();
    for slot in 0..width(d) {
        let [debug, release] = rows.map(|trials| {
            let mut results = BTreeMap::new();
            for row in trials.iter().filter(|r| r["slot"] == slot) {
                let op = row["change"].as_str().unwrap();
                let last = row["trials"].as_array().unwrap().last().unwrap();
                let name = last[0].as_str().unwrap();
                let verdict = last[1].as_str().unwrap();
                assert!(results.insert(op, (name, verdict)).is_none());
            }
            results
        });
        let assertions = |results: &BTreeMap<_, (&str, &str)>| {
            results.values().any(|(_, verdict)| *verdict == "assertion")
        };
        let reason = if debug.is_empty() || release.is_empty() {
            "no-trial"
        } else if !assertions(&debug) || !assertions(&release) {
            "no-assertion"
        } else if debug
            .iter()
            .any(|(op, pair)| pair.1 == "assertion" && release.get(op) == Some(pair))
        {
            "shared-assertion"
        } else {
            "different-witnesses"
        };
        writeln!(
            out,
            "{id}\t{slot}\t{reason}\t{}\t{}",
            serde_json::to_string(&debug).unwrap(),
            serde_json::to_string(&release).unwrap()
        )
        .unwrap();
    }
}

#[test]
fn operand_report_never_pools_different_slots_tests_or_operators() {
    let d = json!({"id":"site","kind":"match","alternatives":["a","b","c","d","e"]});
    let trial = |slot: u32, change: &str, test: &str, verdict: &str| json!({"slot":slot,"change":change,"trials":[["earlier","survived"],[test,verdict]]});
    let debug = (0..5)
        .map(|slot| trial(slot, "redirect", "x", "assertion"))
        .collect::<Vec<_>>();
    let release = [
        trial(0, "redirect", "x", "assertion"),
        trial(1, "redirect", "y", "assertion"),
        trial(2, "previous", "x", "assertion"),
        trial(3, "redirect", "x", "unwrap"),
    ];
    let mut report = String::new();
    operand_report(&mut report, &d, [&debug, &release]);
    assert_eq!(
        report
            .lines()
            .map(|line| line.split('\t').nth(2).unwrap())
            .collect::<Vec<_>>(),
        [
            "shared-assertion",
            "different-witnesses",
            "different-witnesses",
            "no-assertion",
            "no-trial"
        ]
    );
    assert!(!report.contains("earlier"));
}

// A comparison file may be left from another run. Require every
// proposed operator to have a unique detecting trial on this input.
fn detected(d: &Value, binding: &str, trials: &[Value]) -> bool {
    let width = if d["kind"] == "try_propagation" {
        if review_contract("try_propagation", binding) == "results" {
            2
        } else if !binding
            .split_once('=')
            .is_some_and(|(op, _)| flow_binding::valid(op))
        {
            return false;
        } else {
            1
        }
    } else {
        width(d)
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
fn paired_try_needs_both_natural_directions_and_distinct_assertion_slots() {
    let id = "t::bin:file.rs:5:6:try_propagation";
    let d = json!({"kind":"try_propagation"});
    let pair = "reject/0=ok, accept/1=err";
    let obs = json!({"witnesses":{id:{"1":["ok"],"0":["err"]}}});
    let rows = [
        json!({"id":id,"change":"reject","slot":0,"trials":[["ok","assertion"]]}),
        json!({"id":id,"change":"accept","slot":1,"trials":[["err","assertion"]]}),
    ];
    assert_eq!(review_contract("try_propagation", pair), "results");
    assert_eq!(
        review_contract("try_propagation", "propagate=ok"),
        "propagation"
    );
    assert!(witnessed(&obs, id, pair));
    assert!(!witnessed(&obs, id, "reject/0=err, accept/1=ok"));
    assert!(!witnessed(
        &json!({"witnesses":{id:{"1":["ok","err"]}}}),
        id,
        pair
    ));
    assert!(detected(&d, pair, &rows));
    assert!(!detected(&d, pair, &rows[..1]));
    for bad in [
        "reject/0=ok",
        "accept/1=err",
        "accept/1=err, reject/0=ok",
        "reject/0=ok, reject/0=ok",
        "reject/0=ok, accept/1=err, accept/1=err",
    ] {
        assert!(!detected(&d, bad, &rows));
    }
    let mut stale = rows.to_vec();
    stale.push(rows[0].clone());
    assert!(!detected(&d, pair, &stale));
    stale.pop();
    stale[1]["trials"][0][1] = json!("survived");
    assert!(!detected(&d, pair, &stale));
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
        ("match", "previous/1", "1"),
        ("match", "arm-value/1", "1"),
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
    let mut work = Work::default();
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
        let mut trials = BTreeMap::new();
        for name in ["results", "loops", "propagation"] {
            let mut full = read(&dir.join(p).join(format!("{name}.json")));
            scope().verify(&full);
            assert_eq!(full["profile"], p);
            assert_eq!(full["source"], *src);
            assert_eq!(full["probe"], probe);
            assert_eq!(full["runner"], runner);
            assert_eq!(full["observations"], hash);
            let mut by_id = BTreeMap::<String, Vec<Value>>::new();
            for case in full["cases"].take().as_array_mut().unwrap().drain(..) {
                let id = case["id"].as_str().unwrap();
                by_id.entry(id.to_owned()).or_default().push(case);
            }
            trials.insert(name, by_id);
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
    let mut operands = String::from("id\tslot\tcomparison\tdebug\trelease\n");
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
        let proposal = proposals[contract(kind)][id].as_str().or_else(|| {
            proposals["results"][id]
                .as_str()
                .filter(|v| kind == "try_propagation" && review_contract(kind, v) == "results")
        });
        let listed = review["historical_targets"]
            .as_array()
            .unwrap()
            .contains(&r["target"]);
        let model = Model::new(d);
        let [a, b] = inputs.each_ref().map(|(obs, rows)| {
            let hits = observations(obs, id);
            let trials = rows[contract(kind)]
                .get(id)
                .into_iter()
                .flatten()
                .collect::<Vec<_>>();
            let state = gap_state(kind, &hits, &trials);
            (state, model.missing(&hits).join(","))
        });
        let states = [a.0, b.0];
        let missing = [a.1, b.1];
        let observed = proposal.is_some_and(|v| {
            let selected = review_contract(kind, v);
            inputs.iter().all(|(o, rows)| {
                witnessed(o, id, v) && rows[selected].get(id).is_some_and(|t| detected(d, v, t))
            }) && (selected != "results" || missing.iter().all(String::is_empty))
        });
        let next = action(listed, proposal, observed, &states, &missing);
        if contract(kind) == "results" && next == "inspect-trial" {
            operand_report(
                &mut operands,
                d,
                inputs
                    .each_ref()
                    .map(|(_, rows)| rows["results"][id].as_slice()),
            );
        }
        *counts.entry(next).or_insert(0usize) += 1;
        let owner = d["owner"].as_str().unwrap();
        let proposal = proposal.unwrap_or("");
        work.add(d, next, &missing, proposal, &inv["files"]);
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
    let (drafts, batches) = work.reports();
    fs::write(dir.join("review-drafts.tsv"), drafts).unwrap();
    fs::write(dir.join("review-batches.tsv"), batches).unwrap();
    fs::write(dir.join("review-operands.tsv"), operands).unwrap();
    fs::write(dir.join("review-queue.tsv"), output).unwrap();
}

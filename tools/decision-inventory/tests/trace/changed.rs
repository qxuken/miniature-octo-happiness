//! Development only. Share one fresh observation across all contracts.
use super::*;
use quote::ToTokens;
type Names = BTreeSet<String>;
#[path = "incremental.rs"]
mod incremental;

// A change to the code surrounding the tests can affect the whole target.
fn split(source: &str) -> Option<(String, BTreeMap<String, String>)> {
    fn extract(
        items: &mut Vec<syn::Item>,
        tests: &mut BTreeMap<String, String>,
        path: &str,
    ) -> Option<()> {
        let mut rest = vec![];
        for mut item in items.drain(..) {
            match &mut item {
                syn::Item::Mod(m) => {
                    if let Some((_, children)) = &mut m.content {
                        extract(children, tests, &format!("{path}{}::", m.ident))?
                    }
                }
                syn::Item::Fn(f) if f.attrs.iter().any(|a| a.path().is_ident("test")) => {
                    if tests
                        .insert(
                            format!("{path}{}", f.sig.ident),
                            f.to_token_stream().to_string(),
                        )
                        .is_some()
                    {
                        return None;
                    }
                    continue;
                }
                _ => {}
            }
            rest.push(item);
        }
        *items = rest;
        Some(())
    }
    let mut file = syn::parse_file(source).ok()?;
    let mut tests = BTreeMap::new();
    extract(&mut file.items, &mut tests, "")?;
    Some((file.into_token_stream().to_string(), tests))
}

fn edits(before: &str, after: &str) -> Option<Names> {
    let (old, prior) = split(before)?;
    let (new, tests) = split(after)?;
    if old != new || prior.keys().any(|k| !tests.contains_key(k)) {
        return None;
    }
    let names: Names = tests
        .into_iter()
        .filter_map(|(k, v)| {
            (prior.get(&k) != Some(&v)).then(|| k.rsplit("::").next().unwrap().to_owned())
        })
        .collect();
    (!names.is_empty()).then_some(names)
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

// The runner can combine several fragments with the original module.
// Even a private test with a unique libtest name may have other callers.
// Conservatively count textual references, including imports and macros.
fn isolated(names: &Names, sources: impl Iterator<Item = String>) -> bool {
    let mut seen = Names::new();
    for source in sources {
        for name in names {
            let mut hits = source.match_indices(name);
            if hits.next().is_some() && (!seen.insert(name.clone()) || hits.next().is_some()) {
                return false;
            }
        }
    }
    seen == *names
}

#[test]
fn another_fragment_can_call_a_private_test() {
    let names = Names::from(["verify_read".to_owned()]);
    let definition = "#[test] fn verify_read() { check(); }";
    let caller = "#[test] fn verify_copy() { super::verify_read(); }";
    let check = |sources: &[&str]| isolated(&names, sources.iter().map(|s| s.to_string()));
    assert!(check(&[definition, "fn check() {}"]));
    assert!(!check(&[definition, caller]));
    assert!(!check(&[caller, definition]));
    assert!(!check(&[&format!("{definition}{caller}")]));
    assert!(!check(&["fn check() {}"]));
}

const BASE: &str = "tools/decision-inventory/tests/fixtures";

fn require_tracked_fixtures(root: &Path) {
    let untracked = git(
        root,
        &[
            "ls-files",
            "-z",
            "--others",
            "--exclude-standard",
            "--",
            BASE,
        ],
    );
    assert!(
        untracked.is_empty(),
        "stage new fixtures first: {untracked:?}"
    );
}

fn changed(root: &Path, target: &str, inv: &Value) -> Option<Names> {
    let files = git(
        root,
        &[
            "diff",
            "--no-renames",
            "--name-only",
            "-z",
            "HEAD",
            "--",
            BASE,
        ],
    );
    let modules: BTreeSet<_> = inv["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["target"] == target && scope().includes(d))
        .map(|d| d["location"]["file"].as_str().unwrap())
        .collect();
    let mut names = Names::new();
    for path in files.split_terminator('\0') {
        let key = path.strip_prefix(BASE).unwrap().strip_prefix('/').unwrap();
        let (module, _) = super::super::fixture_module(key);
        if !modules.contains(module.as_str()) {
            continue;
        }
        let new = root.join(path);
        assert!(
            new.symlink_metadata().is_ok_and(|m| m.is_file()),
            "missing fixture {path}"
        );
        if git(root, &["ls-tree", "--name-only", "HEAD", "--", path]).is_empty() {
            return None;
        }
        let before = git(root, &["show", &format!("HEAD:{path}")]);
        names.extend(edits(&before, &fs::read_to_string(new).unwrap())?);
    }
    assert!(
        !names.is_empty(),
        "no tracked fixture edits for {target} in this partition"
    );
    Some(names)
}

fn resolve(tests: &Names, names: &Names) -> Option<Names> {
    names
        .iter()
        .map(|name| {
            let mut hits = tests
                .iter()
                .filter(|t| t.rsplit("::").next() == Some(name.as_str()));
            let hit = hits.next()?;
            hits.next().is_none().then(|| hit.clone())
        })
        .collect()
}

pub(super) struct Plan {
    pub(super) observation: Value,
    pub(super) open_only: bool,
    pub(super) incremental: bool,
    pub(super) names: Option<Names>,
    pub(super) supervisor: std::sync::OnceLock<PathBuf>,
}

const LEDGERS: [&str; 3] = [LEDGER, loops::LEDGER, propagation::LEDGER];

fn check_ledgers(root: &Path, review: &Value) {
    for ledger in LEDGERS {
        let hash = Sha256::digest(fs::read(root.join(ledger)).unwrap());
        assert_eq!(
            review["reference_files"][ledger],
            format!("{hash:x}"),
            "stale {ledger} in review, refresh with cargo r1-review"
        );
    }
}

fn pinned(review: &Value, target: &str, names: &Names) -> bool {
    review["records"].as_array().unwrap().iter().any(|r| {
        r["target"] == target
            && LEDGERS.iter().any(|ledger| {
                bindings(r, ledger)
                    .is_some_and(|pins| pins.iter().any(|(_, name)| names.contains(*name)))
            })
    })
}

impl Plan {
    pub(super) fn select(&self, cases: &mut Vec<Case>, review: &Value, ledger: &str, target: &str) {
        // A target-wide gap search deliberately has no edited test filter.
        // Preparation already excluded pins before instrumenting the copy.
        if self.open_only && self.names.is_none() {
            for case in cases.iter() {
                let r = &review["records"][case.site];
                assert!(!case.required);
                assert_eq!(r["target"], target);
                assert_eq!(r["disposition"], "G");
            }
            println!("{ledger} {} open trials, pins excluded", cases.len());
            return;
        }
        let wanted = |name: &str| self.names.as_ref().is_none_or(|s| s.contains(name));
        let mut expected = BTreeMap::new();
        for (site, r) in review["records"].as_array().unwrap().iter().enumerate() {
            if r["target"] == target
                && let Some(pins) = bindings(r, ledger)
            {
                for (slot, (op, test)) in pins.into_iter().enumerate() {
                    if wanted(test) {
                        expected.insert((site, slot), (op, test));
                    }
                }
            }
        }
        let pins = expected.len();
        cases.retain_mut(|case| {
            if case.required {
                let Some((op, name)) = expected.remove(&(case.site, case.slot)) else {
                    return false;
                };
                assert_eq!(case.tests, [name]);
                if ledger == LEDGER {
                    assert_eq!(op, format!("{}/{}", case.change, case.slot));
                }
                return true;
            }
            let id = review["records"][case.site]["id"].as_str().unwrap();
            // Keep *all* open controls on a fresh target observation. A
            // changed witness can supply just one alternative of a match.
            if self.incremental {
                return true;
            }
            if self.names.is_some() && !leads(&self.observation, id, None).iter().any(|n| wanted(n))
            {
                return false;
            }
            case.tests.sort_by_key(|n| !wanted(n));
            true
        });
        assert!(expected.is_empty(), "missing preview pins {expected:?}");
        println!("{ledger} {pins} pinned, {} open trials", cases.len() - pins);
    }
}

#[test]
#[ignore = "local fixture edits against HEAD, never writes campaign evidence"]
fn preview_changed() {
    preview_target(Mode::Changed);
}

#[test]
#[ignore = "development search for open decisions only, never checks pins"]
fn preview_gaps() {
    preview_target(Mode::Gaps);
}

#[test]
#[ignore = "local incremental fixture verification, never supplies qualification evidence"]
fn preview_incremental() {
    preview_target(Mode::Incremental);
}

enum Mode {
    Changed,
    Gaps,
    Incremental,
}

fn preview_target(mode: Mode) {
    let target = std::env::var("WDB_PREVIEW_TARGET").expect("set WDB_PREVIEW_TARGET");
    for key in [
        "WDB_PREVIEW_KIND",
        "WDB_PREVIEW_INPUTS",
        "WDB_PREVIEW_FILE",
        "WDB_PREVIEW_OWNER",
        "WDB_PREVIEW_TEST",
    ] {
        assert!(
            std::env::var_os(key).is_none(),
            "unset {key} for automatic fixture selection"
        );
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    require_tracked_fixtures(&root);
    let incremental = matches!(mode, Mode::Incremental);
    // Parse the same immutable input pair once for all three ledgers.
    let [(inventory, inv_hash), (review, review_hash)] =
        ["inventory.json", "review.json"].map(|name| {
            let bytes = fs::read(root.join("target/r1/review").join(name)).unwrap();
            let hash = incremental.then(|| format!("{:x}", Sha256::digest(&bytes)));
            (serde_json::from_slice::<Value>(&bytes).unwrap(), hash)
        });
    let baseline = incremental.then(|| {
        incremental::Baseline::capture(
            &root,
            &target,
            &inventory,
            [inv_hash.unwrap(), review_hash.unwrap()],
        )
    });
    let edits = match mode {
        Mode::Gaps => {
            println!("open decisions only, skipping all reviewed controls for {target}");
            None
        }
        Mode::Incremental => baseline.as_ref().unwrap().selection(),
        Mode::Changed => changed(&root, &target, &inventory),
    }
    .filter(|names| {
        let files = git(&root, &["ls-files", "-z", "--", "*.rs"]);
        let sources = files
            .split_terminator('\0')
            .map(|path| fs::read_to_string(root.join(path)).unwrap());
        isolated(names, sources)
    });
    check_ledgers(&root, &review);
    let mut names = None;
    let mut open_only = matches!(mode, Mode::Gaps);
    let observation = if let Some(edits) = edits {
        super::super::observe_with(
            Some(&target),
            &[],
            Some(&mut |listing| {
                let tests = listing
                    .lines()
                    .filter_map(|l| l.strip_suffix(": test").map(str::to_owned))
                    .collect();
                names = resolve(&tests, &edits);
                // Always observe every input in incremental mode. Reuse
                // only the selection of reviewed trials, never observations.
                if incremental {
                    return vec![];
                }
                // Pinned decisions can rely on natural outcomes from other
                // fixtures. Only narrow observation if no ledger uses these tests.
                if let Some(changes) = &names
                    && !pinned(&review, &target, changes)
                {
                    open_only = true;
                    changes.iter().cloned().collect()
                } else {
                    vec![]
                }
            }),
        )
    } else {
        super::super::observe(Some(&target), &[])
    };
    println!(
        "preview {target} {}",
        names
            .as_ref()
            .map_or("whole target".to_owned(), |s| format!("{s:?}"))
    );
    let mut plan = Plan {
        observation,
        names,
        open_only,
        incremental,
        supervisor: Default::default(),
    };
    let run = |plan: &Plan| {
        LEDGERS
            .iter()
            .map(|ledger| {
                run_campaign(
                    false,
                    ledger,
                    Some(Preview {
                        fresh: true,
                        target: Some(target.clone()),
                        changed: Some((plan, &inventory, &review)),
                        ..Default::default()
                    }),
                )
            })
            .sum::<usize>()
    };
    let mut count = run(&plan);
    // A new test can supply just one arm of an otherwise observed match.
    // Only widen an empty selection. Never retry a failed control.
    if count == 0 && incremental && plan.names.is_some() {
        println!("no applicable controls, replaying all of {target}");
        plan.names = None;
        count = run(&plan);
    } else if count == 0 && plan.open_only && plan.names.is_some() {
        println!("no eligible trials from exact inputs, observing all of {target}");
        plan.observation = super::super::observe(Some(&target), &[]);
        plan.open_only = false;
        count = run(&plan);
    }
    assert!(count > 0, "no eligible preview trials for {target}");
    check_ledgers(&root, &review);
    if let Some(baseline) = baseline {
        baseline.finish(&root, &target, &inventory, plan.names.is_none());
    }
}

#[test]
fn target_gap_search_rejects_reviewed_or_unrelated_trials() {
    let plan = Plan {
        observation: json!({}),
        open_only: true,
        incremental: false,
        names: None,
        supervisor: Default::default(),
    };
    let review = json!({"records":[
        {"target":"t","disposition":"G"},
        {"target":"t","disposition":"historical_scoped_disposition"},
        {"target":"other","disposition":"G"}
    ]});
    for ledger in LEDGERS {
        for (site, required) in [(0, false), (0, true), (1, false), (2, false)] {
            let result = std::panic::catch_unwind(|| {
                let mut cases = vec![Case {
                    site,
                    slot: 0,
                    tests: vec!["input".into()],
                    change: "invert",
                    required,
                }];
                plan.select(&mut cases, &review, ledger, "t");
                cases.len()
            });
            if site == 0 && !required {
                assert_eq!(result.unwrap(), 1);
            } else {
                assert!(result.is_err());
            }
        }
    }
}

#[test]
fn edits_only_narrow_unique_test_changes() {
    assert_eq!(
        edits(
            "mod a {#[test]fn t(){}} mod b {}",
            "mod a {} mod b {#[test]fn t(){x()}}"
        ),
        None
    );
    let src = "mod m {fn helper(){} #[test] fn one(){a()} #[test] fn two(){} }";
    assert_eq!(
        edits(src, &src.replace("a()", "b()")),
        Some(Names::from(["one".into()]))
    );
    for changed in [
        src.replace("one", "three"),
        src.replace("helper", "other"),
        src.replace("one", "two"),
        src.replace("fn two(){}", ""),
    ] {
        assert_eq!(edits(src, &changed), None);
    }
    let names = Names::from(["two".into()]);
    let mut tests = Names::from(["a::two".into()]);
    assert_eq!(resolve(&tests, &names), Some(tests.clone()));
    tests.insert("b::two".into());
    assert_eq!(resolve(&tests, &names), None);
    assert_eq!(resolve(&Names::new(), &names), None);
}

#[test]
fn one_name_can_pin_multiple_files_and_operators() {
    let target = "xtask::xtask";
    let record = |file: &str| {
        let id = format!("{target}:xtask/src/{file}.rs:1:2:if");
        json!({"id":id,"target":target,"historical_rows":[{
            "reference":LEDGER,"status":"E","row":"| E | invert/0=x::test, invert/1=y::test |"
        }]})
    };
    // Also exercise quota on Linux where the same target contains both partitions.
    let records = if scope() == Scope::LinuxQuota {
        [record("quota_host"), record("quota_guest")]
    } else {
        [record("cli"), record("review")]
    };
    let review = json!({"records":records});
    let plan = Plan {
        observation: json!({}),
        open_only: false,
        incremental: false,
        supervisor: Default::default(),
        names: Some(Names::from(["y::test".into()])),
    };
    assert!(pinned(&review, target, plan.names.as_ref().unwrap()));
    assert!(!pinned(&review, "different", plan.names.as_ref().unwrap()));
    assert!(!pinned(
        &review,
        target,
        &Names::from(["other::test".into()])
    ));
    let case = |site, slot, name: &str| Case {
        site,
        slot,
        tests: vec![name.into()],
        change: "invert",
        required: true,
    };
    let mut cases = vec![
        case(0, 0, "x::test"),
        case(0, 1, "y::test"),
        case(1, 1, "y::test"),
    ];
    plan.select(&mut cases, &review, LEDGER, target);
    assert_eq!(
        cases.iter().map(|c| (c.site, c.slot)).collect::<Vec<_>>(),
        [(0, 1), (1, 1)]
    );
    let (plan, review) = (&plan, &review);
    for mut bad in [
        vec![case(0, 1, "y::test")],
        vec![case(0, 1, "x::test"), case(1, 1, "y::test")],
    ] {
        assert!(
            std::panic::catch_unwind(move || plan.select(&mut bad, review, LEDGER, target))
                .is_err()
        );
    }
}

#[test]
fn prioritize_changed_inputs_before_the_witness_cap() {
    let mut names = (0..ASSERTION_WITNESSES)
        .map(|n| format!("other::{n}"))
        .collect::<Vec<_>>();
    let last = "fixture::changed".to_owned();
    names.push(last.clone());
    let changes = Names::from([last.clone()]);
    assert_eq!(
        Focus {
            open_only: false,
            names: None
        }
        .prioritize(names.clone()),
        names
    );
    assert_eq!(
        Focus {
            open_only: false,
            names: Some(&changes)
        }
        .prioritize(names)[0],
        last
    );
}

#[test]
fn incremental_keeps_complementary_open_witnesses_alongside_selected_pins() {
    let target = "xtask::xtask";
    let file = if scope() == Scope::LinuxQuota {
        "quota_host"
    } else {
        "cli"
    };
    let review = json!({"records":[
        {"target":target,"id":format!("{target}:xtask/src/{file}.rs:1:2:if"),"historical_rows":[{
            "reference":LEDGER, "status":"E","row":"| E | invert/0=t::edited, invert/1=t::other |"
        }]},
        {"target":target,"id":format!("{target}:xtask/src/{file}.rs:4:5:match"),"historical_rows":[]}
    ]});
    let plan = Plan {
        observation: json!({}),
        open_only: false,
        incremental: true,
        names: Some(Names::from(["t::edited".into()])),
        supervisor: Default::default(),
    };
    let mut cases = vec![];
    for site in 0..=1 {
        for (slot, name) in ["t::edited", "t::other"].into_iter().enumerate() {
            cases.push(Case {
                site,
                slot,
                tests: vec![name.into()],
                change: if site == 0 { "invert" } else { "arm-value" },
                required: site == 0,
            });
        }
    }
    plan.select(&mut cases, &review, LEDGER, target);
    assert_eq!(
        cases.iter().map(|c| (c.site, c.slot)).collect::<Vec<_>>(),
        [(0, 0), (1, 0), (1, 1)]
    );
}

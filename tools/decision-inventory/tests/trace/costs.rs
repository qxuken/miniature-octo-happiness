//! Optional preview telemetry. No timing or output from this module is an
//! input to trial classification, replay selection or qualification evidence.
use serde_json::{Value, json};
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Clone, Copy, Default)]
pub(super) struct Spans {
    pub(super) queue_ns: u64,
    pub(super) wall_ns: u64,
    pub(super) supervisor_ns: u64,
    pub(super) reported_ns: Option<u64>,
    pub(super) child_ns: Option<u64>,
    pub(super) cleanup_ns: Option<u64>,
    pub(super) retirement_ns: u64,
}

impl Spans {
    fn measurements(self) -> [(&'static str, Option<u64>); 8] {
        // The outer supervisor interval includes startup and the protocol.
        // A report outside that interval cannot support a subtraction.
        let reported = self.reported_ns.filter(|&v| v <= self.supervisor_ns);
        let limit = reported.unwrap_or(self.supervisor_ns);
        let valid = match (self.child_ns, self.cleanup_ns) {
            (Some(child), Some(cleanup)) => child.checked_add(cleanup).is_some_and(|n| n <= limit),
            _ => true,
        };
        let within = |v: &u64| valid && *v <= limit;
        [
            ("queue_ns", Some(self.queue_ns)),
            ("wall_ns", Some(self.wall_ns)),
            ("supervisor_ns", Some(self.supervisor_ns)),
            ("reported_ns", reported),
            (
                "startup_protocol_ns",
                reported.map(|v| self.supervisor_ns - v),
            ),
            ("child_ns", self.child_ns.filter(within)),
            ("cleanup_ns", self.cleanup_ns.filter(within)),
            ("retirement_ns", Some(self.retirement_ns)),
        ]
    }
}

#[derive(Default)]
struct Totals {
    trials: u64,
    // Keep the denominator for each phase. A missing probe is not a zero.
    phases: BTreeMap<&'static str, (u64, u64)>,
}

impl Totals {
    fn add(&mut self, spans: Spans) {
        self.trials = self.trials.saturating_add(1);
        for (name, value) in spans.measurements() {
            let (sum, count) = self.phases.entry(name).or_default();
            if let Some(ns) = value {
                *sum = sum.saturating_add(ns);
                *count = count.saturating_add(1);
            }
        }
    }

    fn summary(self) -> Value {
        let mut row = json!({"trials": self.trials, "samples": {}});
        for (name, (sum, count)) in self.phases {
            row[name] = json!((count > 0).then_some(sum));
            row["samples"][name] = json!(count);
        }
        row
    }
}

struct Run {
    metadata: Value,
    trials: BufWriter<File>,
    summary: PathBuf,
    totals: Totals,
    fixtures: BTreeMap<String, Totals>,
}

pub(super) struct Costs(Mutex<Option<Run>>);

impl Costs {
    pub(super) fn create(
        dir: &Path,
        target: &str,
        contract: &str,
        profile: &str,
        partition: &str,
    ) -> Self {
        let open = || -> std::io::Result<Run> {
            fs::create_dir_all(dir)?;
            let summary = dir.join("summary.json");
            let log = dir.join("trials.jsonl");
            // Repeated previews replace only these two files. A failed or
            // interrupted run must not leave the previous summary in place.
            for path in [&summary, &log] {
                match fs::remove_file(path) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
                    _ => {}
                }
            }
            Ok(Run {
                metadata: json!({
                    "target": target, "contract": contract,
                    "profile": profile, "partition": partition,
                }),
                trials: BufWriter::new(File::create_new(log)?),
                summary,
                totals: Totals::default(),
                fixtures: BTreeMap::new(),
            })
        };
        Self(Mutex::new(open().ok()))
    }

    pub(super) fn record(&self, test: &str, choice: Option<&str>, status: &str, spans: Spans) {
        let Ok(mut state) = self.0.lock() else { return };
        let Some(run) = state.as_mut() else { return };
        let mut row = run.metadata.clone();
        row["test"] = json!(test);
        row["choice"] = json!(choice);
        row["status"] = json!(status);
        for (name, value) in spans.measurements() {
            row[name] = json!(value);
        }
        if writeln!(run.trials, "{row}").is_err() {
            *state = None;
            return;
        }
        run.totals.add(spans);
        run.fixtures.entry(test.to_owned()).or_default().add(spans);
    }

    pub(super) fn finish(&self) {
        let Some(mut run) = self.0.lock().ok().and_then(|mut state| state.take()) else {
            return;
        };
        if run.trials.flush().is_err() {
            return;
        }
        let mut fixtures = Vec::with_capacity(run.fixtures.len());
        for (test, totals) in run.fixtures {
            let mut row = totals.summary();
            row["test"] = json!(test);
            fixtures.push(row);
        }
        // Stable ties retain the map's exact-name order. Concurrent lane
        // times are cumulative fixture costs, not elapsed campaign time.
        fixtures.sort_by_key(|row| Reverse(row["wall_ns"].as_u64()));
        run.metadata["totals"] = run.totals.summary();
        run.metadata["fixtures"] = Value::Array(fixtures);
        if let Ok(mut out) = File::create_new(run.summary).map(BufWriter::new) {
            let _ = writeln!(out, "{:#}", run.metadata);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consecutive_child_and_cleanup_spans_must_fit_together() {
        for child in [70, u64::MAX] {
            let row = Spans {
                supervisor_ns: 120,
                reported_ns: Some(100),
                child_ns: Some(child),
                cleanup_ns: Some(60),
                ..Spans::default()
            }
            .measurements()
            .into_iter()
            .collect::<BTreeMap<_, _>>();
            assert_eq!(row["child_ns"], None);
            assert_eq!(row["cleanup_ns"], None);
            assert_eq!(row["startup_protocol_ns"], Some(20));
        }
    }

    #[test]
    fn parallel_previews_group_exact_fixtures_and_keep_trials_separate() {
        let dir = std::env::temp_dir().join(format!("trial-costs-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let costs = Costs::create(&dir, "bin", "flow", "release", "local");
        let spans = Spans {
            queue_ns: 5,
            wall_ns: 100,
            supervisor_ns: 90,
            reported_ns: Some(70),
            child_ns: Some(57),
            cleanup_ns: Some(13),
            retirement_ns: 4,
        };
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    costs.record("a::run", None, "passed", spans);
                    costs.record("z::run", Some("7/1"), "caught", spans);
                    costs.record(
                        "z::run",
                        None,
                        "passed",
                        Spans {
                            reported_ns: None,
                            ..spans
                        },
                    );
                });
            }
        });
        costs.finish();
        costs.finish();

        let trials = fs::read_to_string(dir.join("trials.jsonl")).unwrap();
        let rows: Vec<Value> = trials
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect();
        assert_eq!(rows.len(), 12);
        let selected = rows
            .iter()
            .filter(|r| r["choice"] == "7/1")
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 4);
        for row in selected {
            assert_eq!(row["status"], "caught");
            assert_eq!(row["startup_protocol_ns"], 20);
            assert_eq!(row["profile"], "release");
        }
        let summary: Value =
            serde_json::from_slice(&fs::read(dir.join("summary.json")).unwrap()).unwrap();
        assert_eq!(summary["target"], "bin");
        assert_eq!(summary["contract"], "flow");
        assert_eq!(summary["partition"], "local");
        assert_eq!(summary["totals"]["trials"], 12);
        assert_eq!(summary["totals"]["wall_ns"], 1200);
        let top = &summary["fixtures"][0];
        assert_eq!(top["test"], "z::run");
        assert_eq!(top["wall_ns"], 800);
        assert_eq!(top["samples"]["startup_protocol_ns"], 4);
        assert_eq!(top["startup_protocol_ns"], 80);
        assert_eq!(summary["fixtures"][1]["test"], "a::run");

        // An existing file where a directory is required disables recording.
        let unavailable = Costs::create(&dir.join("trials.jsonl"), "", "", "", "");
        unavailable.record("a::run", None, "passed", spans);
        unavailable.finish();
        assert_eq!(
            fs::read_to_string(dir.join("trials.jsonl")).unwrap(),
            trials
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unavailable_and_inconsistent_probe_times_do_not_bias_overhead() {
        let mut totals = Totals::default();
        let bad = Spans {
            wall_ns: u64::MAX,
            supervisor_ns: 4,
            reported_ns: Some(5),
            child_ns: Some(u64::MAX),
            cleanup_ns: Some(0),
            ..Spans::default()
        };
        totals.add(bad);
        totals.add(Spans {
            wall_ns: 1,
            cleanup_ns: Some(0),
            ..Spans::default()
        });
        let row = totals.summary();
        assert_eq!(row["samples"]["startup_protocol_ns"], 0);
        assert!(row["startup_protocol_ns"].is_null());
        assert!(row["child_ns"].is_null());
        assert_eq!(row["wall_ns"], u64::MAX);
        assert_eq!(row["cleanup_ns"], 0);
        assert_eq!(row["samples"]["cleanup_ns"], 1);
    }
}

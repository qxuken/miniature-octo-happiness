#[cfg(test)]
mod tests_workloads {
    use super::*;
    #[test]
    fn serialization_observer_rejects_a_skipped_phase_and_attests_the_original_log() {
        let temp = crate::support::Scratch::new(&std::env::temp_dir(), "scale-log").unwrap();
        let root = temp.path();
        let run = Run::new(root.to_owned());
        let mut c =
            Campaign::detached(&run, &root.join("output"), "observed serialization").unwrap();
        let input = root.join("unused");
        let shell = Path::new("/bin/sh");
        for case in [
            Case {
                width: 8,
                shared: true,
                roots: Some(1),
            },
            Case {
                width: 2048,
                shared: false,
                roots: None,
            },
        ] {
            let mut steps = vec!["create"];
            let epochs = if case.shared { 1 } else { 7 };
            for _ in 0..epochs {
                steps.extend(["commit", "retain", "verify"]);
            }
            if !case.shared {
                steps.extend(["commit", "verify-limit"]);
            }
            steps.extend([
                "reopen",
                "verify-reopen",
                "backup",
                "restore",
                "reopen-copy",
                "verify-copy",
                "reopen-copy",
                "verify-copy",
                "compact",
                "reopen-compact",
                "verify-compact",
            ]);
            let mut events = Vec::new();
            for phase in steps {
                events.push(json!({"event":"start","phase":phase}));
                events.push(json!({"event":"end","phase":phase,"ns":4}));
            }
            events.push(json!({"event":"complete","verified":true,"epochs":epochs,"shared":case.shared,"width":case.width,"limited_at":if case.shared{0}else{8},"limit_headroom":512}));
            let label = case.label();
            let script = root.join(case.shape());
            let write = |events: &[Value]| {
                let text = events
                    .iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>()
                    .join("\n");
                // Leave the synchronous child alive for at least one RSS sample.
                fs::write(
                    &script,
                    format!("printf '%s\\n' '{text}'\nexec /bin/sleep 0.2\n"),
                )
                .unwrap();
            };
            write(&events);
            let observed = observe(&mut c, shell, case, &input, &label).unwrap();
            assert!(!c.sample_rss);
            assert_eq!(observed["events"], json!(events));
            assert_eq!(observed["requested_roots"], json!(case.roots));
            let file = c.output.join(format!("{label}.stdout.log"));
            assert_eq!(observed["log_sha256"], sha(&file).unwrap());
            assert_eq!(observed["exit"], 0);
            assert!(
                observed["rss_samples_kib"]
                    .as_array()
                    .is_some_and(|s| !s.is_empty())
            );
            write(&events[2..]);
            let result = observe(&mut c, shell, case, &input, &format!("truncated-{label}"));
            assert!(
                result
                    .unwrap_err()
                    .to_string()
                    .contains("missing or extra workload phases")
            );
            assert!(!c.sample_rss);
        }
    }
    #[test]
    fn axes_have_distinct_case_labels_and_only_breadth_can_exhaust() {
        let mut names = std::collections::BTreeSet::new();
        for (axis, label, count) in [(Axis::Breadth, "breadth", 6), (Axis::History, "history", 8)] {
            assert_eq!(axis.name(), label);
            let rows = cases(axis);
            assert_eq!(rows.len(), count);
            for case in rows {
                assert!(names.insert(case.label()));
                assert_eq!(case.roots.is_some(), axis == Axis::History);
                assert_eq!(case.limited(), case.label() == "distinct-2048");
            }
        }
    }
}

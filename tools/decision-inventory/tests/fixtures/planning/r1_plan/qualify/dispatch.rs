#[cfg(test)]
mod tests_planning {
    use super::*;

    #[test]
    fn pages_require_every_planned_worker_and_only_bind_dispatch_jobs() {
        let (mut files, manifest, mut pages) = tests::fixture();
        let matrix = json!({"include":[
            {"os":"ubuntu-latest","profile":"debug","shard":0},
            {"os":"macos-latest","profile":"release","shard":1}
        ]});
        files.insert("matrix.json".into(), matrix.to_string().into_bytes());
        let mut worker = pages[0]["jobs"][1].clone();
        worker["id"] = json!(4);
        worker["name"] = json!("decision-inventory / R1 macos-latest release shard 1");
        worker["labels"] = json!(["macos-latest"]);
        let mut unrelated = worker.clone();
        unrelated["id"] = json!(5);
        unrelated["name"] = json!("Engine workspace");
        pages[1]["jobs"]
            .as_array_mut()
            .unwrap()
            .extend([worker, unrelated]);
        for page in &mut pages {
            page["total_count"] = json!(5);
        }
        let verify = |p: &[Value]| check(&files, &manifest, p, 9, 1);
        let expected = BTreeMap::from([
            ("Reconcile and select R1 cases".into(), 1),
            (PUBLICATION.into(), 3),
            ("R1 ubuntu-latest debug shard 0".into(), 2),
            ("R1 macos-latest release shard 1".into(), 4),
        ]);
        assert_eq!(verify(&pages).ok(), Some(expected));
        for (page, row, field, value, reason) in [
            (0, 0, "conclusion", "failure", "planner did not succeed"),
            (0, 0, "workflow_name", "renamed", "unexpected workflow"),
            (1, 1, "conclusion", "skipped", "wrong host or skipped job"),
            (1, 2, "workflow_name", "renamed", "mixed workflows"),
        ] {
            let mut changed = pages.clone();
            changed[page]["jobs"][row][field] = json!(value);
            assert!(
                verify(&changed)
                    .err()
                    .is_some_and(|e| e.to_string().starts_with(reason))
            );
        }
    }
}

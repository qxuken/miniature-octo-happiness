#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn every_request_checks_state_and_every_eighth_request_checks_reopen() {
        let requests = [
            [2, 0, 7, 0],
            [2, 0, 7, 2],
            [2, 0, 9, 2],
            [1, 1, 8, 1],
            [3, 2, 1, 0],
            [4, 0, 0, 0],
            [0, 0, 0, 0],
            [1, 0, 5, 0],
            [2, 0, 7, 2],
        ];
        let checks = v::collect(|| coordinator_protocol(requests.as_flattened()));
        checks.expect("protocol::authorize", 1);
        checks.expect("result,want", requests.len());
        checks.expect("protocol::state(&db)", requests.len() + 1);
        let binary = v::collect(|| coordinator_protocol(&[255, 0, 1, 2]));
        binary.absent("protocol::authorize");
        binary.expect("!authorized", 1);
        binary.expect("protocol::state(&db)", 1);
    }
    #[test]
    fn sequenced_client_rechecks_receipts_and_checkpoints_even_on_replay() {
        let steps = [
            [0, 1, 9],
            [2, 1, 9],
            [3, 1, 11],
            [4, 1, 12],
            [5, 2, 13],
            [6, 1, 14],
            [64, 1, 15],
            [65, 1, 16],
            [66, 1, 17],
            [67, 1, 18],
        ];
        let checks = v::collect(|| sequenced_requests(steps.as_flattened()));
        for expression in [
            "recorder::ordered(&mutdb,&command)",
            "sequenced::handle(&mutdb,\"get\")",
            "sequenced::handle(&mutdb,&format!(\"receipt",
            "sequenced::handle(&mutdb,&format!(\"journal-check",
        ] {
            checks.expect(expression, steps.len());
        }
    }

    #[test]
    fn command_ids_and_revisions_survive_retries_and_rejections() {
        let requests = [
            [2, 0, 7, 0],
            [2, 0, 7, 2],
            [2, 0, 9, 2],
            [1, 1, 8, 1],
            [3, 2, 1, 0],
            [4, 0, 0, 0],
            [0, 0, 0, 0],
            [1, 0, 5, 0],
            [2, 0, 7, 2],
        ];
        let calls = crate::transcript::collect(|| coordinator_protocol(requests.as_flattened()));
        assert_eq!(
            calls.get(..requests.len()),
            Some(
                [
                    "set-id id0 2 7",
                    "set-id id0 2 7",
                    "set-id id0 2 9",
                    "set 0 8",
                    "set-id ! 3 1",
                    "set 18446744073709551616 1",
                    "get",
                    "set 3 5",
                    "set-id id0 2 7",
                ]
                .map(String::from)
                .as_slice()
            )
        );
    }
    #[test]
    fn each_sequence_mode_issues_the_expected_command() {
        let steps = [
            [0, 1, 9],
            [2, 1, 9],
            [3, 1, 11],
            [4, 1, 12],
            [5, 2, 13],
            [6, 1, 14],
            [64, 3, 5],
            [65, 0, 6],
        ];
        let calls = crate::transcript::collect(|| sequenced_requests(steps.as_flattened()));
        let old = "3e".repeat(16);
        let other = "3f".repeat(16);
        assert_eq!(
            calls,
            [
                "set-seq 1 1 3 9",
                "set-seq 1 1 3 9",
                "set-seq 1 0 4 11",
                "set-seq 1 3 4 12",
                "set-seq 2 1 3 13",
                "set-seq 1 1 3 10",
                &format!("journal-set {old} 3 1 - 4 5"),
                &format!("journal-set {other} 0 1 - 5 6"),
                "reopened",
            ]
        );
    }
    #[test]
    fn an_older_command_retires_after_two_distinct_receipts() {
        use protocol::sequenced;
        let disk = MemoryStore::new().unwrap();
        let mut db = Database::create_on(disk, [62; 16], Limits::default()).unwrap();
        sequenced::initialize(&db).unwrap();
        for (command, expected) in [
            ("set-seq 1 1 3 9", "committed 4"),
            ("set-seq 1 2 4 7", "committed 5"),
            ("set-seq 1 1 3 9", "retired 1"),
            ("set-seq 1 2 4 7", "committed 5"),
            ("get", "value 5 7"),
        ] {
            assert_eq!(sequenced::handle(&mut db, command), Ok(expected.into()));
        }
        assert_eq!(db.snapshot().revision(), 5);
    }
}
// Observe the actual requests sent by the model. Different requests can
// have identical replies (e.g. two invalid commands). Always forward once.
mod recorder {
    use super::*;
    use weekend_db::Result;
    pub(super) fn handle(db: &mut Database, line: &str) -> Result<String> {
        let result = protocol::handle(db, line);
        crate::transcript::record(|| line.to_owned());
        result
    }
    pub(super) fn ordered(db: &mut Database, line: &str) -> Result<String> {
        let result = protocol::sequenced::handle(db, line);
        crate::transcript::record(|| line.to_owned());
        result
    }
    pub(super) fn admit(db: &Database) -> Result<()> {
        protocol::sequenced::admit(db)?;
        crate::transcript::record(|| "reopened".into());
        Ok(())
    }
}

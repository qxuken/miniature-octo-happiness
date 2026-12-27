#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn both_actors_and_every_command_have_distinct_outcomes() {
        let id = OsStr::new("11111111111111111111111111111111");
        for (actor, expected) in [("a", Some([1; 16])), ("b", Some([2; 16])), ("c", None)] {
            let parsed = protocol::Enrollment::parse(OsStr::new(actor), id);
            assert_eq!(parsed.ok().map(|p| p.actor), expected);
        }
        let e = protocol::Enrollment::new("a", [1; 16]).unwrap();
        let db = Database::new().unwrap();
        let r =
            protocol::StudyReplica::enroll(&db, db.create_collection().unwrap(), e.policy, e.actor)
                .unwrap();
        let revision = db.snapshot().revision();
        let run = |words: &[&str]| protocol::command(words, &db, &r).map_err(|e| e.to_string());
        assert_eq!(
            run(&["components"]),
            Ok(format!("components {revision} a=0 b=0"))
        );
        assert_eq!(run(&["show"]), Ok(format!("state {revision} 0 [] [] []")));
        assert_eq!(
            run(&["practice", "2"]),
            Ok(format!("local {}", revision + 1))
        );
        assert_eq!(
            run(&["edit", "3", "5", "12", "9"]),
            Ok(format!("local {}", revision + 2))
        );
        assert_eq!(
            run(&["unknown"]),
            Err("unknown command (see study-peer --help)".into())
        );
        assert_eq!(
            run(&["components"]),
            Ok(format!("components {} a=7 b=0", revision + 2))
        );
        assert_eq!(
            run(&["show"]),
            Ok(format!("state {} 7 [12] [9] [3]", revision + 2))
        );
    }

    #[test]
    fn only_two_conflicts_allow_a_third_attempt() {
        use std::cell::Cell;
        use weekend_db::Error;
        let e = protocol::Enrollment::new("a", [1; 16]).unwrap();
        let db = Database::new().unwrap();
        let r =
            protocol::StudyReplica::enroll(&db, db.create_collection().unwrap(), e.policy, e.actor)
                .unwrap();
        let before = db.snapshot().revision();
        let calls = Cell::new(0);
        let conflict = protocol::edit(&r, |_, _| {
            calls.set(calls.get() + 1);
            Err(Error::Conflict)
        });
        assert_eq!(conflict, Err(Error::Conflict));
        assert_eq!(calls.get(), 3);
        calls.set(0);
        let unknown = protocol::edit(&r, |_, _| {
            calls.set(calls.get() + 1);
            Err(Error::OutcomeUnknown)
        });
        assert_eq!(unknown, Err(Error::OutcomeUnknown));
        assert_eq!(calls.get(), 1);
        assert_eq!(db.snapshot().revision(), before);
    }
    #[test]
    fn enrollment_identity_and_each_edit_are_verified_separately() {
        // Each 32-byte identity has 7 five-byte protocol chunks. Zero,
        // malformed and nonzero identities share the same actor selector.
        for id in [
            b"00000000000000000000000000000000",
            b"0000000000000000000000000000000g",
            b"0000000000000000000000000000000f",
        ] {
            let checks = v::collect(|| peer_transport(id));
            checks.expect("protocol::Enrollment::parse", 1);
            checks.expect("state.session_limit.values()", 7);
            checks.expect("before,(", 1);
        }
        let steps = [
            [0, 0, 0, 0, 0],
            [1, 0, 9, 0, 0],
            [2, 63, 15, 90, 22],
            [2, 64, 15, 80, 20],
            [3, 0, 0, 0, 0],
            [4, 0, 0, 0, 0],
        ];
        let checks = v::collect(|| peer_transport(steps.as_flattened()));
        checks.expect("result.is_ok(),valid", steps.len());
        checks.expect("state.practice_minutes.total()", steps.len());
        checks.expect("state.completed.iter()", steps.len());
        // Show and three rejected commands leave the revision intact.
        checks.expect("db.snapshot().revision(),before", 4);
    }
    #[test]
    fn nontext_bytes_skip_text_command_but_still_check_the_binary_steps() {
        let bad = v::collect(|| peer_transport(&[0xff]));
        bad.absent("before,(");
        bad.absent("protocol::Enrollment::parse(OsStr::new(actor)");
        #[cfg(unix)]
        bad.expect("protocol::Enrollment::parse(OsStr::new(\"a\")", 1);
        bad.expect("state.completed.iter()", 1);
        let good = v::collect(|| peer_transport(b"practice 17"));
        good.expect("protocol::Enrollment::parse(OsStr::new(actor)", 1);
        good.absent("before,(");
        good.expect("result.is_ok(),valid", 3);
    }

    #[test]
    fn command_kinds_preserve_every_argument_even_when_rejected() {
        let steps = [
            [0, 0, 0, 0, 0],
            [1, 0, 9, 0, 0],
            [2, 63, 15, 90, 22],
            [3, 0, 0, 0, 0],
            [4, 0, 0, 0, 0],
            [255, 0, 0, 0, 0],
        ];
        let calls = crate::transcript::collect(|| peer_transport(steps.as_flattened()));
        assert_eq!(
            calls,
            [
                "show",
                "practice 9",
                "edit 63 15 90 22",
                "practice 18446744073709551616",
                "edit 1 2 3",
                "show"
            ]
        );
    }
    #[test]
    fn review_checks_the_goal_before_writing() {
        let enrollment = protocol::Enrollment::parse(
            OsStr::new("a"),
            OsStr::new("11111111111111111111111111111111"),
        )
        .unwrap();
        assert_eq!(study::review_goal(enrollment.policy), Ok(()));
    }
}

mod recorded {
    use super::*;
    pub(super) fn command(
        words: &[&str],
        db: &Database,
        replica: &protocol::StudyReplica<'_>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let result = protocol::command(words, db, replica);
        crate::transcript::record(|| words.join(" "));
        result
    }
}

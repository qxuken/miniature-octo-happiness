#[cfg(test)]
mod tests_local {
    use super::*;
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

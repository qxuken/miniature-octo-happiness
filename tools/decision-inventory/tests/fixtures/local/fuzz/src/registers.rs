#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn duplicate_offers_preserve_both_register_policies() {
        let steps = [
            [0, 1, 17],
            [1, 1, 19],
            [0, 2, 7],
            [1, 2, 4],
            [6, 0, 0],
            [8, 0, 1],
            [8, 0, 0],
            [11, 0, 0],
            [12, 0, 0],
        ];
        let c = v::collect(|| register_causality(steps.as_flattened()));
        // Delayed offer twice, four exchanges to converge, four to prove stability.
        let deliveries = 2 + 4 + 4;
        c.expect("channel.output.is_empty()", 1);
        c.expect("channel.output.len()", deliveries - 1);
        c.expect("bytes,knowledge.wire", 2 * steps.len() + deliveries + 2);
        c.expect("models[0].values", 2);
    }
    #[test]
    fn delayed_offer_queue_is_bounded_and_ignores_empty_delivery() {
        let mut steps = vec![[8, 0, 0]];
        steps.extend([[6, 0, 0]; 9]);
        steps.push([4, 1, 0]);
        let c = v::collect(|| register_causality(steps.as_flattened()));
        // Eight saved, one with lost reply and eight final exchanges.
        c.expect("db.snapshot().revision(),before", 8 + 1 + 8);
        c.expect("channel.output.is_empty()", 1);
    }

    #[test]
    fn a_lost_reply_reopens_only_the_receiver_before_final_recovery() {
        let commands = [[0, 0, 17], [4, 1, 0], [5, 0, 0], [10, 0, 0]];
        let calls = crate::transcript::collect(|| register_causality(commands.as_flattened()));
        assert_eq!(calls, ["reopen 1", "reopen 0", "reopen 0", "reopen 1"]);
    }
    #[test]
    fn two_unrelated_events_compare_actors_before_either_is_superseded() {
        let events = [0, 1].map(|actor| Event {
            field: 0,
            actor,
            sequence: 1,
            value: 7,
            observed: BTreeSet::new(),
        });
        let mut knowledge = Knowledge::default();
        knowledge.0[0].extend([0, 1]);
        let c = v::collect(|| assert_eq!(knowledge.visible(0, &events), [0, 1]));
        c.expect("events[live[0]].actor", 1);
    }

    #[test]
    fn resolving_fields_does_not_reopen_either_peer_until_final_recovery() {
        let calls = crate::transcript::collect(|| register_causality(&[12, 0, 0]));
        assert_eq!(calls, ["reopen 0", "reopen 1"]);
    }
}

fn reload(databases: &mut [Database; 2], disks: &[SimulatedDisk; 2], actor: usize) {
    reopen(databases, disks, actor);
    crate::transcript::record(|| format!("reopen {actor}"));
}

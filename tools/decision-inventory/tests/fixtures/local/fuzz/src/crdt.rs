#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn every_merge_checks_two_counter_components_and_all_set_bits() {
        let commands = [
            [0, 3],
            [1, 7],
            [2, 0],
            [3, 63],
            [6, 0],
            [8, 0],
            [4, 1],
            [11, 0],
        ];
        let c = v::collect(|| crdt_schedule(commands.as_flattened()));
        // Both replicas after each command and once after final sync.
        let states = 2 * commands.len() + 2;
        c.expect("actual.count.total()", states);
        c.expect("u64::from_le_bytes(*component)", states * 2);
        c.expect("actual.completed.contains(id)", states * 64);
        c.expect("result,iflost", 2 + 4 + 2);
    }

    #[test]
    fn frame_coverage_requires_an_echo_and_corresponding_peer() {
        // Acknowledge the offered five, preserving the remote component.
        let ack = v::collect(|| crdt_frames(&[1, 65, 5]));
        ack.expect("ack.actor", 1);
        ack.expect("ack.policy", 1);
        ack.expect("replica.read().unwrap().total(),5+incoming", 1);
        ack.expect("db.snapshot().revision(),revision", 1);
        // Undo a temporary change to the actor field. Either edit by
        // itself would make this a local offer and prevent acceptance.
        let c = v::collect(|| crdt_frames(&[1, 64, 1, 64, 1]));
        c.expect("replica.read().unwrap().total(),5+incoming", 1);
        c.absent("ack.actor");
        let wrong = v::collect(|| crdt_frames(&[1, 64, 1]));
        wrong.expect("channel.output.is_empty()", 1);
        wrong.absent("ack.actor");
        let empty = v::collect(|| crdt_frames(&[]));
        empty.absent("db.snapshot().revision()");
    }
    #[test]
    fn delayed_frames_stop_at_eight_and_an_empty_delivery_is_a_no_op() {
        let mut steps = vec![[8, 0], [0, 5]];
        steps.extend([[6, 0]; 8]);
        steps.extend([[0, 3], [6, 0], [8, 8]]);
        let c = v::collect(|| crdt_schedule(steps.as_flattened()));
        c.expect("actual.count.total()", 2 * steps.len() + 2);
        c.expect("matches!(replica.push_authenticated", 8 + 4 + 2);
        c.expect("result,iflost", 1 + 4 + 2);
        let empty = v::collect(|| crdt_schedule(&[]));
        empty.absent("actual.count.total()");
        empty.absent("result,iflost");
    }
    #[test]
    fn empty_raw_frame_has_no_offer_or_acknowledgment() {
        let c = v::collect(|| crdt_frames(&[0]));
        // Both push and serve must classify the missing frame as a rejection.
        c.expect("matches!(error,Error::Io", 2);
        c.expect("channel.output.is_empty()", 1);
        c.absent("ack.actor");
    }
    #[test]
    fn the_first_command_increments_only_the_left_counter() {
        let calls = crate::transcript::collect(|| crdt_schedule(&[0, 4]));
        assert_eq!(calls, ["peer 0 total 5", "peer 1 total 0"]);
    }
}

fn sample(db: &Database, index: usize, model: Model) {
    verify(db, index, model);
    crate::transcript::record(|| {
        let total = read(db, index).read().unwrap().count.total();
        format!("peer {index} total {total}")
    });
}

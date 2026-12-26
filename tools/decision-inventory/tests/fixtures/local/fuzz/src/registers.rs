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
}

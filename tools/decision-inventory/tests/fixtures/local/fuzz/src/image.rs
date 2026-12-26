#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn only_in_range_images_are_opened() {
        let bytes = vec![0; RAW_LIMIT + 1];
        let accepted = v::collect(|| open_image_bytes(&bytes[..RAW_LIMIT]));
        accepted.expect("disk.durable_image().unwrap(),input", 1);
        let skipped = v::collect(|| open_image_bytes(&bytes));
        skipped.absent("disk.durable_image().unwrap(),input");
        let empty = v::collect(|| open_structured_image(&[]));
        empty.absent("actual,expected");
    }
    #[test]
    fn paired_edits_restore_a_checked_image_and_single_edits_do_not() {
        // Two matching edits to the header cancel. Omitting the second
        // makes admission fail. Repeat on both packed fixture formats.
        for layout in [10, 250, 251] {
            let input = [layout, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0];
            let good = v::collect(|| open_structured_image(&input));
            good.expect("history(&reopened),expected", 1);
            good.absent("disk.durable_image().unwrap(),input");
            let bad = v::collect(|| open_structured_image(&input[..6]));
            bad.expect("disk.durable_image().unwrap(),input", 1);
            bad.absent("history(&reopened),expected");
        }
    }
    #[test]
    fn lost_even_root_requires_a_missing_witness_before_fallback() {
        for mode in [1, 2] {
            let fallback = v::collect(|| open_structured_image(&[mode, 1]));
            fallback.expect("retained.revision()", 1);
            fallback.expect("actual,expected", 1);
            let corrupt = v::collect(|| open_structured_image(&[mode, 0]));
            corrupt.expect("disk.durable_image().unwrap(),input", 1);
            corrupt.expect("actual,expected", 1);
            corrupt.absent("retained.revision()");
        }
    }
}

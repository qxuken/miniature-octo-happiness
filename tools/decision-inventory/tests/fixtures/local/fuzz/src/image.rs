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
    #[test]
    fn plain_and_packed_layouts_reach_the_reader_verbatim() {
        for (mode, bytes) in [
            (10, fixture_image()),
            (250, packed_fixture(false)),
            (251, packed_fixture(true)),
        ] {
            crate::image_oracle::expect(bytes.to_vec(), || open_structured_image(&[mode]));
        }
    }
    #[test]
    fn wiping_the_slot_and_invalidating_its_checksum_have_distinct_images() {
        let mut wiped = fixture_image().to_vec();
        wiped[REGION..2 * REGION].fill(0);
        crate::image_oracle::expect(wiped, || open_structured_image(&[1]));
        let mut damaged = fixture_image().to_vec();
        damaged[REGION + 64] ^= 1;
        crate::image_oracle::expect(damaged, || open_structured_image(&[2]));
    }
    #[test]
    fn rechecksumming_a_clean_slot_or_graph_region_preserves_every_byte() {
        // A zero XOR leaves the fixture's original checksum valid. Writing
        // a new checksum anywhere else would change the supplied bytes.
        for index in [1, 5] {
            let expected = fixture_image().to_vec();
            crate::image_oracle::expect(expected, || {
                open_structured_image(&[10, index, 0, 0, 0, 1])
            });
        }
    }
}

fn record_image(input: &[u8]) -> Result<Database> {
    let result = checked_open(input);
    crate::image_oracle::observed(input);
    result
}

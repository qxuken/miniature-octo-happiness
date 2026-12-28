// Exercise only the safe decision before delegation to Global. No memory
// allocation, pointer construction, growth or free is requested here.
#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn safe_request_table() {
        let allocator = TestAllocator::default();
        let layout = Layout::new::<u64>();
        let check = || allocator.check(layout).is_ok();
        assert!(check());
        let (outcomes, requests) = allocator.count_with_refusal(1, || [check(), check(), check()]);
        assert_eq!(outcomes, [true, false, false]);
        assert_eq!(requests, 3);
        allocator.fail_next();
        assert!(!check());
        assert!(check());
        assert_eq!(allocator.requests(), 6);
        assert_eq!(allocator.last_request_size(), 8);
        assert_eq!(allocator.live(), 0);
        assert_eq!(allocator.live_bytes(), 0);
    }
}

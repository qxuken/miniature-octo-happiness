#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn clones_defer_destruction_to_the_final_drop() {
        loom::model(|| {
            let owner = SharedModel {
                refs: AtomicUsize::new(1),
                visits: [AtomicUsize::new(0), AtomicUsize::new(0)],
                release_order: Ordering::AcqRel,
                destroyed: AtomicUsize::new(0),
            };
            owner.clone_owner();
            owner.visits[0].store(1, Ordering::Relaxed);
            owner.drop_owner();
            assert_eq!(owner.refs.load(Ordering::Relaxed), 1);
            assert_eq!(owner.destroyed.load(Ordering::Relaxed), 0);
            owner.visits[1].store(1, Ordering::Relaxed);
            owner.drop_owner();
            assert_eq!(owner.refs.load(Ordering::Relaxed), 0);
            assert_eq!(owner.destroyed.load(Ordering::Relaxed), 1);
        });
    }
}

#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn shared_release() {
        main();
    }

    #[test]
    fn relaxed_release_fails_visibility_check() {
        MODE.set(Some("--broken-shared-release"));
        let failure = std::panic::catch_unwind(main).err();
        let diagnostic = failure.as_ref().and_then(|p| p.downcast_ref::<String>());
        assert!(diagnostic.is_some_and(|s| s.contains("final owner must observe earlier owners")));
    }

    #[test]
    fn dispatch_rollback_control() {
        MODE.set(Some("--broken-ffi-rollback"));
        let failure = std::panic::catch_unwind(main).err();
        let diagnostic = failure.as_ref().and_then(|p| p.downcast_ref::<String>());
        assert!(diagnostic.is_some_and(|s| {
            s.contains("only successful handle reservations may survive quiescence")
        }));
    }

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

#[cfg(test)]
thread_local! {
    static MODE: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
#[cfg(test)]
fn model_args() -> impl Iterator<Item = String> {
    std::iter::once("ownership")
        .chain(MODE.take())
        .map(str::to_owned)
}

// A split reservation and a CAS have the same result in a serial history.
// Record only the successful, unconditional stores of the negative control.
#[cfg(test)]
use tests_local::Stores;
#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn refund_and_release_after_quiescence() {
        // Exercise the successful and saturated paths under the real model.
        check(1, Control::None);
        check(usize::MAX, Control::None);
    }
    thread_local! { static WRITTEN: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) }; }

    pub(super) trait Stores {
        fn write(&self, n: usize, ordering: Ordering);
    }
    impl Stores for AtomicUsize {
        fn write(&self, n: usize, ordering: Ordering) {
            self.store(n, ordering);
            assert_eq!(ordering, Ordering::Relaxed);
            assert_eq!(WRITTEN.replace(Some(n)), None);
        }
    }

    #[test]
    fn only_a_split_reservation_stores_directly_and_neither_path_wraps() {
        loom::model(|| {
            for control in [Control::None, Control::SkipRollback, Control::LoadStore] {
                let handles = AtomicUsize::new(usize::MAX - 1);
                assert!(reserve(&handles, control));
                assert_eq!(handles.load(Ordering::Acquire), usize::MAX);
                assert_eq!(
                    WRITTEN.take(),
                    (control == Control::LoadStore).then_some(usize::MAX)
                );
                assert!(!reserve(&handles, control));
                assert_eq!(handles.load(Ordering::Acquire), usize::MAX);
                assert_eq!(WRITTEN.take(), None);
            }
        });
    }
}

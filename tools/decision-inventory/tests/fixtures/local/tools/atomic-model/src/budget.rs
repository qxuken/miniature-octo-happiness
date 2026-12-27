// Keep the real Loom counters. A serial call can still distinguish an
// unconditional store from fetch_update, and a peak sample from a peak update.
#[cfg(test)]
use tests_local::Stores;
#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn competing_reservations() {
        main();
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
    fn admission_allows_exact_cap_and_preserves_both_counts_on_refusal() {
        loom::model(|| {
            for split in [false, true] {
                let budget = Budget {
                    used: AtomicUsize::new(4),
                    peak: AtomicUsize::new(4),
                    broken_admission: split,
                    broken_sampling: false,
                };
                assert!(budget.admit(4));
                assert_eq!(budget.usage(), (8, 8));
                assert_eq!(WRITTEN.take(), split.then_some(8));
                for request in [1, usize::MAX] {
                    assert!(!budget.admit(request));
                    assert_eq!(budget.usage(), (8, 8));
                    assert_eq!(WRITTEN.take(), None);
                }
                budget.release(8);
                assert_eq!(budget.usage(), (0, 8));
            }
        });
    }

    #[test]
    fn sampling_in_the_cas_to_peak_window_retains_the_observation_after_release() {
        loom::model(|| {
            for broken_sampling in [false, true] {
                let budget = Budget {
                    used: AtomicUsize::new(8),
                    peak: AtomicUsize::new(4),
                    broken_admission: false,
                    broken_sampling,
                };
                assert_eq!(budget.usage(), (8, 8));
                budget.release(4);
                assert_eq!(
                    budget.usage(),
                    if broken_sampling { (4, 4) } else { (4, 8) }
                );
            }
        });
    }
}

#[cfg(test)]
fn model_args() -> impl Iterator<Item = String> {
    std::iter::once("budget".to_owned())
}

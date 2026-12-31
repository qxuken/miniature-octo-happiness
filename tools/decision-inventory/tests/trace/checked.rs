// Only in disposable oracle calls. Forward the original assertion once,
// recording its expression after a successful comparison. The input fixture
// specifies the expected number of reads or deliveries independently.
// No access to mutation selectors, site IDs, or control outcomes.
mod v {
    use std::cell::RefCell;
    thread_local! {static LOG:RefCell<Option<Vec<&'static str>>> = const { RefCell::new(None) };}
    pub(super) fn passed(expression: &'static str) {
        LOG.with_borrow_mut(|log| {
            if let Some(checks) = log {
                checks.push(expression);
            }
        })
    }
    pub(super) fn collect(operation: impl FnOnce()) -> Checks {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                LOG.take();
            }
        }
        assert!(LOG.replace(Some(vec![])).is_none());
        let _reset = Reset;
        operation();
        Checks(LOG.take().unwrap())
    }
    pub(super) struct Checks(Vec<&'static str>);
    impl Checks {
        pub(super) fn expect(&self, expression: &str, count: usize) {
            assert!(count > 0);
            self.check(expression, count);
        }
        #[allow(dead_code)]
        pub(super) fn absent(&self, expression: &str) {
            self.check(expression, 0);
        }
        fn check(&self, expression: &str, count: usize) {
            assert!(!expression.is_empty());
            let hits = self
                .0
                .iter()
                .filter(|check| {
                    check
                        .split_whitespace()
                        .collect::<String>()
                        .starts_with(expression)
                })
                .count();
            assert_eq!(hits, count, "successful checks beginning with {expression}");
        }
    }
    macro_rules! eq {
        ($($args:tt)*) => {{
            ::std::assert_eq!($($args)*);
            v::passed(stringify!($($args)*));
        }}
    }
    #[allow(unused_macros)]
    macro_rules! ok {
        // As in diagnostics.rs, preserve the assertion prefix when a
        // custom message would otherwise replace the entire diagnostic.
        ($condition:expr, $message:literal $(, $($args:tt)*)?) => {{
            ::std::assert!(
                $condition,
                "assertion failed: {}",
                ::std::format_args!($message $(, $($args)*)?)
            );
            v::passed(stringify!($condition, $message $(, $($args)*)?));
        }};
        ($($args:tt)*) => {{
            ::std::assert!($($args)*);
            v::passed(stringify!($($args)*));
        }}
    }
    #[allow(unused_macros)]
    macro_rules! ne {
        ($($args:tt)*) => {{
            ::std::assert_ne!($($args)*);
            v::passed(stringify!($($args)*));
        }}
    }
    #[allow(unused_imports)]
    pub(super) use {eq, ne, ok};
}

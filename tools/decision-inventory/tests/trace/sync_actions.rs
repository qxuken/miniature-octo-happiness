// The source loop still owns each join or permit send. The fixture keeps a
// cleanup obligation per item, including unvisited items on prefix unwind.
// Build guards only when iteration begins, after any required releases.
#[cfg(all(test, unix))]
mod completion {
    pub(crate) trait Cleanup {
        fn cleanup(self);
    }
    pub(crate) struct Set<T>(Vec<T>);
    impl<T> FromIterator<T> for Set<T> {
        fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
            Self(iter.into_iter().collect())
        }
    }
    #[allow(dead_code)]
    impl<T> Set<T> {
        pub(crate) fn new() -> Self {
            Self(Vec::new())
        }
        pub(crate) fn push(&mut self, item: T) {
            self.0.push(item)
        }
    }
    pub(crate) struct Pending<T: Cleanup>(Option<T>);
    impl<T: Cleanup> Pending<T> {
        pub(crate) fn take(mut self) -> T {
            self.0.take().unwrap()
        }
    }
    impl<T: Cleanup> Drop for Pending<T> {
        fn drop(&mut self) {
            if let Some(item) = self.0.take() {
                item.cleanup()
            }
        }
    }
    impl<T: Cleanup> IntoIterator for Set<T> {
        type Item = Pending<T>;
        type IntoIter = std::vec::IntoIter<Self::Item>;
        fn into_iter(self) -> Self::IntoIter {
            self.0
                .into_iter()
                .map(|item| Pending(Some(item)))
                .collect::<Vec<_>>()
                .into_iter()
        }
    }
}
#[cfg(all(test, unix))]
use completion::{Cleanup, Pending, Set};

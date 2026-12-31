// The same Schedule source is compiled for each comparator and xtask.
// Only the named unit test has a clock script. Exhausting the small list
// fails immediately instead of letting a wrong branch spin indefinitely.
#[cfg(all(test, unix))]
mod timer {
    use super::*;
    use std::cell::RefCell;
    thread_local! {
        pub(super) static READS:RefCell<Option<std::vec::IntoIter<Duration>>>=const{RefCell::new(None)};
        pub(super) static SLEEPS:RefCell<Vec<Duration>>=const{RefCell::new(vec![])};
    }
    pub(super) fn elapsed(schedule: &Schedule) -> Duration {
        READS.with_borrow_mut(|times| match times {
            Some(times) => times.next().expect("unexpected poll after deadline"),
            None => schedule.start.elapsed(),
        })
    }
    pub(super) fn sleep(delay: Duration) {
        if READS.with_borrow(Option::is_some) {
            SLEEPS.with_borrow_mut(|delays| delays.push(delay));
        } else {
            thread::sleep(delay);
        }
    }
}

#[cfg(all(test, unix))]
mod tests_local {
    use super::*;
    #[test]
    fn delays_only_before_the_deadline() {
        let schedule = Schedule::new(1000);
        let script = [250, 1000, 1001, 2250, 3000, 3001].map(Duration::from_micros);
        timer::READS.set(Some(script.to_vec().into_iter()));
        assert_eq!(schedule.begin(2), 1_000_000);
        assert_eq!(timer::SLEEPS.take(), [Duration::from_micros(750)]);
        assert_eq!(schedule.finish(), 1_001_000);
        assert_eq!(schedule.begin(3), 2_250_000);
        assert_eq!(schedule.begin(4), 3_000_000);
        assert_eq!(schedule.finish(), 3_001_000);
        assert!(timer::SLEEPS.take().is_empty());
        assert_eq!(timer::READS.take().unwrap().len(), 0);
    }
}

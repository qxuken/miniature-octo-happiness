#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn packed_images_distinguish_capacity_and_history() {
        for (extended, mib) in [(false, 64), (true, 256)] {
            let disk = SimulatedDisk::from_image(packed_fixture(extended)).unwrap();
            let db = Database::open_on(disk, Limits::default()).unwrap();
            assert_eq!(db.storage_space().unwrap().capacity_bytes, mib << 20);
            assert_eq!(db.retained_ids().unwrap(), [1]);
            let collection = db.collection_id(1);
            let old = db.retained_snapshot(1).unwrap();
            for (view, revision, byte) in [(old, 2, 23), (db.snapshot(), 4, 63)] {
                assert_eq!(view.revision(), revision);
                let value = view.get(collection, b"blob").unwrap();
                assert!(value.is_some());
                assert_eq!(value.unwrap().as_bytes().unwrap(), &[byte; 8192]);
            }
        }
    }
}

// A fixture observes only calls issued by its own thread. The original
// implementation still performs every operation and supplies its result.
mod transcript {
    use std::cell::RefCell;
    use weekend_db::storage::{Crash, Fault, SimulatedDisk};
    thread_local! {static CALLS: RefCell<Option<Vec<String>>>=const{RefCell::new(None)};}
    pub(super) fn collect(operation: impl FnOnce()) -> Vec<String> {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                CALLS.take();
            }
        }
        assert!(CALLS.replace(Some(vec![])).is_none());
        let _reset = Reset;
        operation();
        CALLS.take().unwrap()
    }
    pub(super) fn record(call: impl FnOnce() -> String) {
        CALLS.with_borrow_mut(|out| {
            if let Some(events) = out {
                events.push(call());
            }
        });
    }
    pub(super) trait ObservedDisk {
        fn set(&self, step: usize, fault: Fault);
        fn reset(&self, policy: Crash) -> weekend_db::Result<()>;
    }
    impl ObservedDisk for SimulatedDisk {
        fn set(&self, step: usize, fault: Fault) {
            self.arm(step, fault);
            record(|| format!("arm {step} {fault:?}"));
        }
        fn reset(&self, policy: Crash) -> weekend_db::Result<()> {
            let result = self.crash(policy);
            record(|| format!("crash {policy:?}"));
            result
        }
    }
}

// A dropped witness, an appended tail and an unmodified image can all
// reopen to the same records. Compare the actual reopen input byte for
// byte, independently of whether the reader recovered those records.
mod image_oracle {
    use std::cell::RefCell;
    thread_local! {static EXPECTED:RefCell<Option<Vec<u8>>>=const{RefCell::new(None)};}
    pub(super) fn expect(image: Vec<u8>, operation: impl FnOnce()) {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                EXPECTED.take();
            }
        }
        assert!(EXPECTED.replace(Some(image)).is_none());
        let _reset = Reset;
        let calls = super::transcript::collect(operation);
        assert_eq!(calls, ["open"]);
    }
    pub(super) fn observed(input: &[u8]) {
        EXPECTED.with_borrow(|expected| {
            if let Some(bytes) = expected {
                assert_eq!(input.len(), bytes.len());
                assert!(input == bytes);
                super::transcript::record(|| "open".into());
            }
        });
    }
}

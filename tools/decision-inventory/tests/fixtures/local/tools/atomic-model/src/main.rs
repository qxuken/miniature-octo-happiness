#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn shared_release() {
        #[cfg(unix)]
        JOINS.set(Some((0, 0)));
        main();
        #[cfg(unix)]
        {
            let (explicit, cleanup) = JOINS.take().unwrap();
            assert!(explicit > 0);
            assert_eq!(cleanup, 0);
        }
    }

    #[test]
    fn relaxed_release_fails_visibility_check() {
        MODE.set(Some("--broken-shared-release"));
        let failure = std::panic::catch_unwind(main).err();
        let diagnostic = failure.as_ref().and_then(|p| p.downcast_ref::<String>());
        assert!(diagnostic.is_some_and(|s| s.contains("final owner must observe earlier owners")));
    }

    #[test]
    fn dispatch_handle_mode() {
        MODE.set(Some("--ffi-handles"));
        main();
        assert_eq!(HANDLES_COMPLETED.take(), Some(true));
    }

    #[test]
    fn dispatch_reservation_control() {
        MODE.set(Some("--broken-ffi-reservation"));
        let failure = std::panic::catch_unwind(main).err();
        let diagnostic = failure.as_ref().and_then(|p| p.downcast_ref::<String>());
        assert!(
            diagnostic.is_some_and(
                |s| s.contains("only successful handle reservations may survive quiescence")
            ),
            "{diagnostic:?}"
        );
        assert_eq!(HANDLES_COMPLETED.take(), None);
    }

    #[test]
    fn dispatch_unknown_mode() {
        MODE.set(Some("--other"));
        let failure = std::panic::catch_unwind(main).err();
        assert_eq!(
            failure
                .as_ref()
                .and_then(|e| e.downcast_ref::<String>())
                .map(String::as_str),
            Some("unknown ownership model mode: --other")
        );
        assert_eq!(HANDLES_COMPLETED.take(), None);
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

// Distinguish a completed FFI check from an early return at dispatch.
// The original model and all worker joins run before we publish the result.
#[cfg(test)]
thread_local! {
    static HANDLES_COMPLETED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}
#[cfg(test)]
fn handles(control: ffi::Control) {
    ffi::run(control);
    HANDLES_COMPLETED.set(Some(control == ffi::Control::None));
}

#[cfg(all(test, unix))]
thread_local! {
    static JOINS:std::cell::Cell<Option<(usize,usize)>>=const{std::cell::Cell::new(None)};
}
#[cfg(all(test, unix))]
impl Cleanup for loom::thread::JoinHandle<()> {
    fn cleanup(self) {
        // The intentional relaxed-order failure is a separate model which
        // already panics inside Loom. Never re-enter its scheduler on panic.
        if let Some((explicit, cleanup)) = JOINS.get() {
            let _ = self.join();
            JOINS.set(Some((explicit, cleanup + 1)));
        }
    }
}
#[cfg(all(test, unix))]
impl Pending<loom::thread::JoinHandle<()>> {
    fn join(self) -> std::thread::Result<()> {
        self.take().join()?;
        if let Some((explicit, cleanup)) = JOINS.get() {
            JOINS.set(Some((explicit + 1, cleanup)));
        }
        Ok(())
    }
}

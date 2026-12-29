// Equal-width names in the disposable allocator keep every ? in place.
type N = AtomicUsize;
type Rig = Option<Arena>;
type Block = Result<NonNull<[u8]>, AllocError>;

// A single aligned allocation owned for the fixture's entire lifetime.
// Neither a successful growth nor a dropped result can move or free it.
struct Arena {
    storage: std::sync::atomic::AtomicPtr<[u64; 2]>,
    refused: std::sync::atomic::AtomicBool,
    busy: std::sync::atomic::AtomicBool,
    calls: N,
    frees: N,
}

impl Arena {
    fn new() -> Self {
        Self {
            storage: Box::into_raw(Box::new([0; 2])).into(),
            refused: false.into(),
            busy: false.into(),
            calls: 0.into(),
            frees: 0.into(),
        }
    }
    fn address(&self) -> NonNull<u8> {
        NonNull::new(self.storage.load(Ordering::Relaxed))
            .unwrap()
            .cast()
    }
    fn request(&self, old: Option<NonNull<u8>>, layout: Layout) -> Block {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if self.refused.swap(false, Ordering::Relaxed) {
            return Err(AllocError);
        }
        if let Some(ptr) = old {
            assert!(self.busy.load(Ordering::Relaxed));
            assert_eq!(ptr, self.address());
            assert_eq!(layout, Layout::new::<[u64; 2]>());
        } else if layout != Layout::new::<u64>() || self.busy.swap(true, Ordering::Relaxed) {
            return Err(AllocError);
        }
        Ok(NonNull::slice_from_raw_parts(self.address(), layout.size()))
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        // SAFETY: storage never changes and the original Box is consumed
        // only here. The fixture retains no block outside the owner.
        unsafe { drop(Box::from_raw(*self.storage.get_mut())) }
    }
}

impl TestAllocator {
    fn d_allocate(&self, layout: Layout) -> Block {
        match &self.rig {
            Some(arena) => arena.request(None, layout),
            None => Global.allocate(layout),
        }
    }
    unsafe fn d_grow(&self, ptr: NonNull<u8>, old: Layout, new: Layout) -> Block {
        match &self.rig {
            Some(arena) => {
                assert_eq!(old, Layout::new::<u64>());
                arena.request(Some(ptr), new)
            }
            // SAFETY: the allocator never switches delegates.
            None => unsafe { Global.grow(ptr, old, new) },
        }
    }
    unsafe fn d_deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        if let Some(arena) = &self.rig {
            assert_eq!(ptr, arena.address());
            assert_eq!(layout.size(), self.live_bytes());
            assert!(arena.busy.swap(false, Ordering::Relaxed));
            arena.frees.fetch_add(1, Ordering::Relaxed);
        } else {
            // SAFETY: only allocations from Global can reach this arm.
            unsafe { Global.deallocate(ptr, layout) }
        }
    }
    #[allow(dead_code)] // assertion replay only
    fn d_trial<T>(
        &self,
        call: impl Fn() -> Result<T, AllocError>,
        selected: impl Fn(usize) -> bool,
    ) -> Result<T, AllocError> {
        if self.rig.is_none() {
            return call();
        }
        match call() {
            Ok(_) if selected(0) => Err(AllocError),
            Err(_) if selected(1) => call(),
            result => result,
        }
    }
}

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

    #[derive(Clone, Copy, PartialEq)]
    enum Refusal {
        Check,
        Delegate,
        None,
    }

    fn attempt(grow: bool, refusal: Refusal) {
        let allocator = TestAllocator {
            rig: Some(Arena::new()),
            ..Default::default()
        };
        let arena = allocator.rig.as_ref().unwrap();
        let small = Layout::new::<u64>();
        let big = Layout::new::<[u64; 2]>();
        let original = grow.then(|| {
            let ptr = allocator.allocate(small).unwrap().cast::<u64>();
            // SAFETY: freshly allocated, aligned and exactly one word.
            unsafe { ptr.write(17) };
            ptr.cast::<u8>()
        });
        match refusal {
            Refusal::Check => allocator.fail_next(),
            Refusal::Delegate => arena.refused.store(true, Ordering::Relaxed),
            Refusal::None => {}
        }
        let requested = if grow { big } else { small };
        let result = match original {
            // SAFETY: the live word came from this allocator with layout
            // small and big preserves alignment and increases capacity.
            Some(ptr) => unsafe { allocator.grow(ptr, small, big) },
            None => allocator.allocate(small),
        };
        let live = match result {
            Ok(block) => {
                assert_eq!(block.len(), requested.size());
                Some((block.cast::<u8>(), requested))
            }
            Err(_) => original.map(|ptr| (ptr, small)),
        };
        let counts = (allocator.live(), allocator.live_bytes());
        if let Some((ptr, layout)) = live {
            assert_eq!(ptr, arena.address());
            if grow {
                // SAFETY: failure retained the initialized old block, while
                // success preserved its initialized prefix in place.
                assert_eq!(unsafe { ptr.cast::<u64>().read() }, 17);
            }
            // SAFETY: exactly the block still owned after the request.
            unsafe { allocator.deallocate(ptr, layout) };
        }
        let ok = refusal == Refusal::None;
        assert_eq!(result.is_ok(), ok);
        assert_eq!(allocator.requests(), usize::from(grow) + 1);
        assert_eq!(allocator.last_request_size(), requested.size());
        assert_eq!(
            arena.calls.load(Ordering::Relaxed),
            usize::from(grow) + usize::from(refusal != Refusal::Check)
        );
        assert_eq!(arena.frees.load(Ordering::Relaxed), usize::from(grow || ok));
        assert_eq!(
            counts,
            if ok {
                (1, requested.size())
            } else if grow {
                (1, small.size())
            } else {
                (0, 0)
            }
        );
        assert_eq!((allocator.live(), allocator.live_bytes()), (0, 0));
    }

    #[test]
    fn allocation_checks_both_refusals_before_publication() {
        for refusal in [Refusal::Check, Refusal::Delegate, Refusal::None] {
            attempt(false, refusal);
        }
    }

    #[test]
    fn growth_checks_both_refusals_and_retains_the_block() {
        for refusal in [Refusal::Check, Refusal::Delegate, Refusal::None] {
            attempt(true, refusal);
        }
    }

    #[test]
    fn ordinary_delegation_cannot_activate_a_control() {
        let ordinary = TestAllocator::default();
        let selected = |_| panic!("selection must be inert");
        assert_eq!(ordinary.d_trial(|| Ok(()), selected), Ok(()));
        assert_eq!(
            ordinary.d_trial(|| Err::<(), _>(AllocError), selected),
            Err(AllocError)
        );
    }
}

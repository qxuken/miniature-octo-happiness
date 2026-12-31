// Rust-side packaging model only. These inputs never cross a loader
// boundary and say nothing about which library a consumer links.
#[cfg(test)]
mod tests_local {
    use super::*;

    // Every call uses live borrowed inputs and a separate writable slot.
    // Reclaim each owned result before checking its status, even on a
    // failed expectation in a disposable replay.
    fn call(expected: i32, f: impl FnOnce(*mut *mut Value) -> i32) -> Option<Box<Value>> {
        let mut out = ptr::null_mut();
        let status = f(&mut out);
        // SAFETY: a non-null slot returned by these constructors is a
        // fresh Box::into_raw allocation. No other owner consumes it.
        let value = (!out.is_null()).then(|| unsafe { Box::from_raw(out) });
        assert_eq!(status, expected);
        assert_eq!(value.is_some(), expected == OK);
        value
    }
    fn owner() -> Db {
        Db {
            owner: Rc::new(Owner {
                handles: Cell::new(0),
            }),
        }
    }

    #[test]
    fn read_sizes_busy_close_and_release_obey_the_handle_contract() {
        // SAFETY: all non-null inputs and output slots are separate live
        // objects. Each owned handle is retired once, after its final use.
        unsafe {
            let mut db = ptr::null_mut();
            assert_eq!(wp_open(ptr::null_mut()), INVALID);
            assert_eq!(wp_close(ptr::null_mut()), INVALID);
            assert_eq!(wp_open(&mut db), OK);
            let bytes = b"x\0z";
            let mut value = ptr::null_mut();
            assert_eq!(wp_make(db, 1, bytes.as_ptr(), bytes.len(), &mut value), OK);
            assert_eq!(wp_close(db), BUSY);
            let mut required = usize::MAX;
            assert_eq!(
                wp_read_bytes(value, ptr::null_mut(), 0, ptr::null_mut()),
                INVALID
            );
            for (input, capacity, status, size) in [
                (ptr::null(), 0, INVALID, 0),
                (value.cast_const(), 1, INVALID, 0),
                (value.cast_const(), 0, BUFFER, bytes.len()),
            ] {
                required = usize::MAX;
                assert_eq!(
                    wp_read_bytes(input, ptr::null_mut(), capacity, &mut required),
                    status
                );
                assert_eq!(required, size);
            }
            for capacity in [0, 2, 3, 4] {
                let mut out = [0xa5; 4];
                let result = wp_read_bytes(value, out.as_mut_ptr(), capacity, &mut required);
                assert_eq!(required, bytes.len());
                if capacity < bytes.len() {
                    assert_eq!(result, BUFFER);
                    assert_eq!(out, [0xa5; 4]);
                } else {
                    assert_eq!(result, OK);
                    assert_eq!(out, [b'x', 0, b'z', 0xa5]);
                }
            }
            wp_release(value);
            wp_release(ptr::null_mut());
            assert_eq!(wp_close(db), OK);
        }
    }

    #[test]
    fn empty_keys_and_empty_bytes_have_distinct_null_and_length_rules() {
        let mut db = owner();
        let map = make(&mut db, 2, b"", OK).unwrap();
        let too_long = vec![0; MAX_BYTES + 1];
        make(&mut db, 1, &too_long, LIMIT);
        // SAFETY: the declarations accept nulls as checked inputs. Every
        // positive-length, non-null input has its full backing allocation.
        unsafe {
            call(INVALID, |out| wp_make(&mut db, 1, ptr::null(), 1, out));
            let empty = call(OK, |out| wp_make(&mut db, 1, ptr::null(), 0, out)).unwrap();
            call(INVALID, |out| {
                wp_map_set(&*map, ptr::null(), 1, &*empty, out)
            });
            call(INVALID, |out| wp_map_get(&*map, ptr::null(), 1, out));
            let next = call(OK, |out| wp_map_set(&*map, ptr::null(), 0, &*empty, out)).unwrap();
            let got = call(OK, |out| wp_map_get(&*next, ptr::null(), 0, out)).unwrap();
            let mut len = usize::MAX;
            assert_eq!(wp_read_bytes(&*got, ptr::null_mut(), 0, &mut len), OK);
            assert_eq!(len, 0);
            assert_eq!(wp_read_bytes(&*map, ptr::null_mut(), 0, &mut len), TYPE);
            assert_eq!(len, 0);
        }
    }
    fn make(db: &mut Db, kind: i32, bytes: &[u8], status: i32) -> Option<Box<Value>> {
        call(status, |out| unsafe {
            wp_make(db, kind, bytes.as_ptr(), bytes.len(), out)
        })
    }
    fn shape(value: &Value) -> u8 {
        match value.node.data {
            Data::Bytes(_) => 1,
            Data::Map(_) => 2,
            Data::List(_) => 3,
        }
    }
    #[test]
    fn kinds_and_clones_track_every_live_handle() {
        let mut db = owner();
        // Null handles are defined error inputs. Byte buffers, even
        // when empty, are backed by a non-null slice.
        call(INVALID, |out| unsafe {
            wp_make(ptr::null_mut(), 1, b"".as_ptr(), 0, out)
        });
        call(INVALID, |out| unsafe { wp_clone(ptr::null(), out) });
        make(&mut db, 4, b"", INVALID);
        make(&mut db, 2, b"x", INVALID);
        make(&mut db, 3, b"x", INVALID);
        for (kind, bytes) in [(1, b"value".as_slice()), (2, b""), (3, b"")] {
            let v = make(&mut db, kind, bytes, OK).unwrap();
            assert_eq!(shape(&v), kind as u8);
            if let Data::Bytes(data) = &v.node.data {
                assert_eq!(data, bytes);
            }
            let other = call(OK, |out| unsafe { wp_clone(&*v, out) }).unwrap();
            assert!(Rc::ptr_eq(&v.node, &other.node));
            assert_eq!(db.owner.handles.get(), 2);
            drop(v);
            assert_eq!(shape(&other), kind as u8);
        }
        assert_eq!(db.owner.handles.get(), 0);
    }

    fn set(map: &Value, key: &[u8], value: &Value, expected: i32) -> Option<Box<Value>> {
        call(expected, |out| unsafe {
            wp_map_set(map, key.as_ptr(), key.len(), value, out)
        })
    }
    fn get(map: &Value, key: &[u8], expected: i32) -> Option<Box<Value>> {
        call(expected, |out| unsafe {
            wp_map_get(map, key.as_ptr(), key.len(), out)
        })
    }
    fn push(list: &Value, value: &Value, expected: i32) -> Option<Box<Value>> {
        call(expected, |out| unsafe { wp_list_push(list, value, out) })
    }
    #[test]
    fn maps_preserve_old_keys_and_distinguish_replacement_at_capacity() {
        let mut db = owner();
        let original = make(&mut db, 2, b"", OK).unwrap();
        let one = make(&mut db, 1, b"one", OK).unwrap();
        let two = make(&mut db, 1, b"two", OK).unwrap();
        let foreign = make(&mut owner(), 1, b"two", OK).unwrap();
        let key = b"test";
        call(INVALID, |out| unsafe {
            wp_map_get(ptr::null(), key.as_ptr(), key.len(), out)
        });
        call(INVALID, |out| unsafe {
            wp_map_set(&*original, key.as_ptr(), key.len(), ptr::null(), out)
        });
        get(&one, key, TYPE);
        set(&one, key, &two, TYPE);
        set(&original, key, &foreign, INVALID);
        let added = set(&original, key, &one, OK).unwrap();
        get(&original, key, NOT_FOUND);
        let changed = set(&added, key, &two, OK).unwrap();
        for (map, item) in [(&added, &one), (&changed, &two)] {
            let result = get(map, key, OK).unwrap();
            assert!(Rc::ptr_eq(&item.node, &result.node));
            let Data::Map(entries) = &map.node.data else {
                unreachable!()
            };
            assert_eq!(entries.len(), 1);
        }
        // Preassemble the full input to keep the fixture linear.
        let mut full = make(&mut db, 2, b"", OK).unwrap();
        let node = Rc::get_mut(&mut full.node).unwrap();
        node.data = Data::Map(
            (0..MAX_ENTRIES)
                .map(|i| (i.to_le_bytes().to_vec(), one.node.clone()))
                .collect(),
        );
        node.depth = 2;
        set(&full, key, &two, LIMIT);
        let updated = set(&full, &0usize.to_le_bytes(), &two, OK).unwrap();
        assert!(Rc::ptr_eq(
            &get(&updated, &0usize.to_le_bytes(), OK).unwrap().node,
            &two.node
        ));
    }
    #[test]
    fn lists_distinguish_bounds_ownership_depth_and_width() {
        let mut db = owner();
        let empty = make(&mut db, 3, b"", OK).unwrap();
        let item = make(&mut db, 1, b"one", OK).unwrap();
        let foreign = make(&mut owner(), 1, b"one", OK).unwrap();
        push(&empty, &foreign, INVALID);
        push(&item, &empty, TYPE);
        call(INVALID, |out| unsafe {
            wp_list_push(&*empty, ptr::null(), out)
        });
        call(INVALID, |out| unsafe { wp_list_get(ptr::null(), 0, out) });
        call(TYPE, |out| unsafe { wp_list_get(&*item, 0, out) });
        let first = push(&empty, &item, OK).unwrap();
        call(BOUNDS, |out| unsafe { wp_list_get(&*empty, 0, out) });
        let value = call(OK, |out| unsafe { wp_list_get(&*first, 0, out) }).unwrap();
        assert!(Rc::ptr_eq(&value.node, &item.node));
        let mut deep = first;
        for depth in 3..=MAX_DEPTH {
            deep = push(&empty, &deep, OK).unwrap();
            assert_eq!(deep.node.depth, depth);
        }
        push(&empty, &deep, LIMIT);
        let map = make(&mut db, 2, b"", OK).unwrap();
        set(&map, b"deep", &deep, LIMIT);
        let mut full = make(&mut db, 3, b"", OK).unwrap();
        let node = Rc::get_mut(&mut full.node).unwrap();
        node.data = Data::List(vec![item.node.clone(); MAX_ENTRIES]);
        node.depth = 2;
        push(&full, &item, LIMIT);
    }

    #[test]
    fn valid_slots_and_saturated_handle_count() {
        let mut db = owner();
        let payload = b"slot";
        let mut slot = 1u8;
        let mut out = &mut slot as *mut u8;
        // SAFETY: output clears a separate writable pointer slot. The
        // nonempty slice is live. The null error path cannot form a slice.
        unsafe {
            assert_eq!(output(&mut out), Ok(()));
            assert!(out.is_null());
            assert_eq!(input(payload.as_ptr(), payload.len()), Ok(&payload[..]));
            assert_eq!(input(ptr::null(), 1), Err(INVALID));
        }
        let first = make(&mut db, 1, payload, OK).unwrap();
        assert_eq!(db.owner.handles.get(), 1);
        drop(first);
        assert_eq!(db.owner.handles.get(), 0);
        // Seed the private counter directly to exercise checked_add overflow.
        db.owner.handles.set(usize::MAX);
        make(&mut db, 1, payload, LIMIT);
        assert_eq!(db.owner.handles.get(), usize::MAX);
    }

    #[test]
    fn last_release_and_close_each_retire_one_owner() {
        let mut db = owner();
        let value = make(&mut db, 1, b"one", OK).unwrap();
        assert_eq!(Rc::strong_count(&value.node), 1);
        let node = Rc::downgrade(&value.node);
        let raw = Box::into_raw(value);
        // SAFETY: the box holds the sole strong reference to this node.
        // Release either consumes the box or is suppressed before the drop.
        // In the latter case alone the node remains live and we own the box.
        unsafe { wp_release(raw) };
        let retired = node.strong_count() == 0;
        if !retired {
            unsafe { drop(Box::from_raw(raw)) };
        }
        assert!(retired);
        assert_eq!(db.owner.handles.get(), 0);

        assert_eq!(Rc::strong_count(&db.owner), 1);
        let owner = Rc::downgrade(&db.owner);
        let raw = Box::into_raw(Box::new(db));
        // SAFETY: this is the only Db box. Both rejection exits precede
        // destruction. Observe the sole strong reference before cleanup.
        let status = unsafe { wp_close(raw) };
        let retired = owner.strong_count() == 0;
        if !retired {
            unsafe { drop(Box::from_raw(raw)) };
        }
        assert_eq!(status, OK);
        assert!(retired);
    }

    #[test]
    fn live_and_empty_inputs_round_trip_in_the_same_map() {
        let mut db = owner();
        // The first operation has a live pointer and a nonzero length.
        // A null pointer paired with zero reaches the other operand.
        let item = make(&mut db, 1, b"payload", OK).unwrap();
        let map = make(&mut db, 2, b"", OK).unwrap();
        let first = set(&map, b"key", &item, OK).unwrap();
        let got = get(&first, b"key", OK).unwrap();
        assert!(Rc::ptr_eq(&got.node, &item.node));
        // SAFETY: zero-length nulls are legal. Each non-null input is
        // live for the call, with a fresh output slot in call().
        unsafe {
            let empty = call(OK, |out| wp_make(&mut db, 1, ptr::null(), 0, out)).unwrap();
            let both = call(OK, |out| wp_map_set(&*first, ptr::null(), 0, &*empty, out)).unwrap();
            let got = call(OK, |out| wp_map_get(&*both, ptr::null(), 0, out)).unwrap();
            assert!(Rc::ptr_eq(&got.node, &empty.node));
            assert!(Rc::ptr_eq(
                &get(&both, b"key", OK).unwrap().node,
                &item.node
            ));
        }
    }

    #[test]
    fn exact_read_and_size_query_keep_their_distinct_results() {
        let item = make(&mut owner(), 1, b"abc", OK).unwrap();
        let mut required = usize::MAX;
        let mut bytes = [0xa5; 4];
        // SAFETY: separate writable outputs with room for every byte.
        // The size query always exits before the copy, even under replay.
        unsafe {
            assert_eq!(
                wp_read_bytes(&*item, bytes.as_mut_ptr(), 3, &mut required),
                OK
            );
            assert_eq!((required, bytes), (3, [b'a', b'b', b'c', 0xa5]));
            required = usize::MAX;
            assert_eq!(
                wp_read_bytes(&*item, ptr::null_mut(), 0, &mut required),
                BUFFER
            );
            assert_eq!(required, 3);
        }
    }
}

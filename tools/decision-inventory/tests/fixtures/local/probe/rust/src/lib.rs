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
}

#[cfg(test)]
mod tests_local {
    #[test]
    fn unassigned_slots_are_ignored_and_empty_values_round_trip() {
        // Input-only coverage of the normal handle lifecycle. No changes
        // to the call sequence, handle ownership or pointer construction.
        super::ffi_ops(&[]);
        super::ffi_ops(&[0, 0, 0]);
        let commands = [
            [1, 0, 1],
            [2, 0, 0],
            [3, 0, 0], // unused slot
            [0, 0, 0],
            [2, 0, 0],
            [1, 0, 1], // zero-byte value and its clone
            [4, 0, 0],
            [3, 1, 7],
            [2, 1, 1],
            [4, 1, 0],
        ];
        super::ffi_ops(commands.as_flattened());
    }

    #[test]
    fn owner_lifecycle_and_exact_operation_trace() {
        let commands = [
            [0, 8, 23], // one byte, owner zero, slot zero
            [1, 0, 1],  // clone into slot one
            [2, 1, 0],  // size query with insufficient space
            [3, 1, 7],  // map round trip
            [4, 1, 0],  // release clone
            [1, 7, 2],  // an empty slot must not trigger any of these calls
            [2, 7, 0],
            [3, 7, 0],
            [0, 2, 0],   // empty bytes use a null pointer
            [2, 2, 1],   // successful non-null read
            [128, 0, 7], // 128 % 5 == 3, cross-owner map edit
        ];
        let calls = crate::transcript::collect(|| super::ffi_ops(commands.as_flattened()));
        assert_eq!(
            calls.join(" "),
            [
                "open map open map",
                "bytes empty busy",
                "clone empty busy",
                "query invalid busy",
                "set get read release release busy",
                "release busy",
                "busy busy busy",
                "bytes empty busy",
                "read invalid busy",
                "foreign busy",
                "release empty release empty empty empty empty empty",
                "release release close close",
            ]
            .join(" ")
        );
    }
}

use record::*;

// The transcript measures actual calls on the original handles. The only
// permitted operation substitutions omit an entire arm or skip the busy
// check. Never manufacture a handle, dereference it, or change its lifetime.
mod record {
    use super::*;

    fn push(event: &'static str) {
        crate::transcript::record(|| event.into());
    }

    // Each wrapper forwards its arguments exactly once under the original
    // unsafe call's contract. Reject omitted initializations and inverted
    // pointer choices before crossing the ABI.
    pub(super) unsafe fn spy_open(out: *mut *mut c_void) -> i32 {
        push("open");
        unsafe { wdb_open(out) }
    }

    pub(super) unsafe fn spy_value_make(
        db: *mut c_void,
        kind: i32,
        bits: u64,
        bytes: *const u8,
        len: usize,
        out: *mut *mut c_void,
    ) -> i32 {
        assert!(!db.is_null());
        assert_eq!(bytes.is_null(), len == 0);
        push(if kind == 6 { "map" } else { "bytes" });
        unsafe { wdb_value_make(db, kind, bits, bytes, len, out) }
    }

    pub(super) unsafe fn spy_value_clone(value: *const c_void, out: *mut *mut c_void) -> i32 {
        assert!(!value.is_null());
        push("clone");
        unsafe { wdb_value_clone(value, out) }
    }

    pub(super) unsafe fn spy_value_bytes(
        value: *const c_void,
        buffer: *mut u8,
        capacity: usize,
        required: *mut usize,
    ) -> i32 {
        assert!(!value.is_null());
        assert_eq!(buffer.is_null(), capacity == 0);
        push(if required.is_null() {
            "invalid"
        } else if capacity == 0 {
            "query"
        } else {
            "read"
        });
        unsafe { wdb_value_bytes(value, buffer, capacity, required) }
    }

    pub(super) unsafe fn spy_map_set(
        map: *const c_void,
        key: *const u8,
        len: usize,
        value: *const c_void,
        out: *mut *mut c_void,
    ) -> i32 {
        assert!(!map.is_null() && !value.is_null());
        let result = unsafe { wdb_map_set(map, key, len, value, out) };
        push(if result == Error::ForeignStore as i32 {
            "foreign"
        } else {
            "set"
        });
        result
    }

    pub(super) unsafe fn spy_map_get(
        map: *const c_void,
        key: *const u8,
        len: usize,
        out: *mut *mut c_void,
    ) -> i32 {
        assert!(!map.is_null());
        push("get");
        unsafe { wdb_map_get(map, key, len, out) }
    }

    pub(super) unsafe fn spy_value_release(value: *mut c_void) -> i32 {
        push(if value.is_null() { "empty" } else { "release" });
        unsafe { wdb_value_release(value) }
    }

    pub(super) unsafe fn spy_close(db: *mut c_void) -> i32 {
        assert!(!db.is_null());
        let result = unsafe { wdb_close(db) };
        push(if result == Error::Busy as i32 {
            "busy"
        } else {
            "close"
        });
        result
    }
}

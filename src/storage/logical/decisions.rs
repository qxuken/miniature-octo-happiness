use super::*;
fn ints(values: &[u64]) -> Vec<u8> {
    values.iter().flat_map(|n| n.to_le_bytes()).collect()
}
fn stream(
    revision: u64,
    data_revision: u64,
    next_id: u64,
    roots: &[(u64, u64, u64)],
    data: &[(u64, u64)],
) -> Vec<u8> {
    let mut b = MAGIC.to_vec();
    b.extend(ints(&[VERSION]));
    b.extend([1; 16]);
    b.extend(ints(&[
        revision,
        data_revision,
        next_id,
        roots.len() as u64,
    ]));
    for &(id, captured, revision) in roots {
        b.extend(ints(&[id, captured, revision]));
    }
    b.extend(ints(&[data.len() as u64]));
    for &(revision, next) in data {
        b.extend(ints(&[revision, next, 0]));
    }
    b.extend(ints(&[codec::crc(&b)]));
    b
}
fn decoded(bytes: &[u8]) -> Result<()> {
    decode(
        bytes,
        &Memory::new(Limits::default()).unwrap(),
        LogicalOptions::default(),
    )
    .map(|_| ())
}
fn signed(mut b: Vec<u8>) -> Vec<u8> {
    let n = b.len() - 8;
    let crc = codec::crc(&b[..n]);
    b[n..].copy_from_slice(&crc.to_le_bytes());
    b
}
#[test]
fn header_and_retention_predicates_have_independent_controls() {
    let base = stream(10, 8, 3, &[(1, 7, 6)], &[(6, 2), (8, 2)]);
    assert_eq!(decoded(&base), Ok(()));
    for (offset, value, error) in [
        (0, 0u64, Error::UnsupportedFormat),
        (8, 2, Error::UnsupportedFormat),
        (32, 7, Error::Corrupt),
        (48, 0, Error::Corrupt),
        (56, 65, Error::Limit),
        (64, 0, Error::Corrupt),
        (64, 3, Error::Corrupt),
        (72, 10, Error::Corrupt),
        (72, 5, Error::Corrupt),
        (80, 9, Error::Corrupt),
        (88, 66, Error::Limit),
    ] {
        let mut b = base.clone();
        b[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
        // For data>current keep captured >= data, so this OR term acts alone.
        if offset == 80 {
            b[72..80].copy_from_slice(&9u64.to_le_bytes());
        }
        assert_eq!(
            decoded(&signed(b)),
            Err(error),
            "offset={offset} value={value}"
        );
    }
    let mut b = base.clone();
    b[16..32].fill(0);
    assert_eq!(decoded(&signed(b)), Err(Error::Corrupt));
    let mut b = base.clone();
    b[24] ^= 1;
    assert_eq!(decoded(&b), Err(Error::Corrupt));
    assert_eq!(decoded(&base[..79]), Err(Error::Corrupt));
    assert_eq!(decoded(&[0; 79]), Err(Error::Corrupt));
    assert_eq!(
        decoded(&stream(
            10,
            8,
            3,
            &[(1, 7, 6), (1, 7, 6)],
            &[(6, 2), (8, 2)]
        )),
        Err(Error::Corrupt)
    );
}
#[test]
fn data_revision_membership_order_and_next_collection_guards() {
    for (roots, data, expected) in [
        (vec![], vec![], Err(Error::Corrupt)),
        (vec![], vec![(8, 2)], Ok(())),
        (vec![(1, 7, 6)], vec![(6, 2), (8, 2)], Ok(())),
        (vec![], vec![(9, 2)], Err(Error::Corrupt)),
        (vec![(1, 7, 6)], vec![(8, 2), (6, 2)], Err(Error::Corrupt)),
        (
            vec![(1, 7, 6)],
            vec![(6, 2), (6, 2), (8, 2)],
            Err(Error::Corrupt),
        ),
        (vec![], vec![(6, 2), (8, 2)], Err(Error::Corrupt)),
        // The root count permits two DATA revisions, but both current and
        // retained point at 8. Revision 6 is well-formed and unreferenced.
        (vec![(1, 9, 8)], vec![(6, 2), (8, 2)], Err(Error::Corrupt)),
        (vec![(1, 7, 6)], vec![(6, 2)], Err(Error::Corrupt)),
        (vec![(1, 7, 6)], vec![(8, 2)], Err(Error::Corrupt)),
        (vec![(1, 7, 6)], vec![(6, 3), (8, 2)], Err(Error::Corrupt)),
        (vec![(1, 7, 6)], vec![(6, 1), (8, 2)], Ok(())),
    ] {
        assert_eq!(decoded(&stream(10, 8, 3, &roots, &data)), expected);
    }
    let mut trailing = stream(10, 8, 3, &[], &[(8, 2)]);
    let at = trailing.len() - 8;
    trailing.insert(at, 0);
    assert_eq!(decoded(&signed(trailing)), Err(Error::Corrupt));
}
#[test]
fn collection_record_and_map_order_guards() {
    let mem = Memory::new(Limits::default()).unwrap();
    // revision,next,count,id,content,records
    for (id, next, content, expected) in [
        (1, 2, 4, Ok(())),
        (0, 2, 4, Err(Error::Corrupt)),
        (2, 2, 4, Err(Error::Corrupt)),
        (1, 2, 0, Err(Error::Corrupt)),
        (1, 2, 6, Err(Error::Corrupt)),
        (1, 0, 4, Err(Error::Corrupt)),
    ] {
        let b = ints(&[5, next, 1, id, content, 0]);
        let mut r = Reader {
            options: LogicalOptions::default(),
            bytes: b.as_slice(),
            mem: &mem,
            nodes: 0,
        };
        assert_eq!(r.read_data(None).map(|_| ()), expected);
    }
    // Zero next ID also rejects an empty directory, where no row can mask the guard.
    let empty = ints(&[5, 0, 0]);
    let mut reader = Reader {
        bytes: empty.as_slice(),
        mem: &mem,
        options: LogicalOptions::default(),
        nodes: 0,
    };
    assert_eq!(reader.read_data(None).err(), Some(Error::Corrupt));
    let b = ints(&[5, 3, 2, 1, 4, 0, 1, 4, 0]);
    assert!(matches!(
        (Reader {
            options: LogicalOptions::default(),
            bytes: b.as_slice(),
            mem: &mem,
            nodes: 0
        })
        .read_data(None),
        Err(Error::Corrupt)
    ));
    for keys in [*b"ab", *b"aa", *b"ba"] {
        for written in [0, 4, 5] {
            let mut b = ints(&[5, 2, 1, 1, 4, 2]);
            for key in keys {
                b.extend(ints(&[1]));
                b.push(key);
                b.extend(ints(&[written]));
                b.push(0);
                b.extend(ints(&[0]));
            }
            let mut r = Reader {
                options: LogicalOptions::default(),
                bytes: b.as_slice(),
                mem: &mem,
                nodes: 0,
            };
            assert_eq!(r.read_data(None).is_ok(), keys[0] < keys[1] && written == 4);
        }
        let mut b = vec![6];
        b.extend(ints(&[2]));
        for key in keys {
            b.extend(ints(&[1]));
            b.push(key);
            b.push(0);
            b.extend(ints(&[0]));
        }
        assert_eq!(
            (Reader {
                options: LogicalOptions::default(),
                bytes: b.as_slice(),
                mem: &mem,
                nodes: 0
            })
            .value(1)
            .is_ok(),
            keys[0] < keys[1]
        );
    }
}
#[test]
fn reader_writer_bounds_and_error_mapping() {
    let mem = Memory::new(Limits {
        max_depth: 1,
        ..Limits::default()
    })
    .unwrap();
    let scalar = [0; 9];
    for (depth, nodes, expected) in [
        (1, MAX_NODES - 1, Ok(())),
        (2, MAX_NODES - 1, Err(Error::Limit)),
        (1, MAX_NODES, Err(Error::Limit)),
    ] {
        assert_eq!(
            (Reader {
                options: LogicalOptions::default(),
                bytes: scalar.as_slice(),
                mem: &mem,
                nodes
            })
            .value(depth)
            .map(|_| ()),
            expected
        );
    }
    for (tag, bits, expected) in [
        (0, 0, Ok(())),
        (0, 1, Err(Error::Corrupt)),
        (1, 1, Ok(())),
        (1, 2, Err(Error::Corrupt)),
        (8, 0, Err(Error::Corrupt)),
    ] {
        let mut b = vec![tag];
        b.extend(ints(&[bits]));
        assert_eq!(
            (Reader {
                options: LogicalOptions::default(),
                bytes: b.as_slice(),
                mem: &mem,
                nodes: 0
            })
            .value(1)
            .map(|_| ()),
            expected
        );
    }
    let no_memory = Memory::new(Limits {
        max_live_bytes: 0,
        ..Limits::default()
    })
    .unwrap();
    assert_eq!(
        (Reader {
            options: LogicalOptions::default(),
            bytes: scalar.as_slice(),
            mem: &no_memory,
            nodes: 0
        })
        .value(1)
        .map(|_| ()),
        Err(Error::Limit)
    );
    for (count, expected) in [(2, Ok(2)), (3, Err(Error::Limit))] {
        let b = ints(&[count]);
        assert_eq!(
            (Reader {
                options: LogicalOptions::default(),
                bytes: b.as_slice(),
                mem: &mem,
                nodes: 0
            })
            .count(2),
            expected
        );
    }
    assert_eq!(
        (Reader {
            options: LogicalOptions::default(),
            bytes: &[][..],
            mem: &mem,
            nodes: 0
        })
        .word::<1>(),
        Err(Error::Corrupt)
    );
    let value = Value::scalar(&mem, Kind::None, 0).unwrap();
    let mut w = Writer {
        options: LogicalOptions::default(),
        bytes: ChargedVec::new(),
        mem: &mem,
        nodes: MAX_NODES - 1,
    };
    w.value(&value).unwrap();
    assert_eq!(w.value(&value), Err(Error::Limit));
    let big = vec![0; MAX_IMAGE_BYTES + 1];
    assert_eq!(decoded(&big), Err(Error::Limit));
    let mut w = Writer {
        options: LogicalOptions::default(),
        bytes: ChargedVec::new(),
        mem: &mem,
        nodes: 0,
    };
    w.bytes(&big[..MAX_IMAGE_BYTES]).unwrap();
    assert_eq!(w.bytes(&[]), Ok(()));
    assert_eq!(w.bytes(&[0]), Err(Error::Limit));
}

#[test]
fn shared_dag_expansion_checks_nodes_and_physical_restore_size_without_source_writes() {
    use crate::{
        Database,
        storage::{IoKind, SimulatedDisk},
    };
    for depth in [13, 14] {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on(disk.clone(), [3; 16], Limits::default()).unwrap();
        let mut value = db.none().unwrap();
        for _ in 0..depth {
            value = db
                .list()
                .unwrap()
                .list_push(&value)
                .unwrap()
                .list_push(&value)
                .unwrap();
        }
        let mem = Memory::new(Limits::default()).unwrap();
        let mut writer = Writer {
            options: LogicalOptions::default(),
            bytes: ChargedVec::new(),
            mem: &mem,
            nodes: 0,
        };
        if depth == 13 {
            writer.value(&value).unwrap();
            assert_eq!(writer.nodes, 16383);
        } else {
            assert_eq!(writer.value(&value), Err(Error::Limit));
        }
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"shared", &value).unwrap();
        tx.commit().unwrap();
        drop(tx);
        drop(value);
        drop(db);
        let image = disk.durable_image().unwrap();
        assert!(image.len() < 1024 * 1024);
        let source = SimulatedDisk::from_image(&image).unwrap();
        assert_eq!(
            export_logical_on(source.clone(), Limits::default()),
            Err(Error::Limit)
        );
        assert_eq!(source.durable_image().unwrap(), image);
        assert!(
            source
                .trace()
                .unwrap()
                .iter()
                .all(|e| !matches!(e.kind, IoKind::Write | IoKind::Sync))
        );
    }
}

#[test]
fn nested_map_iteration_charges_the_logical_writer_and_preserves_wire_order() {
    use crate::{Database, memory::test_allocator::TestAllocator};
    use std::sync::Arc;

    let db = Database::new().unwrap();
    let inner = db
        .map()
        .unwrap()
        .map_set(b"k", &db.unsigned(7).unwrap())
        .unwrap();
    let value = db
        .map()
        .unwrap()
        .map_set(b"z", &inner)
        .unwrap()
        .map_set(b"a", &db.none().unwrap())
        .unwrap();
    let allocator = Arc::new(TestAllocator::default());
    let mem = allocator.memory(Limits::default());
    let mut expected = vec![Kind::Map as u8];
    expected.extend(ints(&[2, 1]));
    expected.extend([b'a', Kind::None as u8]);
    expected.extend(ints(&[0, 1]));
    expected.extend([b'z', Kind::Map as u8]);
    expected.extend(ints(&[1, 1]));
    expected.extend([b'k', Kind::Unsigned as u8]);
    expected.extend(ints(&[7]));

    for allowance in 0..=2 {
        let mut writer = Writer {
            options: LogicalOptions::default(),
            bytes: ChargedVec::new(),
            mem: &mem,
            nodes: 0,
        };
        mem.reserve(&mut writer.bytes, expected.len()).unwrap();
        let live = allocator.live_bytes();
        let result = allocator.with_refusal(allowance, || writer.value(&value));
        assert_eq!(allocator.live_bytes(), live);
        if allowance < 2 {
            assert_eq!(result, Err(Error::OutOfMemory));
        } else {
            result.unwrap();
            assert_eq!(&writer.bytes[..], expected);
        }
    }

    let encode = || {
        let mut writer = Writer {
            options: LogicalOptions::default(),
            bytes: ChargedVec::new(),
            mem: &mem,
            nodes: 0,
        };
        writer.value(&value)?;
        assert_eq!(&writer.bytes[..], expected);
        Ok(())
    };
    let live = allocator.live_bytes();
    let before = allocator.requests();
    encode().unwrap();
    let requests = allocator.requests() - before;
    for allowance in 0..requests {
        assert_eq!(
            allocator.with_refusal(allowance, encode),
            Err(Error::OutOfMemory)
        );
        assert_eq!(allocator.live_bytes(), live);
    }
}

// One retained and one current root share a DATA revision. The row contains
// a list inside a map so both container boundaries and the byte body are read.
fn nested_wire() -> Vec<u8> {
    let mut b = stream(5, 3, 2, &[(1, 4, 3)], &[(3, 2)]);
    b.truncate(b.len() - 16); // replace the empty collection count and checksum
    b.extend(ints(&[1, 1, 3, 1, 3]));
    b.extend(b"row");
    b.extend(ints(&[3]));
    b.push(6);
    b.extend(ints(&[1, 1]));
    b.push(b'k');
    b.push(7);
    b.extend(ints(&[2]));
    b.push(3);
    b.extend(ints(&[42]));
    b.push(5);
    b.extend(ints(&[3]));
    b.extend(b"abc");
    b.extend(ints(&[codec::crc(&b)]));
    b
}

#[test]
fn logical_parser_preserves_each_input_failure() {
    struct FaultInput<'a> {
        rest: &'a [u8],
        available: usize,
        eof: bool,
    }
    impl std::io::Read for FaultInput<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.available == 0 {
                return if self.eof {
                    Ok(0)
                } else {
                    Err(std::io::Error::other("read fault"))
                };
            }
            let n = buf.len().min(self.available);
            let n = self.rest.read(&mut buf[..n])?;
            self.available -= n;
            Ok(n)
        }
    }
    impl Input for FaultInput<'_> {
        fn remaining(&self) -> usize {
            self.rest.len()
        }
    }
    let wire = nested_wire();
    let body = &wire[32..wire.len() - 8];
    let mem = Memory::new(Limits::default()).unwrap();
    for available in 0..=body.len() {
        for eof in [false, true] {
            let mut reader = Reader {
                mem: &mem,
                options: LogicalOptions::default(),
                nodes: 0,
                bytes: FaultInput {
                    rest: body,
                    available,
                    eof,
                },
            };
            let result = parse(&mut reader, [1; 16], None);
            if available == body.len() {
                let image = result.unwrap();
                assert_eq!((image.head.revision, image.retention.entries.len()), (5, 1));
            } else {
                assert_eq!(
                    result.err(),
                    Some(if eof { Error::Corrupt } else { Error::Io }),
                    "offset {available}"
                );
            }
            assert_eq!(reader.bytes.remaining(), body.len() - available);
            assert_eq!(mem.public_usage().live_bytes, 0);
        }
    }
}

#[test]
fn logical_round_trip_preserves_each_allocation_failure() {
    use crate::{memory::test_allocator::TestAllocator, storage::SimulatedDisk};
    use std::sync::Arc;
    let wire = nested_wire();
    let options = LogicalOptions::default();
    let allocator = Arc::new(TestAllocator::default());
    let mem = allocator.memory(options.limits);
    let disk = SimulatedDisk::new().unwrap();
    import_logical_on(&wire, disk.clone(), options.limits).unwrap();
    let mut source = Storage::locked(disk, &mem).unwrap();
    let recovered = codec::recover(&mut *source.backend, &mem).unwrap();
    let read = || decode(&wire, &mem, options).map(|image| assert_eq!(image.head.revision, 5));
    let write = || {
        let mut w = Writer {
            bytes: ChargedVec::new(),
            nodes: 0,
            mem: &mem,
            options,
        };
        write_image(&mut w, &recovered)?;
        w.int(codec::crc(&w.bytes))?;
        assert_eq!(w.bytes.as_slice(), wire);
        Ok(())
    };
    for operation in [&read as &dyn Fn() -> Result<()>, &write] {
        let before = allocator.requests();
        operation().unwrap();
        let cost = allocator.requests() - before;
        let live = mem.public_usage().live_bytes;
        for allowed in 0..cost {
            assert_eq!(
                allocator.with_refusal(allowed, operation),
                Err(Error::OutOfMemory),
                "allowance {allowed}/{cost}"
            );
            assert_eq!(mem.public_usage().live_bytes, live);
        }
        allocator.with_refusal(cost, operation).unwrap();
    }
}

#[test]
fn logical_writer_stops_at_each_output_boundary() {
    use crate::storage::SimulatedDisk;
    let wire = nested_wire();
    let disk = SimulatedDisk::new().unwrap();
    let options = LogicalOptions::default();
    import_logical_on(&wire, disk.clone(), options.limits).unwrap();
    for limit in 0..=wire.len() {
        let result = export_logical_on_with_options(
            disk.clone(),
            LogicalOptions {
                max_stream_bytes: limit,
                ..options
            },
        );
        if limit < wire.len() {
            assert_eq!(result, Err(Error::Limit), "limit {limit}");
        } else {
            assert_eq!(result.unwrap(), wire);
        }
    }
}

#[test]
fn invalid_bookmark_stops_before_reading_the_next_section() {
    // Keep all other fields admissible, including data <= captured when
    // exercising data > current. A later membership error must not mask a
    // missing early guard.
    let mem = Memory::new(Limits::default()).unwrap();
    for (root, valid) in [
        ((1, 7, 6), true),
        ((0, 7, 6), false),
        ((3, 7, 6), false),
        ((1, 10, 6), false),
        ((1, 5, 6), false),
        ((1, 9, 9), false),
    ] {
        let wire = stream(10, 8, 3, &[root], &[(6, 2), (8, 2)]);
        let mut r = Reader {
            bytes: &wire[32..wire.len() - 8],
            mem: &mem,
            options: LogicalOptions::default(),
            nodes: 0,
        };
        let result = parse(&mut r, [1; 16], None);
        if valid {
            assert_eq!(result.unwrap().retention.entries.len(), 1);
            assert_eq!(r.bytes.remaining(), 0);
        } else {
            assert_eq!(result.err(), Some(Error::Corrupt));
            assert_eq!(r.bytes, &wire[88..wire.len() - 8]);
        }
    }
}

#[test]
fn impossible_root_counts_stop_before_reading_data() {
    let mut wire = stream(10, 8, 3, &[], &[(8, 2)]);
    wire.splice(72..72, ints(&[6, 2, 0]));
    wire[64..72].copy_from_slice(&2_u64.to_le_bytes());
    let mem = Memory::new(Limits::default()).unwrap();
    let mut r = Reader {
        bytes: &wire[32..wire.len() - 8],
        mem: &mem,
        options: LogicalOptions::default(),
        nodes: 0,
    };
    assert_eq!(parse(&mut r, [1; 16], None).err(), Some(Error::Corrupt));
    assert_eq!(r.bytes, &wire[72..wire.len() - 8]);
    assert_eq!(decoded(&stream(10, 8, 3, &[], &[(8, 2)])), Ok(()));
}

#[test]
fn invalid_head_revision_or_bookmark_counter_stops_before_root_count() {
    let mem = Memory::new(Limits::default()).unwrap();
    for (revision, next_id, valid) in [(8, 1, true), (7, 1, false), (8, 0, false)] {
        let wire = stream(revision, 8, next_id, &[], &[(8, 2)]);
        let mut reader = Reader {
            bytes: &wire[32..wire.len() - 8],
            mem: &mem,
            options: LogicalOptions::default(),
            nodes: 0,
        };
        let result = parse(&mut reader, [1; 16], None);
        if valid {
            assert_eq!(result.unwrap().head.revision, revision);
            assert!(reader.bytes.is_empty());
        } else {
            assert_eq!(result.err(), Some(Error::Corrupt));
            assert_eq!(reader.bytes, &wire[56..wire.len() - 8]);
        }
    }
}

#[test]
fn decode_checks_the_complete_stream_budget_before_validation() {
    let mem = Memory::new(Limits::default()).unwrap();
    let wire = stream(8, 8, 1, &[], &[(8, 2)]);
    let options = LogicalOptions {
        max_stream_bytes: wire.len(),
        ..LogicalOptions::default()
    };
    assert_eq!(decode(&wire, &mem, options).unwrap().head.revision, 8);
    let smaller = LogicalOptions {
        max_stream_bytes: wire.len() - 1,
        ..options
    };
    assert_eq!(decode(&wire, &mem, smaller).err(), Some(Error::Limit));
    let mut damaged = wire;
    damaged[0] ^= 1;
    assert_eq!(decode(&damaged, &mem, smaller).err(), Some(Error::Limit));
    assert_eq!(
        decode(&damaged, &mem, options).err(),
        Some(Error::UnsupportedFormat)
    );
}

#[test]
fn data_revision_order_rejects_the_first_invalid_row() {
    let mem = Memory::new(Limits::default()).unwrap();
    let roots = [(1, 6, 5), (2, 7, 6)];
    for (revisions, unread) in [
        ([5, 6, 8], 0),
        ([9, 6, 8], 2),
        ([5, 5, 8], 1),
        ([5, 4, 8], 1),
    ] {
        let rows = revisions.map(|rev| (rev, 2));
        let wire = stream(10, 8, 3, &roots, &rows);
        let mut reader = Reader {
            bytes: &wire[32..wire.len() - 8],
            mem: &mem,
            options: LogicalOptions::default(),
            nodes: 0,
        };
        let result = parse(&mut reader, [1; 16], None);
        if unread == 0 {
            assert_eq!(result.unwrap().retention.entries.len(), roots.len());
        } else {
            assert_eq!(result.err(), Some(Error::Corrupt));
        }
        assert_eq!(reader.bytes.len(), unread * 24, "{revisions:?}");
    }
}

#[test]
fn short_byte_field_is_rejected_before_scratch_allocation() {
    let mem = Memory::new(Limits {
        max_live_bytes: 0,
        ..Limits::default()
    })
    .unwrap();
    let mut reader = Reader {
        bytes: &[42][..],
        mem: &mem,
        options: LogicalOptions::default(),
        nodes: 0,
    };
    assert_eq!(reader.raw_bytes(2).err(), Some(Error::Corrupt));
    assert_eq!(reader.raw_bytes(1).err(), Some(Error::Limit));
    assert_eq!(reader.bytes, &[42]);
}

#[test]
fn logical_values_preserve_each_wire_tag_and_payload() {
    let mem = Memory::new(Limits::default()).unwrap();
    let bits = 0x7ff8_0000_0000_0042_u64;
    for (tag, kind, field, tail) in [
        (0, Kind::None, 0, &[][..]),
        (1, Kind::Boolean, 1, &[]),
        (2, Kind::Integer, (-42_i64) as u64, &[]),
        (3, Kind::Unsigned, u64::MAX, &[]),
        (4, Kind::Float, bits, &[]),
        (5, Kind::Bytes, 2, &[0, 255]),
        (6, Kind::Map, 0, &[]),
        (7, Kind::List, 0, &[]),
    ] {
        let mut wire = vec![tag];
        wire.extend(field.to_le_bytes());
        wire.extend(tail);
        let mut r = Reader {
            bytes: wire.as_slice(),
            mem: &mem,
            options: LogicalOptions::default(),
            nodes: 0,
        };
        let value = r.value(1).unwrap();
        assert_eq!(value.kind(), kind);
        assert!(r.bytes.is_empty());
        match kind {
            Kind::Boolean => assert!(value.as_bool().unwrap()),
            Kind::Integer => assert_eq!(value.as_i64().unwrap(), -42),
            Kind::Unsigned => assert_eq!(value.as_u64().unwrap(), u64::MAX),
            Kind::Float => assert_eq!(value.as_f64().unwrap().to_bits(), bits),
            Kind::Bytes => assert_eq!(value.as_bytes().unwrap(), tail),
            Kind::Map | Kind::List => assert_eq!(value.len(), Ok(0)),
            Kind::None => {}
        }
        let mut w = Writer {
            bytes: ChargedVec::new(),
            mem: &mem,
            options: LogicalOptions::default(),
            nodes: 0,
        };
        w.value(&value).unwrap();
        assert_eq!(w.bytes.as_slice(), wire);
    }
    for tag in [8, 255] {
        let wire = [tag, 0];
        let mut r = Reader {
            bytes: &wire[..],
            mem: &mem,
            options: LogicalOptions::default(),
            nodes: 0,
        };
        assert_eq!(r.value(1).err(), Some(Error::Corrupt));
        assert_eq!(r.bytes, &[0]);
    }
}

#[test]
fn logical_byte_value_owns_its_decode_buffer() {
    let len = 8192;
    let mem = Memory::new(Limits {
        max_live_bytes: len + 1024,
        ..Limits::default()
    })
    .unwrap();
    let mut wire = vec![5];
    wire.extend((len as u64).to_le_bytes());
    wire.resize(wire.len() + len, 0x6a);
    let mut reader = Reader {
        bytes: &wire[..],
        mem: &mem,
        options: LogicalOptions::default(),
        nodes: 0,
    };
    let value = reader.value(1).unwrap();
    drop(wire);
    assert_eq!(value.as_bytes().unwrap(), vec![0x6a; len]);
    drop(value);
    assert_eq!(mem.public_usage().live_bytes, 0);
}

#[test]
fn packed_preflight_releases_scratch_after_each_allocation_failure() {
    use crate::memory::test_allocator::TestAllocator;
    use std::sync::Arc;
    let options = LogicalOptions {
        restore_format: FileFormat::Packed,
        ..LogicalOptions::default()
    };
    let allocator = Arc::new(TestAllocator::default());
    let mem = allocator.memory(options.limits);
    let wire = nested_wire();
    let mut r = Reader {
        bytes: &wire[32..wire.len() - 8],
        mem: &mem,
        options,
        nodes: 0,
    };
    let image = parse(&mut r, [1; 16], None).unwrap();
    let live = mem.public_usage().live_bytes;
    let start = allocator.requests();
    let run = || preflight(&image, &mem, options);
    run().unwrap();
    let allocations = allocator.requests() - start;
    assert!(allocations > 0);
    for allowed in 0..allocations {
        assert_eq!(
            allocator.with_refusal(allowed, run),
            Err(Error::OutOfMemory)
        );
        assert_eq!(mem.public_usage().live_bytes, live);
    }
    allocator.with_refusal(allocations, run).unwrap();
    assert_eq!(mem.public_usage().live_bytes, live);
}

#[test]
fn paged_v2_export_preserves_the_wire_and_stops_at_each_read_or_output_limit() {
    use crate::storage::{Fault, IoKind, SimulatedDisk};

    let wire = include_bytes!("../../../tests/fixtures/logical-v1.bin");
    let payload = &wire[..wire.len() - 8];
    let mem = Memory::new(Limits::default()).unwrap();
    let disk = SimulatedDisk::new().unwrap();
    import_logical_on(wire, disk.clone(), Limits::default()).unwrap();
    let source = codec::paging::Source::acquire(disk.clone(), &mem).unwrap();
    let recovered = codec::recover_read_only(source, &mem, false).unwrap();
    let export = |limit| {
        let mut writer = Writer {
            bytes: ChargedVec::new(),
            mem: &mem,
            options: LogicalOptions {
                max_stream_bytes: limit,
                ..LogicalOptions::default()
            },
            nodes: 0,
        };
        let result = write_image(&mut writer, &recovered);
        (result, writer.bytes)
    };

    disk.arm(usize::MAX, Fault::Error);
    let (result, bytes) = export(payload.len());
    assert_eq!(result, Ok(()));
    assert_eq!(bytes.as_slice(), payload);
    let reads = disk.trace().unwrap();
    assert!(!reads.is_empty());
    assert!(reads.iter().all(|event| event.kind == IoKind::Read));
    for step in 0..reads.len() {
        disk.arm(step, Fault::Error);
        let (result, prefix) = export(payload.len());
        assert_eq!(result, Err(Error::Io), "read {step}");
        assert!(payload.starts_with(&prefix));
        assert_eq!(disk.trace().unwrap(), reads[..=step]);
    }
    disk.clear_fault();
    for limit in 0..payload.len() {
        let (result, prefix) = export(limit);
        assert_eq!(result, Err(Error::Limit), "output limit {limit}");
        assert!(prefix.len() <= limit && payload.starts_with(&prefix));
    }
    let (result, bytes) = export(payload.len());
    assert_eq!(result, Ok(()));
    assert_eq!(bytes.as_slice(), payload);
}

#[test]
fn eager_and_staged_rows_release_each_refused_allocation_and_retry_exactly() {
    use crate::memory::test_allocator::TestAllocator;
    use crate::storage::{APPEND_START, FileCapacity, SimulatedDisk};
    use std::sync::Arc;

    let allocator = Arc::new(TestAllocator::default());
    let mem = allocator.memory(Limits::default());
    let format = FileFormat::Extended(FileCapacity::Unbounded);
    // DATA revision, next collection, collection count, ID, revision, row count.
    let mut data = ints(&[3, 2, 1, 1, 3, 3]);
    for (key, tag, value) in [(b'a', 3, 42u64), (b'b', 5, 0), (b'c', 5, 8192)] {
        data.extend(ints(&[1]));
        data.push(key);
        data.extend(ints(&[3]));
        data.push(tag);
        data.extend(ints(&[value]));
        if tag == 5 {
            data.resize(data.len() + value as usize, key);
        }
    }

    for staged in [false, true] {
        let trial = |allowance| {
            let disk = SimulatedDisk::new().unwrap();
            let mut stage = staged.then(|| codec::packed::LogicalStage {
                source: codec::paging::Source::acquire(disk.clone(), &mem)
                    .unwrap()
                    .with_format(format),
                identity: [7; 16],
                end: APPEND_START as u64,
            });
            let mut reader = Reader {
                bytes: data.as_slice(),
                mem: &mem,
                options: LogicalOptions::default(),
                nodes: 0,
            };
            let before = allocator.requests();
            let mut read = || reader.read_data(stage.as_mut());
            let result = match allowance {
                Some(n) => allocator.with_refusal(n, read),
                None => read(),
            };
            let requests = allocator.requests() - before;
            match result {
                Ok((head, next)) => {
                    assert!(reader.bytes.is_empty());
                    assert_eq!(reader.nodes, 3);
                    let collection = head.collections.get(&1u64.to_le_bytes()).unwrap();
                    assert_eq!(collection.base.is_some(), staged);
                    assert_eq!(collection.records.len(), if staged { 0 } else { 3 });
                    let mut writer = Writer {
                        bytes: ChargedVec::new(),
                        mem: &mem,
                        options: LogicalOptions::default(),
                        nodes: 0,
                    };
                    writer.data(&head, next).unwrap();
                    assert_eq!(writer.bytes.as_slice(), data);
                }
                Err(error) => {
                    assert_eq!(error, Error::OutOfMemory);
                    assert!(allowance.is_some());
                }
            }
            assert!(disk.durable_image().unwrap().is_empty());
            requests
        };
        let baseline = (mem.public_usage().live_bytes, allocator.live_bytes());
        let requests = trial(None);
        assert!(requests > 0);
        for allowance in 0..requests {
            trial(Some(allowance));
            assert_eq!(
                (mem.public_usage().live_bytes, allocator.live_bytes()),
                baseline
            );
        }
        assert_eq!(trial(None), requests);
        assert_eq!(
            (mem.public_usage().live_bytes, allocator.live_bytes()),
            baseline
        );
    }
}

#[test]
fn finalizing_a_staged_collection_stops_at_each_write_and_retries_exactly() {
    use crate::engine::Backing;
    use crate::storage::{APPEND_START, Fault, FileCapacity, IoKind, REGION, SimulatedDisk};

    let mem = Memory::new(Limits::default()).unwrap();
    let new_stage = |disk: &SimulatedDisk| codec::packed::LogicalStage {
        source: codec::paging::Source::acquire(disk.clone(), &mem)
            .unwrap()
            .with_format(FileFormat::Extended(FileCapacity::MiB64)),
        identity: [31; 16],
        end: APPEND_START as u64,
    };
    let append = |stage: &mut codec::packed::LogicalStage| {
        stage.collection(&mem, 7, 1, |rows| {
            rows.blob(b"key", 5, 32, |bytes| {
                bytes.fill(0x53);
                Ok(())
            })
        })
    };
    let reference = SimulatedDisk::new().unwrap();
    let mut healthy = new_stage(&reference);
    reference.arm(usize::MAX, Fault::Error);
    drop(append(&mut healthy).unwrap());
    let trace = reference.trace().unwrap();
    assert_eq!(healthy.end, (APPEND_START + 2 * REGION) as u64);
    assert!(trace.iter().any(|e| e.offset == APPEND_START as u64));
    assert!(
        trace
            .iter()
            .any(|e| e.offset == (APPEND_START + REGION) as u64)
    );
    healthy.source.sync().unwrap();
    let expected = reference.durable_image().unwrap();

    for (step, event) in trace.iter().enumerate() {
        assert_eq!(event.kind, IoKind::Write);
        let disk = SimulatedDisk::new().unwrap();
        let mut stage = new_stage(&disk);
        let baseline = mem.public_usage().live_bytes;
        disk.arm(step, Fault::Error);
        assert_eq!(append(&mut stage).err(), Some(Error::Io), "write {step}");
        assert_eq!(disk.trace().unwrap(), trace[..=step]);
        assert!(disk.durable_image().unwrap().is_empty());
        assert_eq!(stage.end, APPEND_START as u64);
        assert_eq!(mem.public_usage().live_bytes, baseline);

        disk.arm(usize::MAX, Fault::Error);
        let base = append(&mut stage).unwrap();
        assert_eq!(disk.trace().unwrap(), trace);
        let Backing::Packed(tree) = base.directory else {
            panic!("expected a packed directory");
        };
        let row = tree.find(&mem, b"key").unwrap().unwrap();
        assert_eq!(row.revision, 5);
        assert_eq!(row.value.as_bytes().unwrap(), &[0x53; 32]);
        assert_eq!(stage.end, healthy.end);
        stage.source.sync().unwrap();
        assert!(disk.durable_image().unwrap() == expected);
    }
}

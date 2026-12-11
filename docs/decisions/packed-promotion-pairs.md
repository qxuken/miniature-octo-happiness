# Packed BLOB promotion

The test `packed_blob_promotion_requires_extended_bytes_above_leaf_capacity`
writes exactly one record to each fresh database. It counts physical BLOB
objects after commit, then reopens and reads back that record. A value kept
inline must commit successfully and reopen with the same type and contents.

The guard in `Builder::edit` considers three operands in order. A selects
extended storage, B checks for a byte value, and C checks for a byte length
strictly greater than LEAF_BYTES (4,032). A dash means evaluation stopped
before the operand. In particular the unsigned value has no byte length.

| Case | Format | Record | A | B | C | Physical BLOBs |
|---|---|---|---|---|---|---:|
| 1 | Packed | 4,033 bytes | F | – | – | 0 |
| 2 | Extended | Unsigned 11 | T | F | – | 0 |
| 3 | Extended | 4,032 bytes | T | T | F | 0 |
| 4 | Extended | 4,033 bytes | T | T | T | 1 |

Cases 1 and 4 change only the file format with identical bytes. Cases 2 and
4 isolate the kind check under masking MC/DC. The kind check determines
whether the length test is meaningful, and short-circuits it for the scalar.
Cases 3 and 4 isolate the strict size comparison with both earlier operands
true. At the inner A-and-B expression, case 4 reaches the comparison,
while cases 1 and 2 short-circuit for format and kind respectively.

The four named `r1-blob-promotion-*` controls remove the extended-format
guard, bypass the kind guard, promote at equality, and suppress promotion.
Each mutation has a distinct failure witness (wrong physical count in case
1, type error during commit in case 2, wrong count in case 3, or wrong count
in case 4). These are directed source pairs. No compiler instrumentation or
workspace-wide coverage percentage is inferred.

| Source | SHA-256 |
|---|---|
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `xtask/tests/mutations.json` | `16973be68df56058d6063ec64eea9fb417312031f92231769e12779c8ef612d9` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| P | weekend-db::weekend_db | src/storage/codec/packed/write.rs:133:13– | 4208..4210 | if | edit | Format, kind and threshold pairs in cases 1–4. |
| P | weekend-db::weekend_db | src/storage/codec/packed/write.rs:133:16– | 4211..4320 | short_circuit_and | edit | Prefix A and B, cases 1, 2 and 4. |
| C | weekend-db::weekend_db | src/storage/codec/packed/write.rs:133:16– | 4211..4378 | short_circuit_and | edit | Full conjunction of the classified if guard. |

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |

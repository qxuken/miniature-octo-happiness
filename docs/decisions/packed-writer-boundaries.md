# Packed leaf and branch boundaries

Each fixture row has a one-byte key and 22 bytes of total framing. The test reads the physical payload lengths of all appended LEAF and BRANCH objects. It also looks up the first key in the live tree, fully checks the reopened image, compares every current value and checks the empty bookmark.

| Writer input | Leaf payloads in bytes | Branch child counts |
| --- | --- | --- |
| Two rows totaling 4,032 bytes | 4,032 | 1 |
| Two rows totaling 4,033 bytes | 22 and 4,011 | 2 |
| One 4,033-byte row in an empty leaf | 4,033 | 1 |
| 128 rows of 4,032 bytes each | 128 single-row leaves | 128 |
| 129 rows of 4,032 bytes each | 129 single-row leaves | 128 and 1 |

At the split guard the exact-fit and next-byte cases isolate the strict size comparison with an occupied leaf. An oversized first row short-circuits at the empty-leaf check. Calling finish_leaf on that empty builder would have no external effect, so these observations establish the size boundary and the resulting page layout. They do not independently detect an extra empty flush. Separate controls change the size and fanout boundaries, overwrite the live first key, and suppress finishing nonempty leaves or branches.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/codec/packed/write.rs:111:9– | 3391..3393 | if | emit | Exact fit, next byte and oversized first row have distinct expected physical layouts. |
| C | weekend-db::weekend_db | src/storage/codec/packed/write.rs:111:12– | 3394..3456 | short_circuit_and | emit | An empty builder skips the size comparison. The empty flush itself is idempotent. |

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |

# Packed descriptor admission and owned recovery

The width fixture changes both the row length and the leaf payload length, maintains zero padding and reseals the leaf. Widths 24 and 26 bracket the 25-byte BLOB descriptor. Read-only and writable opens return Corrupt after reading the leaf, before reading the referenced BLOB. The simulator's durable image stays identical. A control changes the propagated parse error to Invalid.

The allocation and read-failure fixture recovers the same mixed inline and external rows with paged and owned storage. It compares the current revision and two bookmarks, including the complete 8,000-byte values. Two controls disable BLOB recognition separately during leaf verification and owned materialization.

Every accepted row revision is at most its leaf birth revision. Each branch admits leaves only through its own birth revision, and the collection admits branches only through its revision. A cached leaf or branch contains these already-checked values, so the maximum row revision cannot exceed the collection revision at the subsequent guard.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec/packed.rs` | `a36deaa92575c22a3ddc080377ee39e56af00bdd4cc5c82fa0628bb6ebcc8d34` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/codec/packed.rs:339:13– | 10233..10235 | if | packed_leaf | The mixed fixture verifies both inline and external values. The verified-tag control forces inline decoding of a BLOB. |
| C | weekend-db::weekend_db | src/storage/codec/packed.rs:339:16– | 10236..10239 | pattern_test | packed_leaf | Descriptor presence selects the enclosing if-let arm. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:435:17– | 13591..13593 | if | packed_collection | The checked chain is row revision ≤ leaf birth ≤ branch birth ≤ collection revision. |
| E | weekend-db::weekend_db | src/storage/codec/packed.rs:453:40– | 14471..14473 | if | packed_collection | Owned recovery reads scalar and BLOB values and returns their exact contents. The owned-tag control disables the BLOB arm. |
| C | weekend-db::weekend_db | src/storage/codec/packed.rs:453:43– | 14474..14477 | pattern_test | packed_collection | The optional descriptor selects the owned-value constructor or inline decoder. |

At 882641e the only change to the packed module appended a unit test inside its existing test module. The production code and all source spans above are byte-identical to the earlier pin.

| Source | Reviewed SHA-256 at 882641e |
| --- | --- |
| `src/storage/codec/packed.rs` | `58801dab9782dcaf2d3058c1f55193eed2f43ccc2c2ff06c83ce6092d416c58d` |

The shared-weight fixture also appends only test code. The same production spans were verified against the following complete file.

| Source | SHA-256 with the shared-weight fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `f86a2556352ef5fe03035aa7957d285677632cf1f8e714a3c3d4ca3e8cd15b43` |

The graph-reader work and extent fixture adds one test at the end of the test module. The production spans above retain their original bytes and offsets.

| Source | SHA-256 with the graph-reader fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `a0a7a14a2e36daa2ce8c57d047e1ac47d6e591ed65c75146d193aed338c95a70` |

The deferred allocation fixture also appends test code only.

| Source | SHA-256 with the deferred allocation fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `cfef0d8a1b894fef68418b4189e32243c3f0d9ef436ca5c164d2aff4e821a4c0` |

| Source | SHA-256 after appending the BLOB header test |
| --- | --- |
| `src/storage/codec/packed.rs` | `86b3084bb4405e5d4df434983462a98685064a75fcd3798e4542a17a00299540` |

| Source | SHA-256 after appending the deferred prefix selection fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `9bbf09e83679ba2caa3093e94f1d05372d33eb18c309dbf3056307f80039f0db` |

| Source | SHA-256 after appending the packed DATA rebase fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `f0b6a92755f337b08acd46bc24b5e64876e1c56ae7413097c6574e664b1dc458` |

| Source | SHA-256 after appending the V2 overlay allocation sweep |
| --- | --- |
| `src/storage/codec/packed.rs` | `c29df5aadddda3377524ad2dab7edd55227bdca16fe27f3007b64cb818f376a1` |

| Source | SHA-256 after appending the cached-reader guard fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `ad712d07b76d7391a4940005dc91cd36b6051a30be1358a8803418dd9cc23310` |

| Source | SHA-256 after appending the owned-row materialization fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `6660833cbb25c6c27cc7234b961f00080ec03d2280efcc4ab2f8342f1e25dddb` |

| Source | SHA-256 after appending the object admission fixture |
| --- | --- |
| `src/storage/codec/packed.rs` | `493de8515f72adcb558ecf6fa48c5b8c5b3ae9d08ee45060b1a846300b2eaa1a` |

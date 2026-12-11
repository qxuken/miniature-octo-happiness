# Value access and record collection during encoding

Each scalar getter and Value::kind read the same immutable Data variant.
Value clones share the node, and edits return a new value. The logical, v2
and packed encoders select the getter in the matching kind arm. Packed BLOB
promotion checks Bytes before inspecting the length or writing the payload.

List encoders obtain both length and elements from the same list. Push installs
the new leaf before increasing the returned length. Set preserves length, and
pop removes the last element. A failed edit leaves the original root intact.
The encoder's range therefore visits only occupied leaves, including across
radix branches.

The four record collectors reserve capacity for at least the record count
before traversal. Map traversal visits each leaf entry once and propagates
only callback errors. Each of these callbacks pushes one entry and succeeds.
Reservation, disk-backed traversal and fallible callbacks have separate decisions.

The logical round-trip test compares canonical bytes across formats 2, 3 and 4
and checks the retained map, current 33-element list, NaN bits and 8 KiB value
after import. The promotion test counts physical BLOB objects at the leaf
threshold and one byte above it.

| Source | SHA-256 |
|---|---|
| `src/engine/pages.rs` | `852430396a605ed5d982743baa191fac95016f2be117f30ae7dde1b8bdd1998b` |
| `src/memory.rs` | `b2e1aa960a4d82734fa69152883861eacf4978d7905cfdc864532b1cc70d511f` |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `src/storage/codec/packed.rs` | `a36deaa92575c22a3ddc080377ee39e56af00bdd4cc5c82fa0628bb6ebcc8d34` |
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |
| `src/storage/logical.rs` | `a5f726e3582a7175f71c66bd3cc0a4185f406af4a89ebe040404d41943d6bb78` |
| `src/tree.rs` | `e3c91fcc090e72dd9852c0514e3e35af9cfcaad866ca624787f8c4f54df9ac1c` |
| `src/value.rs` | `4477b09ef3c95ff68afcf5be12724e614199899c13785a5f178e48b08b444b11` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| I | weekend-db::weekend_db | src/engine/pages.rs:172:11– | 5538..5539 | try_propagation | visit_paged | The pre-reserved record collector returns Ok for every visited entry. |
| I | weekend-db::weekend_db | src/storage/codec.rs:735:67– | 24696..24697 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_bool()`. |
| I | weekend-db::weekend_db | src/storage/codec.rs:736:56– | 24757..24758 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_i64()`. |
| I | weekend-db::weekend_db | src/storage/codec.rs:737:57– | 24825..24826 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_u64()`. |
| I | weekend-db::weekend_db | src/storage/codec.rs:738:54– | 24883..24884 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_f64()`. |
| I | weekend-db::weekend_db | src/storage/codec.rs:739:56– | 24953..24954 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_bytes()`. |
| I | weekend-db::weekend_db | src/storage/codec.rs:750:40– | 25397..25398 | try_propagation | value | The list arm reads the length of a List. |
| I | weekend-db::weekend_db | src/storage/codec.rs:751:40– | 25448..25449 | try_propagation | value | The list arm reads the length of a List. |
| I | weekend-db::weekend_db | src/storage/codec.rs:752:63– | 25514..25515 | try_propagation | value | The index is below the length of this same dense list. |
| I | weekend-db::weekend_db | src/storage/codec.rs:841:15– | 29031..29032 | try_propagation | data | The pre-reserved record collector returns Ok for every visited entry. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:33:54– | 1018..1019 | try_propagation | encode_value | The enclosing kind check selects the matching immutable variant for `v.as_bool()`. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:34:42– | 1065..1066 | try_propagation | encode_value | The enclosing kind check selects the matching immutable variant for `v.as_i64()`. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:35:43– | 1118..1119 | try_propagation | encode_value | The enclosing kind check selects the matching immutable variant for `v.as_u64()`. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:36:40– | 1161..1162 | try_propagation | encode_value | The enclosing kind check selects the matching immutable variant for `v.as_f64()`. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:37:50– | 1224..1225 | try_propagation | encode_value | The enclosing kind check selects the matching immutable variant for `v.as_bytes()`. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:48:28– | 1560..1561 | try_propagation | encode_value | The list arm reads the length of a List. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:49:32– | 1596..1597 | try_propagation | encode_value | The list arm reads the length of a List. |
| I | weekend-db::weekend_db | src/storage/codec/packed.rs:50:47– | 1646..1647 | try_propagation | encode_value | The index is below the length of this same dense list. |
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:135:38– | 4358..4359 | try_propagation | edit | The enclosing kind check selects the matching immutable variant for `r.value.as_bytes()`. |
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:137:72– | 4464..4465 | try_propagation | edit | The enclosing kind check selects the matching immutable variant for `r.value.as_bytes()`. |
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:244:15– | 8372..8373 | try_propagation | packed_collection | The pre-reserved record collector returns Ok for every visited entry. |
| I | weekend-db::weekend_db | src/storage/logical.rs:80:64– | 2466..2467 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_bool()`. |
| I | weekend-db::weekend_db | src/storage/logical.rs:81:53– | 2523..2524 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_i64()`. |
| I | weekend-db::weekend_db | src/storage/logical.rs:82:54– | 2587..2588 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_u64()`. |
| I | weekend-db::weekend_db | src/storage/logical.rs:83:51– | 2641..2642 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_f64()`. |
| I | weekend-db::weekend_db | src/storage/logical.rs:84:54– | 2708..2709 | try_propagation | value | The enclosing kind check selects the matching immutable variant for `value.as_bytes()`. |
| I | weekend-db::weekend_db | src/storage/logical.rs:95:37– | 3103..3104 | try_propagation | value | The list arm reads the length of a List. |
| I | weekend-db::weekend_db | src/storage/logical.rs:96:44– | 3158..3159 | try_propagation | value | The list arm reads the length of a List. |
| I | weekend-db::weekend_db | src/storage/logical.rs:97:54– | 3215..3216 | try_propagation | value | The index is below the length of this same dense list. |
| I | weekend-db::weekend_db | src/storage/logical.rs:153:15– | 5646..5647 | try_propagation | data | The pre-reserved record collector returns Ok for every visited entry. |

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

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |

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

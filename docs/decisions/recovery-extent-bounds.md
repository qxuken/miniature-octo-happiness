# Recovery extent and row-size bounds

Recovery admits the file length against the format capacity before selecting a slot. The selected slot ends at its aligned descriptor plus one region and fits in the admitted file. The reader starts the COMMIT at this bound. For ordinary and retained roots, each child object is bounded by the offset of its already admitted parent. Before accessing either region table, object checks that its end fits the bound. Dividing its aligned offset and end by REGION therefore gives an ordered range within the selected slot's region count.

Legacy formats allocate their region table at exactly that count on first registration. Every successful object registration marks at least one previously free region. Five metadata regions precede the first possible object. Even a completely full legacy image can therefore register at most MAX_OBJECTS minus five objects. Extended images use an extent index and can pass MAX_OBJECTS, but the legacy-format operand is then false.

The retained-catalog marker is recognized by comparing an eight-byte slice with the sentinel. Between the successful comparison and the following integer read there is no change to the cursor or its input. A truncated marker cannot enter the paged branch. The count and root offset following a complete marker still require independent length checks.

The object encoder receives a byte slice. A Rust allocation backing a valid slice cannot exceed isize::MAX bytes. Adding the fixed 64-byte object header to its length fits usize on each supported target. During shape verification the byte-value arm starts with weight 16, and the admitted byte count is bounded by Limits::validate at isize::MAX. The later configured weight limit still applies.

The packed writer emits three kinds of raw row data. A BLOB descriptor has 25 bytes, a freshly encoded value is bounded by Writer::add at 64 MiB, and an unchanged row comes from one cursor over a verified leaf. For the first two paths, adding a valid key slice length and 16 bytes of framing fits usize on the supported targets. For the last path, the cursor has already consumed those exact 16 framing bytes and both slices from a single allocation.

| Source | SHA-256 |
| --- | --- |
| `src/storage/codec.rs` | `98d08ecef386fc8a81a2194b7482192e1b147b8d228007a20c44309cb1effdf4` |
| `src/storage/codec/packed/write.rs` | `8c33b5e83c910ec93f76a246fdc35b432c32ae0d53810d84e35753ee065be687` |
| `src/memory.rs` | `b2e1aa960a4d82734fa69152883861eacf4978d7905cfdc864532b1cc70d511f` |
| `src/storage/format.rs` | `191b6c08c36ba851507870d723712c01e8705191de8fe0b018c3d4ec5a164528` |
| `src/storage/codec/packed.rs` | `a36deaa92575c22a3ddc080377ee39e56af00bdd4cc5c82fa0628bb6ebcc8d34` |
| `src/storage/codec/catalog.rs` | `438ca0d59dbd851b5f605fb728c5c40877378e069d27bc092fdc95444dc2fbc0` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| I | weekend-db::weekend_db | src/storage/codec.rs:682:33– | 22716..22717 | try_propagation | object_with_crc | A valid payload slice plus the fixed header fits usize. |
| C | weekend-db::weekend_db | src/storage/codec.rs:1193:12– | 40231..40285 | short_circuit_and | object | Reaching the object threshold requires an extended image, which fixes the legacy operand to false. |
| I | weekend-db::weekend_db | src/storage/codec.rs:1198:43– | 40473..40474 | try_propagation | object | The nonempty region table spans the selected slot. The verified end fits the parent bound. |
| I | weekend-db::weekend_db | src/storage/codec.rs:1284:39– | 44318..44319 | try_propagation | object | Registration uses the same validated range, allocating the full slot table first if necessary. |
| I | weekend-db::weekend_db | src/storage/codec.rs:1370:73– | 47732..47733 | try_propagation | verify_shape | The initial weight and the admitted byte count fit usize when added. |
| I | weekend-db::weekend_db | src/storage/codec.rs:1727:25– | 60757..60758 | try_propagation | recover_after_header | Selecting the paged branch already read the same eight bytes without consuming them. |
| I | weekend-db::weekend_db | src/storage/codec/packed/write.rs:110:33– | 3380..3381 | try_propagation | emit | Every emit caller supplies either bounded encoded data or slices of one previously consumed row. |

| Source | SHA-256 after appending the BLOB relocation fixture |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `48549c5d91f2de1a953bcc523b93dc35bfd37b13a9401e42a83f0357d1fd2a01` |

### Deferred VALUE prefix selection

For a VALUE, the reader rounds the checked sum of its 64-byte header and payload length up to a 4,096-byte region boundary. A rounded size above one region implies a payload of at least 4,033 bytes. The final comparison against 16 can therefore only be true when reached. This implication holds for every accepted capacity. The four feasible rows below were exercised with a simulated disk and exact offset, length and payload assertions.

| Witness mode | VALUE kind | Multi-region | Payload ≥16 | Read after header |
| --- | --- | --- | --- | --- |
| Yes | Yes | Yes | Yes | 16-byte prefix |
| No | Yes | Yes | Yes | Both regions |
| Yes | No | Yes | Yes | Both regions |
| Yes | Yes | No | Yes | One region |

The first three columns have independent pairs with the first row. Removing any one of those three checks failed the fixture in debug and release on both local platforms. Removing just the final length comparison preserved the public paging boundary behavior in both macOS profiles. The coupled disposition below covers the enclosing expression and records the infeasible fourth pair. [Four-lane controls](deferred-prefix-e528b40.sha256) · [Length implication and boundary replay](prefix-invariant-f7da15d.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| C | weekend-db::weekend_db | src/storage/codec.rs:1220:9– | 41438..41440 | if | object | Witness mode, VALUE kind and multi-region size each change prefix selection. Multi-region size implies the fourth operand whenever evaluated. |

| Source | SHA-256 after appending the branch cap and rewrite fixtures |
| --- | --- |
| `src/storage/codec/packed/write.rs` | `7fecf41a5945e7a8316f9849e7afc1482d21456ea8e3215603d9ba7c7aaafc82` |

### Object admission and lazy region allocation

A new legacy reader accepts the first sealed object with no bitmap allocated. After the first registration, an occupied bitmap accepts a different free region and rejects the first region on a second visit before reading its body. The bitmap range expression requires an allocated table. With an empty table there is no valid occupied range whose truth can be held fixed for an independent pair. The extended reader registers both objects in its extent index and rejects the repeated extent there.

Five reserved regions and unique region registration keep a real legacy reader below the format's nominal object cap. A directed unit fixture additionally sets the counter one below the cap while keeping the two actual sealed objects and all I/O intact. The next registration reaches the cap. At the cap the legacy reader rejects the second object after its header. The extended reader reads the complete object and increments the counter again. The fixture covers the defensive branch in isolation. The real-image constraint still applies to the combined predicate.

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| C | weekend-db::weekend_db | src/storage/codec.rs:1193:9– | 40228..40230 | if | object | Count and format are constrained on reachable images. Both bitmap outcomes and the first-allocation case have directed reads. |
| C | weekend-db::weekend_db | src/storage/codec.rs:1193:12– | 40231..40549 | short_circuit_or | object | The seeded legacy cap terminates after the header even for a free second region. Below the cap the occupied range decides rejection. |
| C | weekend-db::weekend_db | src/storage/codec.rs:1194:17– | 40302..40548 | short_circuit_and | object | The occupied-range operand requires an allocated region table. A live table distinguishes free and occupied regions. |

# Map depth traversal and external byte slices

The three depth propagation sites reuse the invariant reviewed in
[value-current.md](value-current.md). For the pinned traversal, an empty
root succeeds, a leaf returns only errors from its callback, and a branch
returns only errors from visiting its children. The depth callback always
returns success. Each admitted child has depth at most 64, so adding one
fits in `usize`. Both callers propagate genuine errors from editing the
tree before recomputing depth. Review these rows again if traversal gains
another error source or the depth callback changes.

The input to `Memory::copy_external` is an existing `&[u8]`. A valid
Rust slice occupies at most `isize::MAX` bytes, and each element occupies
exactly one byte. Its length therefore cannot exceed that bound. Creating
an invalid reference to reach the guard would invalidate the test itself.
The subsequent vector reservation can still fail. That failure has its own
source decision.

| Source | SHA-256 |
|---|---|
| `src/value.rs` | `4477b09ef3c95ff68afcf5be12724e614199899c13785a5f178e48b08b444b11` |
| `src/tree.rs` | `e3c91fcc090e72dd9852c0514e3e35af9cfcaad866ca624787f8c4f54df9ac1c` |
| `src/memory.rs` | `b2e1aa960a4d82734fa69152883861eacf4978d7905cfdc864532b1cc70d511f` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| I | weekend-db::weekend_db | src/value.rs:243:36– | 8079..8080 | try_propagation | map_set | The recomputed depth succeeds for the newly edited map. |
| I | weekend-db::weekend_db | src/value.rs:256:36– | 8568..8569 | try_propagation | map_remove | The recomputed depth succeeds for the remaining children or an empty root. |
| I | weekend-db::weekend_db | src/value.rs:380:7– | 13329..13330 | try_propagation | map_depth | The traversal can return only callback errors and this callback unconditionally succeeds. |
| I | weekend-db::weekend_db | src/memory.rs:671:9– | 22146..22148 | if | copy_external | A valid byte slice already satisfies the addressable length bound. |

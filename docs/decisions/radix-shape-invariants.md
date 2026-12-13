# Shape invariants at the nested entry limit

List construction starts empty and appends only at the current length. Setting
an item preserves length and installs a copy of its path. Removing a list
item moves any suffix down and clears the tail. A failed allocation discards
the candidate. Consequently every index below length has a root and every
child needed to reach its leaf.

At positive height the root is a branch. Growing a full list puts the previous
root under slot zero and creates the next path. Tail removal copies or detaches
the final path, and only promotes child zero when the contents fit one level
lower. With the validated maximum of 1,000,000 nested entries, heights range
from zero through four. The largest capacity calculation is 16⁵ = 1,048,576.

The public capacity fixture fills the list with a repeating sequence of 251
values, verifies all one million slots, and rejects the next append. It also
pins the 65,537-entry version, removes its last item, and checks every slot
in the shorter version and the original tail. Existing tree tests inspect
node kinds during growth, shrink and removal and exercise allocation refusal.

For maps, distinct hashes split a leaf into a branch. Each unary branch leads
to a subtree with at least two distinct hashes. Removing one key keeps another
live entry in that branch. When only a leaf remains it replaces the branch.
The single-entry root leaf can become empty at the separate leaf return.

| Source | SHA-256 |
|---|---|
| `src/tree.rs` | `e3c91fcc090e72dd9852c0514e3e35af9cfcaad866ca624787f8c4f54df9ac1c` |
| `src/memory.rs` | `b2e1aa960a4d82734fa69152883861eacf4978d7905cfdc864532b1cc70d511f` |
| `src/value.rs` | `4477b09ef3c95ff68afcf5be12724e614199899c13785a5f178e48b08b444b11` |
| `tests/values.rs` | `276d663f34af6978ed44dcf9c5a6a28cad628ce2fdf13a5de25dd677bd11fbf6` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| I | weekend-db::weekend_db | src/tree.rs:292:13– | 9459..9462 | let_else | remove | A branch has at least two distinct hashes before removing one key, so a live entry remains. |
| I | weekend-db::weekend_db | src/tree.rs:338:44– | 10665..10666 | try_propagation | get | Positive in-range length implies a populated root. |
| I | weekend-db::weekend_db | src/tree.rs:344:77– | 10946..10947 | try_propagation | get | Contiguous construction leaves every in-range path populated. |
| I | weekend-db::weekend_db | src/tree.rs:374:33– | 11831..11832 | try_propagation | push | The validated entry limit bounds height by four and capacity by 1,048,576. |
| I | weekend-db::weekend_db | src/tree.rs:397:13– | 12659..12662 | let_else | pop | Each positive-height root produced by list_clear is a branch before shrink. |

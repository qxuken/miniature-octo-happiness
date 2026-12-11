# Unix pathname binding and adapter outcomes

The public binding regression starts with an open descriptor, claims it, renames its file, installs a different file at the same name, then replaces that name with a hard link to the held inode. The observed results are Io, success, Busy, Busy and success. After unlocking and removing the name, verification returns Io before namespace lookup. Two mutation controls independently remove the claim check and the pathname check.

The adapter unit suite separately covers a held lease across duplicate descriptors, errno mapping during open, retry after interruption, observer poisoning and the exact scratch name generated from 16 known identity bytes. Device and file-type independence for the composite identity checks remains open.

| Source | SHA-256 |
| --- | --- |
| `src/storage/file.rs` | `cdd258ff78fe988260577017ad4ba8cfc88b0fe0873e23579448b2bd86552dcf` |
| `src/storage/file.rs` after appending the single-link device fixture | `2c28d0b5128d77b38e329da00658c22f127437ba47c79ac71f34d6c4fda37c61` |
| `src/storage/file.rs` with the cross-device fixture | `163b56d7ca532dd4a31b1b9c70d95e967f2410de319c6ea0b36377ecac9fcd12` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/file.rs:318:17– | 10830..10832 | if | open_flags | The native path tests distinguish success, Open/ENOENT and Create/EEXIST by operation and errno. |
| E | weekend-db::weekend_db | src/storage/file.rs:348:9– | 11775..11778 | for_iteration | scratch | The 16-byte identity produces all 32 expected hex digits followed by the exact suffix. |
| E | weekend-db::weekend_db | src/storage/file.rs:36:9– | 1178..1183 | match | retry | Two EINTRs precede success. Terminal native errors preserve the operation and errno. |
| E | weekend-db::weekend_db | src/storage/file.rs:349:13– | 11818..11821 | for_iteration | scratch | The expected name distinguishes both nibbles in order and verifies loop termination. |
| E | weekend-db::weekend_db | src/storage/file.rs:414:9– | 13733..13735 | if | event | An absent observer permits the operation. Healthy observers count calls and a poisoned mutex stops the action. |
| C | weekend-db::weekend_db | src/storage/file.rs:414:12– | 13736..13739 | pattern_test | event | Some and None also determine the enclosing if-let. |
| E | weekend-db::weekend_db | src/storage/file.rs:122:9– | 3985..3987 | if | drop | A duplicate descriptor remains live across drop. The competing open succeeds after implicit release. The explicit release arm also reopens. |
| C | weekend-db::weekend_db | src/storage/file.rs:148:12– | 4687..4690 | pattern_test | lock | The coupled if-let releases the stale inode on failed reacquisition. The original name claims successfully. |
| I | weekend-db::weekend_db | src/storage/file.rs:216:77– | 6921..6922 | try_propagation | new_in | Slice rsplit on a byte separator yields at least one segment, including for an empty slice. The next guard rejects an empty name. |
| E | weekend-db::weekend_db | src/storage/file.rs:230:17– | 7592..7594 | if | new_in | A missing parent yields OpenDirectory/ENOENT and a regular-file parent yields ENOTDIR. Successful parent opens reach the leaf. |
| E | weekend-db::weekend_db | src/storage/file.rs:282:37– | 9446..9447 | try_propagation | acquire_open_lease | Linux observes Lock/Busy against a competing owner, then succeeds after release. macOS takes the lease at open and this helper succeeds. |
| E | weekend-db::weekend_db | src/storage/file.rs:290:22– | 9865..9870 | match | check_lease | Missing, matching and final-symlink names respectively return Busy, success and Invalid. |

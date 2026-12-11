# Administrative CLI decision audit

The [original command-line audit](command-line.md) defines group A1.
Nineteen rows retain their original owner, decision kind, conditions and
alternatives at the current offsets. The expanded dispatch, export helper
call and Windows compact guard have separate rows. The Unix compact guard
has a matched command and an unknown command with the same arity. Its
mutations reject a supported command or accept the unknown one. Busy-file
compaction and scripted lock and write failures check the propagated errors.

| Source | SHA-256 |
| --- | --- |
| `tools/admin.rs` | `5bf45aecb59283e8d3f5c3192fcc01fdf0abe983219402f2b7daba31a40611fb` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend-admin | tools/admin.rs:24:5– | 717..722 | match | run | Process fixtures exercise dispatch by arity, each supported command and the invalid arm. |
| P | weekend-db::weekend-admin | tools/admin.rs:25:43– | 772..792 | match_guard | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:26:87– | 884..885 | try_propagation | run | A1 |
| P | weekend-db::weekend-admin | tools/admin.rs:35:28– | 1305..1323 | match_guard | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:36:70– | 1398..1399 | try_propagation | run | A1 |
| E | weekend-db::weekend-admin | tools/admin.rs:46:13– | 1807..1810 | for_iteration | run | A1 |
| C | weekend-db::weekend-admin | tools/admin.rs:64:25– | 2460..2480 | match_guard | run | Native Windows debug and release reject compact as UnsupportedPlatform and an unknown command of the same arity as Invalid. Both preserve the file. |
| P | weekend-db::weekend-admin | tools/admin.rs:65:43– | 2571..2614 | match_guard | run | A1 |
| C | weekend-db::weekend-admin | tools/admin.rs:65:43– | 2571..2614 | short_circuit_or | run | A1 |
| P | weekend-db::weekend-admin | tools/admin.rs:66:25– | 2644..2646 | if | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:67:77– | 2745..2746 | try_propagation | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:69:78– | 2845..2846 | try_propagation | run | A1 |
| P | weekend-db::weekend-admin | tools/admin.rs:77:43– | 3080..3099 | match_guard | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:78:80– | 3184..3185 | try_propagation | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:79:67– | 3253..3254 | try_propagation | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:80:44– | 3299..3300 | try_propagation | run | Logical CLI export checks delivered bytes. The callee checks lock, write and sync errors with its scripted ByteStore. |
| P | weekend-db::weekend-admin | tools/admin.rs:84:43– | 3424..3443 | match_guard | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:85:86– | 3534..3535 | try_propagation | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:89:52– | 3728..3729 | try_propagation | run | A1 |
| D | weekend-db::weekend-admin | tools/admin.rs:90:81– | 3811..3812 | try_propagation | run | A1 |
| P | weekend-db::weekend-admin | tools/admin.rs:218:5– | 8078..8080 | if | main | A1 |
| C | weekend-db::weekend-admin | tools/admin.rs:218:8– | 8081..8084 | pattern_test | main | A1 |

### Linux metadata and final sync failures

At `1c6b690` the native CLI recorded the successful syscall for each file descriptor, replayed the same operation with EIO injected at that call, and verified the failure on the expected file. Failing the input metadata read returned `Io` before import created a destination. Failing the final output sync returned `Io` without a success message, although the bytes were already readable. Both operations then succeeded on retry and reproduced the golden stream. Each substitution that remapped the error to `Invalid` failed the status assertion in debug and release on Linux arm64. [Restored evidence checksum](admin-stream-io-1c6b690.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend-admin | tools/admin.rs:174:67– | 7021..7022 | try_propagation | run | EIO on fsync for the exported file, followed by successful retry. |
| E | weekend-db::weekend-admin | tools/admin.rs:179:87– | 7274..7275 | try_propagation | run | EIO on statx for the opened logical input, followed by successful retry. |

### Import length on 32-bit Linux

At `6e38704`, the i686 GNU executable under QEMU opened a sparse 4,294,967,296-byte input. The CLI returned `Limit` before creating the destination. With the same file shortened to an 80-byte invalid header it returned `UnsupportedFormat`. Remapping the width error to `Invalid` and truncating the length to zero both failed the exact-status assertion in debug and release. This test exercises CLI validation before file-adapter selection. [Restored evidence checksum](admin-i686-6e38704.sha256)

| Source | SHA-256 |
| --- | --- |
| `tools/admin.rs` | `f8f01fe080562851c7526b5cf9ff4f53ec8ec383ae2159699544532a3d89326b` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend-admin | tools/admin.rs:180:63– | 7345..7346 | try_propagation | run | 32-bit metadata length overflow and short-input control on the same inode. |

### Current dispatch across native platforms

At 7262b10 the same two-argument command shape and the same valid database distinguished unknown from compact on Windows. Each refusal preserved every file byte. Unix exercised successful and busy in-place compaction and compared the resulting bytes with the API. The command tests exercised each arm as follows.

| Invocation | Observable outcome |
| --- | --- |
| migrate, migrate-to | A valid copy reopened as format 3. Unix also replaced in place. Windows returned UnsupportedPlatform for in-place migration. |
| check, compact, unknown | Check listed the retained root. Unix compacted the file. Windows refused compact. Unknown returned Invalid. |
| backup, restore, salvage | Each new destination re-exported the exact golden stream including its retained view. Occupied destinations remained byte-identical. |
| export-stream, import-stream, export, import | Each import/export pair reproduced the complete golden bytes. Invalid input and occupied destinations reached the expected refusal. |

| Source | SHA-256 |
| --- | --- |
| `tools/admin.rs` | `f8f01fe080562851c7526b5cf9ff4f53ec8ec383ae2159699544532a3d89326b` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend-admin | tools/admin.rs:72:5– | 2543..2548 | match | run | Each command shape, both platform-specific compact arms and the fallback have native process evidence. |
| C | weekend-db::weekend-admin | tools/admin.rs:139:25– | 5300..5320 | match_guard | run | Native Windows distinguishes compact from unknown with identical arity and file bytes. |

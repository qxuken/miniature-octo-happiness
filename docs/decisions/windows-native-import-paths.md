# Windows path admission and publication of a logical import

The native path fixture calls drive with a relative path, regular drive path,
verbatim drive path, UNC share and device prefix. The public factory covers
overlong input, embedded NUL, invalid trailers, a drive-only path and invalid
leaf characters. The native file suite verifies a successful reopen, the
original OS error for a failed open, and both current and retained roots.

The streaming import suite publishes to an absent destination and checks the
reopened data. A second import to an existing destination returns Io and
preserves the original bytes. The Windows publisher calls MoveFileExW with
write-through and without replacement. This is evidence for the native return
code and destination contents. Physical power-loss qualification remains separate.

In this private publish function, the input destination is the same immutable
Path that already passed file_name and validate_leaf before staging. Windows
canonicalization succeeded before conversion of the existing source to UTF-16,
so it has no interior NUL. Joining the validated destination leaf to its
canonical parent also introduces no NUL. Both wide conversions therefore have
a terminated output for the native call.

The native job checked out 270e52b. Replay matched five source and test files
to its Git tree and verified five named tests in both debug and release engine
or integration executables. [Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48750390221/job/149864393451)

| Source | SHA-256 |
|---|---|
| `src/storage/windows.rs` | `bed8089d95f6ccdbab7b32bf0ec6a527479de3a8abfe2a928fbfbda5605fc740` |
| `src/storage/windows_path.rs` | `74eab9df1d4c9aa0314f79e75bd68986429d7863079af68df3795a5b2e35f9fe` |
| `src/storage/logical/stream.rs` | `c27e2899651cb77aa718067e211d7760af7be14247d90385c925d3c5de5743da` |
| `src/storage/logical/stream.rs` after appending the Windows publication fixture | `d8fb31740645570100918e50e0a1431795e38786068899ef463d4868c8b056ca` |
| `src/storage/logical/stream.rs` with the Windows volume-root fixture | `7e2680a06dcf44dc08eb00b208a3e9a68f9f82077b5bbf26bbe2840671f973e8` |
| `tests/files.rs` | `43eb35eab3e6c0dca33eb7d7c32c4f217ffa637b2dbdc0bf42d8a00ff1c08e37` |
| `tests/logical_stream.rs` | `4df4dab35872270fd053a54d0f5aac6c066573966ac1a505b1a1133afd61d6d4` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| E | weekend-db::weekend_db | src/storage/windows.rs:63:5– | 1945..1950 | match | drive | The relative name has no prefix. Both drive spellings have one. |
| E | weekend-db::weekend_db | src/storage/windows.rs:64:44– | 2021..2026 | match | drive | Both drive spellings return C. UNC and device prefixes return UnsupportedPlatform. |
| E | weekend-db::weekend_db | src/storage/windows.rs:212:20– | 6785..6786 | try_propagation | open_impl | The public factory preserves the unsupported prefix error. The native local path reopens. |
| E | weekend-db::weekend_db | src/storage/windows.rs:213:54– | 6841..6842 | try_propagation | open_impl | Invalid trailers and embedded NUL return Invalid. The UTF-16 limit returns Limit. |
| E | weekend-db::weekend_db | src/storage/windows.rs:214:58– | 6901..6902 | try_propagation | open_impl | The drive-only C: string passes whole-path admission and has no leaf. |
| E | weekend-db::weekend_db | src/storage/windows.rs:215:42– | 6945..6946 | try_propagation | open_impl | A wildcard in a nonempty leaf returns Invalid. Ordinary names pass. |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:129:60– | 3921..3922 | try_propagation | publish | The same immutable destination supplied its file name successfully before staging. |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:132:9– | 4048..4050 | if | publish | Both callers supply canonical or validated components with no interior NUL. |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:138:28– | 4185..4186 | try_propagation | publish | The canonical existing source contains no NUL. |
| I | weekend-db::weekend_db | src/storage/logical/stream.rs:139:33– | 4220..4221 | try_propagation | publish | The canonical parent and validated destination leaf contain no NUL. |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:141:5– | 4297..4299 | if | publish | The native move publishes to an absent destination and refuses replacing an existing file. |

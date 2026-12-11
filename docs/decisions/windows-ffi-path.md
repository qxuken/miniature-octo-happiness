# Windows FFI path encoding

The C path adapter accepts a nonempty UTF-8 name on Windows. Its existing
native unit test passes the one-byte name "x" and rejects a standalone
0xff byte with Invalid. Both inputs pass the pointer, length and embedded-NUL
guards before reaching UTF-8 decoding.

The debug and release engine test executables on windows-latest each passed
`ffi::decision_tests::native_path_length_boundary_and_encoding_contract`.
The job checked out integration commit 270e52b. The hosted src/ffi.rs blob
matches the current file byte for byte. This closes the native runtime
evidence gap recorded by the earlier FFI boundary review.
[Native Windows job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48750390221/job/149864393451)

| Source | SHA-256 |
|---|---|
| `src/ffi.rs` | `19a6c1c6638dbe50020c85fe9a5edf47ba036727c91d4bef61566151e286b02a` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| E | weekend-db::weekend_db | src/ffi.rs:257:70– | 8386..8387 | try_propagation | path | The ASCII path succeeds and a lone 0xff propagates Invalid on native Windows in debug and release. |

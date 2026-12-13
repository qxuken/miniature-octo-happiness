# Native Windows logical import path refusals

The MSVC minimum-Rust run checked out integration commit 9d9782b. Debug and release workspace tests ran on x86-64 Windows with NTFS. Both executions passed the early-path regression. Its four failed imports consumed exactly the 32-byte logical header and identity and left the directory empty. A valid retry installed the fixture and reproduced the original logical export byte for byte. The delivered package includes the exact tested source and test files.

| Source | SHA-256 |
| --- | --- |
| `src/storage/logical/stream.rs` | `c27e2899651cb77aa718067e211d7760af7be14247d90385c925d3c5de5743da` |
| `src/storage/logical/stream.rs` after appending the Windows publication fixture | `d8fb31740645570100918e50e0a1431795e38786068899ef463d4868c8b056ca` |
| `src/storage/logical/stream.rs` with the Windows volume-root fixture | `7e2680a06dcf44dc08eb00b208a3e9a68f9f82077b5bbf26bbe2840671f973e8` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:185:91– | 5680..5681 | try_propagation | import_logical_stream | An overlong path returns Limit and embedded NUL returns Invalid. A valid path reaches staging. |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:187:58– | 5793..5794 | try_propagation | import_logical_stream | A drive prefix alone passes initial UTF-16 validation but has no final component. It returns Invalid. |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:188:10– | 5819..5820 | try_propagation | import_logical_stream | A colon in the final component fails leaf validation. The ordinary leaf permits the verified retry. |

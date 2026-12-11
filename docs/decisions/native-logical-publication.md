# Native logical import publication failures

At `e345a78` the extended importer restored the golden stream on a private 2 MiB Linux tmpfs. The runner filled the volume, then released one 4096-byte block per attempt. With nine blocks released, the staged descriptor contained the complete expected header and both root slots were zero. Native diagnostics reported a write with ENOSPC. The importer returned `Io` and removed staging. After freeing the ballast, retry reproduced the golden logical stream byte for byte.

Remapping the error from `Storage::finish_creation` to `Invalid` changed the observed status. Debug and release both caught the substitution. A separate macOS APFS scratch-volume experiment observed earlier refusals followed by success and furnished no witness for this boundary. The [archive checksum](extended-import-enospc-e345a78.sha256) covers the Linux baselines, control, source and exploratory macOS logs.

To reproduce, start the Docker Linux runner with `--tmpfs /trial:size=2m`, set `WDB_IMPORT_SPACE_VOLUME=/trial` and run in debug and with `--release`.

```sh
cargo +1.100.0 test --locked --offline -p weekend-db --all-features --test logical_stream \
  extended_import_refuses_a_full_disk_after_writing_the_file_header -- --ignored --exact --nocapture
```

| Source | SHA-256 |
| --- | --- |
| `src/storage/logical/stream.rs` | `d8fb31740645570100918e50e0a1431795e38786068899ef463d4868c8b056ca` |
| `src/storage/logical/stream.rs` with the Windows volume-root fixture | `7e2680a06dcf44dc08eb00b208a3e9a68f9f82077b5bbf26bbe2840671f973e8` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:245:10– | 7568..7569 | try_propagation | import_logical_stream | The native full-volume fixture refuses after header creation and retries successfully. The error remap is caught in both Linux profiles. |

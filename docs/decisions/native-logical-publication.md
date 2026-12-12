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
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:91:69– | 2515..2516 | try_propagation | new | A traced native entropy refusal propagates from staging before creating the directory. |

### Staging identity refusal on Linux

At `e6fb78c` a traced child received EIO on the engine’s 16-byte `getrandom` request. The public importer returned `Io` with native operation `Random` and raw errno 5 after reading 32 bytes. The destination directory remained empty. In the parent process a retry with normal entropy restored the same stream and re-exported it byte for byte. The control remapping the staging identity error to `Invalid` failed the named status assertion in debug and release. The [archive checksum](staging-entropy-e6fb78c.sha256) covers the frozen source, substitution, runner and results. This is a Linux syscall fault-injection result.

With strace installed, run `cargo +1.100.0 test --offline --locked -p weekend-db --all-features --test logical_stream import_propagates_entropy_failure_before_creating_a_stage -- --ignored --exact` in both profiles. The parent checks that the child actually ran the test and that strace recorded an injected EIO.

### Windows publication mutation qualification

At `d61ee94`, both baselines passed and both error-remapping controls failed the expected assertion in debug and release on x86_64 Windows MSVC. Review of the downloaded artifact verified the Git revision and tree, the four baseline and four mutant executable hashes, the original and substituted source hashes, and the captured outputs. The downloaded ZIP matched GitHub's artifact digest. [Native job](https://github.com/qxuken/miniature-octo-happiness/actions/runs/48877211794/job/150310344436) · [Archive checksum](windows-logical-publication-d61ee94.sha256)

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:124:65– | 3748..3749 | try_propagation | publish | An absent source returns Io. An existing staged file publishes. The canonical-source control returns Invalid and fails the assertion. |
| E | weekend-db::weekend_db | src/storage/logical/stream.rs:128:31– | 3860..3861 | try_propagation | publish | The volume root lacks a staging grandparent and returns Invalid. A staged source has a grandparent. The staging-parent control returns Io and fails the assertion. |

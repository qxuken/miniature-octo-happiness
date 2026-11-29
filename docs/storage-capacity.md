# Migrating and growing packed files

Existing v2 and v3 files keep their format when opened or compacted. The migration commands preserve store identity, record revisions, retained roots and the next collection and retention IDs. Close database handles before running them.

```sh
weekend-admin migrate-to old.wdb new.wdb v3
weekend-admin migrate old.wdb 1GiB
```

The first command creates and verifies a separate destination on macOS, Linux or Windows. A failed copy may leave a partial destination. The second uses the existing macOS/Linux atomic exchange and directory sync protocol to install the verified copy at the original name. Windows supports copying to a new name. Keep space for the old and new images during migration. A downgrade must fit all reachable roots at the target capacity.

Choose `v3` for packed 64 MiB files or `64MiB`, `256MiB`, `1GiB`, or `unbounded` for format 4. Rust can select the latter at creation with `DatabaseOptions::with_file_capacity(storage::FileCapacity::GiB1)`. C and Odin provide `wdb_file_create_with_capacity` with capacity in bytes and zero for unbounded growth. Memory limits still apply. File offsets are bounded by the host's signed offset range, and the existing per-value and collection limits apply.

Format 4 extends the packed layout with a capacity in the checksummed header and a zero legacy object-count field. Top-level byte values larger than 4,032 bytes occupy separate kind-6 objects. Leaf tag 8 stores the object's offset, byte length and expected object CRC as three little-endian u64s. A witnessed read-only open verifies the descriptor and object header and reads the payload on first access. Writable open and explicit full check verify every reachable payload, including retained-only bytes. Nested values retain the inline packed encoding. Recovery indexes reachable extents in sorted blocks and checks neighboring intervals for overlap. Fresh offline copies stream into their unpublished destination, remapping shared offsets across roots.

## Qualification

At storage checkpoint `0601618`, the 64 MiB reader opened a densely written **4,328,767,488-byte** native macOS file in **3.97 ms**, fully checked it in **2.72 s** and peaked at **2,116,669 engine bytes** in the measured run. An 8 GiB sparse-offset fixture used **32,312 engine bytes**. The fixed-capacity tests fill the last 16 KiB with one commit and verify the first refused commit leaves the preceding revision readable.

The one-follower workload exercised a **1,014,595,584-byte** primary, including rejection by the default 64 MiB transfer policy, explicit admission, restart, verification of current and retained values, backup and restore. Its measured native macOS reader peaked at **1,194,920 engine bytes**. Separate million-key coverage compares every row of both generations. A local commit and the follower's installation receipt remain separate events.

The migration process-interruption test terminates a child before and after 11 copy and replacement operations, then reopens the canonical file and retries. Linux qualification also fills a bounded ext4 filesystem and checks the native ENOSPC result and retained data after retry. Raw and structured fuzz targets include deterministic v3 and v4 seeds. These runs exercise process interruption and simulated failures; actual device power-loss qualification remains on the production roadmap.

[Native capacity tests](../tests/storage_capacity.rs) · [Packed directory format](packed-directory.md)

[Packaged warm and cold reader measurements](capacity-package-bench.md) · [External blob budget and relocation regressions](../tests/packed_blobs.rs)

The first Windows run at `7642aba` verified both million-key generations after reopen. A one-key edit appended 16,384 bytes. Reader peak was 4,416,144 bytes, reopen took 364 ms and full check took 326 ms. The job timed out while creating the dense 4 GiB fixture. The write path split contiguous appends at every 4 KiB boundary, issuing over a million write-through requests for the fixture payload alone. Windows now opts into larger positional writes between the same durability barriers. Byte stores that use the default schedule still receive region-bounded writes.

## Streaming a file into one record

Use a format-4 database and raise the logical byte, value and transaction limits for the largest file the application accepts. A value weighs its payload length plus 16 bytes. The transaction also charges for its key, write and observation. File capacity must accommodate both versions during replacement and any retained history. The database allocator charges the upload buffer to the live-byte budget. Windows uploads request up to 1 MiB and fall back to 64 KiB when the budget cannot admit the larger buffer. Linux and macOS uploads and all streaming reads use at most 64 KiB.

```rust
let source = std::fs::File::open("recording.bin")?;
let length = source.metadata()?.len();
let revision = db.put_blob(collection, b"recording", length, source)?;

let mut destination = std::fs::File::create("recording.tmp")?;
assert_eq!(
    db.snapshot().copy_blob(collection, b"recording", &mut destination)?,
    Some(length)
);
```

Each large upload holds the writer gate and consumes the declared prefix of its input. A short source fails before publication. A process exit during upload can leave unreachable tail bytes. The existing publication barriers select the completed revision, and compaction reclaims the tail. A reader verifies the object's CRC through its padding before reporting success. An application exporting to a permanent filename should write to a temporary file and install it only after a successful return.

The native macOS release test used the same **64 MiB engine live-byte limit** for writes, reads, reopening, backup, restore and compaction. Peak figures below are database allocator high-water marks, excluding the caller, process runtime and filesystem cache.

| Payload bytes | Write time | Peak engine bytes on writing handle | SHA-256 |
| ---: | ---: | ---: | --- |
| 1,000,000,000 | 1.39 s | 66,472 | `ca120e80fe0b8e44ec2749e228db0a687d479efcb41eb83e189cff3ebd3d01e2` |
| 2,147,483,645 | 2.39 s | 82,786 | `92373461dc34b164a87797698b2169bd2dde7bc8f2c8702d525d6b30c5e473c2` |

A child exited after supplying 192 KiB of the replacement. The next writable open selected the preceding revision, and both its current and retained reads matched the first digest. After a successful retry, the current value matched the second digest and the retained snapshot matched the first. The same pair matched after reopening the original, backup, restored image, compact copy and in-place compacted file. Hashing both values took 8.00–8.54 s per image with a peak of 67,322 engine bytes in the measured run.

```sh
cargo test --release --locked -p weekend-db --all-features --test storage_capacity \
  streaming_blobs::native_streaming_lifecycle -- --exact --ignored --nocapture
```

### Windows upload batching

The Windows file adapter opens a write-through handle and advertises a 1 MiB transfer window. The original BLOB uploader supplied 64 KiB at a time. A request crossing a window boundary split again. In a 4 MiB upload the adapter received 68 payload writes. Filling the buffer to the next boundary reduced that count to five. The regression compares the entire durable image against a 128 KiB-budget run that takes the smaller-buffer path.

The comparison below ran both encoders on one hosted Windows VM with fresh files, the same deterministic inputs, SHA-256 verification, and a 64 MiB database budget. The first timer includes retaining the first snapshot. Peak bytes are allocator high-water marks on the writing handle. [Paired benchmark and logs](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46281324341)

| Bytes | Original | Batched | Speedup | Batched peak |
| ---: | ---: | ---: | ---: | ---: |
| 1,000,000,000 | 57.96 s | 7.08 s | 8.18× | 1,049,504 B |
| 2,147,483,645 | 119.85 s | 24.85 s | 4.82× | 1,050,023 B |

A separate Windows VM ran a single sweep with 1, 4 and 8 MiB windows. The first write took 13.24, 6.00 and 5.76 s respectively. The replacement took 13.05, 12.44 and 12.39 s. The selected 1 MiB window fits the existing adapter contract. For the larger payload, quadrupling scratch space saved 0.61 s on that runner. These are single-run measurements and hosted disk throughput varies. [Window-size experiment](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46282276754)

Write-through remains enabled. The engine still synchronizes appended data, the selected root slot, and its acknowledgment witness in order. The process-interruption test now supplies 1 MiB plus 192 KiB before exiting so it exercises an incomplete replacement with bytes already on disk.

Native qualification at `dff77a1` passed on Windows, Linux and macOS. The first write and replacement took 7.81 and 16.21 s on Windows versus 3.62 and 7.29 s on Linux. Windows peaked at 1,049,927 engine bytes on the writing handle and 67,314 bytes on the reader. Reopen after the child exit recovered the previous revision. After retry, hashes matched for current and retained values in the reopened original, backup, restored image and compact copy. Linux and macOS also passed in-place compaction. [Native qualification](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46281263206)

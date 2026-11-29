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

## Durable bookmark capacity

The format-4 file test sets a 64 MiB engine live-byte budget and uses the same one-key collection throughout. In the shared case all bookmarks reference one snapshot. In the distinct case each bookmark follows an edit to that key. The final edit changes a fixed-width unsigned value. The test compares committed file lengths before and after that edit, reopens the file, compacts to a fresh file, then reopens the copy. Both opens check the current revision and value and every bookmark's ID, revision and value.

| Bookmarks | One-key append | Compacted file | Writer peak | Reopen peak | Compaction peak |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 16,384 B | 36,864 B | 27,583 B | 17,234 B | 18,356 B |
| 10,000 on one revision | 16,384 B | 1,376,256 B | 301,818 B | 995,644 B | 1,858,200 B |
| 10,000 distinct revisions | 16,384 B | 124,243,968 B | 9,440,965 B | 11,385,770 B | 20,131,636 B |

The table gives native macOS release measurements. Memory is the database allocator high-water mark for each handle. The compacted copy reopened with the same peak as its source. The Docker Linux arm64 run on ext4 produced identical append and compacted file sizes in all three cases. Its distinct-history peaks were 9,440,957 B for writing, 11,385,762 B for reopening and 20,131,620 B for compaction. The first Linux run exhausted the Docker volume. The retry used the same binary after freeing space. This initial run preceded the removal of the separate 16,384-entry DATA index limit. DATA history now grows against available address space and the engine memory budget.

After removing the DATA index bound, the macOS release workload verified **20,000 distinct retained revisions** and the current key after reopening the source and its compacted copy. The one-key edit appended 16,384 bytes with zero bookmarks, 10,000 shared bookmarks, and 20,000 distinct bookmarks. The 20,000-revision run peaked at 18,863,133 B while writing, 22,767,234 B on each reopen and 40,257,764 B during compaction under the 64 MiB engine budget. The compacted file occupied 248,446,976 B.

```sh
cargo test --release --locked -p weekend-db --all-features --test bookmark_capacity \
  retained_roots_beyond_legacy_data_limit -- --exact --ignored --nocapture
```

## Replication and logical transfer beyond the original limits

A native macOS release run shipped a 1,094,877,184-byte compact snapshot of a 1,099,145,216-byte primary. The follower first refused the transfer at its default 64 MiB admission limit and reported no receipt. After explicit admission it verified and installed the image. Its durable receipt survived reopening, and current and retained values matched after backup and restore. The database live-byte budget was 64 MiB.

The logical format 1 round trip exported 73,561,800 bytes and 17,640 inline nodes, restored into format 4 and reproduced the exact stream. The test configured a 768 MiB engine budget for whole-image processing. Three independent refusal cases left the destination absent when the stream exceeded its byte allowance, node allowance or selected physical capacity.

```sh
cargo test --release --locked -p weekend-db --all-features --test storage_capacity \
  -- --ignored --nocapture gib_capacity_end_to_end expanded_logical_capacity
```

## Native Linux and Windows qualification

The focused `history-and-transfer` profile runs three release workloads per platform. Each history reopen checks the head and all 20,000 bookmark IDs, captured revisions and stored values, once on the source and again on the compacted copy. Each run compares the final one-key append with zero bookmarks and with 10,000 bookmarks on a shared revision. Memory figures are database allocator high-water marks in bytes. [GitHub Actions run](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46296050904)

| Platform | One-key append in all three cases | Distinct-history writer peak | Reopen peak, original and compacted | Compaction peak | Compacted file | Distinct workload elapsed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Linux x64 | 16,384 | 18,863,125 | 22,767,226 | 40,257,748 | 248,446,976 | 32.49 s |
| Windows x64 | 16,384 | 18,863,125 | 22,767,226 | 40,257,748 | 248,446,976 | 1,226.17 s |

Both followers refused the snapshot under default admission, then installed **1,094,877,184 bytes** after opt-in. Each reopened follower reported its durable receipt. The source measured **1,099,145,216 bytes**, and current and retained values matched after backup and restore.

| Platform | Source reader peak | Open | Full check | Whole workload, including setup, transfer, backup and restore |
| --- | ---: | ---: | ---: | ---: |
| Linux x64 | 226,712 B | 1.64 ms | 749 ms | 48.93 s |
| Windows x64 | 226,712 B | 4.98 ms | 947 ms | 312.79 s |

Both platforms reproduced the same **73,561,800 logical bytes and 17,640 nodes** after restore and re-export. Each checked the three refusal cases before destination creation. The logical workload allowed 768 MiB of engine memory. The history and follower workloads used 64 MiB.

## Where retained-history time goes

The 20,000-distinct-revision workload alternates an edit commit with a durable bookmark. That makes 40,000 separate publications, each with an append sync, a slot sync and a witness sync. After the writer closes, the test opens the source, verifies every bookmark, opens it again for compaction, verifies the compacted copy, and checks every bookmark again. The phase probe times native adapter calls with the selected read and write windows. Read and write times are elapsed time inside the adapter, including the OS. Engine memory peaks exclude the test instrumentation and filesystem cache.

| Native runner | 40,000 publications | Publication writes / syncs | Compact and verify copy | Destination write calls | Other opens and bookmark checks | Whole workload |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Linux, baseline | 32.40 s | 0.81 / 30.14 s | 2.38 s | 181,960 | 1.91 s | 36.80 s |
| Linux, candidate | 22.92 s | 0.65 / 21.30 s | 2.14 s | 181,960 | 1.39 s | 26.50 s |
| Windows, baseline | 684.20 s | 421.18 / 259.34 s | 768.69 s | 181,960 | 3.16 s | 1,456.24 s |
| Windows, candidate | 529.71 s | 320.18 / 206.65 s | 15.26 s | 4,034 | 2.41 s | 547.50 s |

Both Windows runs issued 120,000 publication syncs. Each compacted image was 248,446,976 bytes. A one-key edit appended 16,384 bytes in all three bookmark configurations. The distinct workload peaked at 40,257,748 engine bytes under the 64 MiB cap. Every ID, revision and value was checked after reopening both images. The full before and after jobs ran on separate hosted machines, and publication time varied even with the same protocol. [Baseline](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46299717270) · [Candidate](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46299930720)

The Windows adapter uses a write-through handle. Its old compact encoder issued separate writes for small object headers, payloads and alignment padding. The optimized fresh-copy encoder accumulates adjacent objects up to 64 KiB when the destination advertises a wider write window. It drains the prefix before relocating an external BLOB and before publishing any header or slot. The buffer uses the selected database allocator and can drain and switch to direct writes when growth reaches the live-byte budget.

For a controlled comparison, the 512-revision test compacted the same open file four times on **one Windows runner**. The direct path took 39.24 s and 32.12 s. The two batched copies between them took 1.12 s and 0.84 s. Destination write calls fell from 4,681 to 111. Each copy wrote 6,410,240 bytes including metadata rewrites, performed three syncs, and produced a byte-identical file. On one Linux runner the corresponding direct copies took 30.58 and 30.32 ms, and the batched copies took 25.20 and 22.06 ms. Linux retains its native region-sized transfer policy. The paired test explicitly supplies both windows. [Same-runner comparison](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46300228603)

The fault regression forces a short write and a durable partial write in a combined tail request. The short write resumes to produce the exact image. After the partial-write failure the destination has no published root and a fresh retry recovers both current and retained values. A separate allocator regression checks provider refusal and budget-limited fallback.

```sh
cargo test --release --locked -p weekend-db --all-features --test bookmark_capacity profile_distinct_bookmarks -- --exact --ignored --nocapture
```

### Windows existing-file publication A/B

One Windows runner executed four release rounds in A/B/B/A order. Each
round reopened a write-through-created database, edited a key 512 times,
and retained each new revision. Only the writable existing-file handle's
write-through flag varied. Each edit and each retain issued exactly three
flushes before returning (3,072 per round). Times below are milliseconds,
using nearest-rank percentiles per round.

| Round | Existing-file writes | Edit p50 / p99 | Retain p50 / p99 | Publication total (s) |
|---|---|---:|---:|---:|
| 1 | Write-through | 11.45 / 28.26 | 11.41 / 41.01 | 13.67 |
| 2 | Buffered | 9.79 / 23.87 | 9.71 / 15.01 | 10.56 |
| 3 | Buffered | 9.82 / 22.17 | 9.74 / 23.76 | 10.52 |
| 4 | Write-through | 11.45 / 17.31 | 11.40 / 16.65 | 12.47 |

Buffering cut mean round time by 19.4%. The tail results overlap.
Both modes issued 3,082 writes totaling 22,941,696 bytes per round.
Write time fell from 7.22–8.46 s to 0.028 s, while flush time rose from
5.13–5.17 s to 10.40–10.45 s. Both peaked at 507,939 engine-accounted
bytes under a 64 MiB cap. Reopen verified the current root and all 512
retained revisions and values in each round.

The native interrupt suite passed 85 boundary/acknowledgment cases in
each mode, including interrupted edits, retain/release, and recovery.
It reopened the file after writer termination and checked current and
retained data. These results cover process loss on a running OS. Host
power loss remains unqualified. Write-through remains the default.
[Windows job, source b6e71db](https://github.com/qxuken/miniature-octo-happiness/actions/runs/46305706002/job/141480433542)

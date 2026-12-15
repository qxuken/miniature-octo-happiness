# Weekend DB architecture review

See [current support](current-support.md) for the follow-up implementation. The findings below describe the reviewed revision.

Reviewed 14 December 2026 at [822c4c5f](https://github.com/qxuken/miniature-octo-happiness/commit/822c4c5fd6a67435ce4fce4ceb3fce8b9bca8145) on macOS arm64 with Rust 1.100.0. This is a whole-system review of the tracked project. It uses the [design](../DESIGN.md), [production scope](production-pr-roadmap.md), public interfaces, operations guides and tests as the contract. The untracked night-ledger prototype is outside this review.

**Keep the single writer, immutable snapshots and separate follower receipt. Fix the paths that bypass their common rules.** A file that accepts an application’s data needs a supported route through reopen, inspection, backup, restore and replication. A failed command needs to tell the caller which state changed and whether retry is safe. The project has strong tests within individual modules. Running workflows across modules exposed failures even when the entire standard suite passed.

I found no demonstrated loss of an acknowledged commit, false remote acknowledgment or violation of the tested CRDT convergence rules. This pass does not establish Rust memory soundness, full MC/DC, hardware durability or release readiness.

[System map](#system-map) · [Storage and data contracts](#spec) · [API and operational findings](#standards) · [Simplification options](#where-to-simplify) · [Delivery order](#suggested-delivery-order) · [Reproduce the results](architecture-review-probes.md)

## Evidence

- A clean local clone passed `cargo +1.100.0 test --offline --locked --workspace --all-features` with **1,578 passed, 0 failed, 21 ignored** across 73 test summaries. Ignored work includes large-capacity, native device, maintenance, external-fixture and helper cases.
- Ran the raw task and typed Rust examples, task demo, StudyProgress and policy migration. Repeat sync left both Study peers at revision 4. Compiled and ran the C memory and file examples against the debug shared library and the Odin plus wgpu example.
- Ran [a separate public client and CLI reproductions](architecture-review-probes.md) in temporary directories. The small client also ran in release mode. Byte counts are file lengths or the engine’s charged live bytes as labeled. They exclude process RSS and filesystem block usage.
- **Reproduced** means this review exercised the behavior. **Test** names an existing check that ran. **Trace** means a source path with an explicit follow-up test. **Historical** refers only to the linked earlier evidence. The pass covered each subsystem at its public interfaces and selected internals. It did not inspect every branch or rerun Linux, Windows, C++, native qualification, the fuzz campaign or real power cuts.

## System map

```mermaid
flowchart TB
  app[Task CLI] --> typed[Typed models and migrations]
  macros[Derive macros] --> typed
  macros --> peer[Two actor CRDT replica]
  study[Study peer] --> peer
  typed --> schema[Schema descriptors and indexes]
  schema --> api[Database and transactions]
  peer --> api
  clients[Local client processes] --> coord[Write coordinator and receipts]
  coord --> api
  rust[Rust clients] --> api
  native[C and Odin] --> ffi[Opaque handles and C ABI]
  ffi --> api
  api --> root[Immutable heads, values and retained catalog]
  api --> pub[Writer gate and publication]
  root --> pages[In memory trees or paged records]
  pub --> codec[V2 objects, V3 pages, V4 pages and BLOBs]
  pages --> codec
  admin[Inspect, compact, migrate, backup, salvage, logical transfer] --> codec
  policy[Allocator and live budget] -.-> api
  policy -.-> codec
  codec --> io[ByteStore and exclusive lease]
  io --> disk[Simulator or native filesystem]
  root --> export[Verified snapshot export]
  export --> tls[Authenticated transfer]
  tls --> follower[Passive follower images and manifest]
  follower --> ack[Separate durable receipt]
  follower --> io
  tools[xtask, simulators, oracles, CI and release evidence] -.-> api
  tools -.-> admin
  tools -.-> tls
```

The key design choice is **who can authorize a write**. Each database has one publishing authority. Reason separately about how many callers can submit work, which data they may edit offline, and where a successful result is durable.

| Use case | Appropriate system | Guarantee and limit | Validation |
|---|---|---|---|
| Threads edit independent records | [Engine](../src/engine.rs), [trees](../src/tree.rs) and [values](../src/value.rs) | Immutable base and private overlay. The writer validates and rebases. A missing key or scan observes the collection. A new transaction may be needed after conflict. | Workspace transaction, overlap, failure and snapshot tests. Separate two-table experiment below. |
| Read history, release bookmarks, reclaim space | [Snapshots and retention](../src/engine.rs#L530), [storage](../src/storage/mod.rs) | A live snapshot pins a root. A durable bookmark adds a catalog publication. Releasing it preserves existing readers. Offline rewrite can reclaim unreachable bytes. | Workspace retention, interruption and compaction tests. C file example reopened both generations. |
| Large values and many keys | [Paged reads](paged-reads.md), [packed directory](packed-directory.md), [capacity](storage-capacity.md) | V2 supports eager or paged reads. V3 packs rows. V4 extends capacity and streams large top-level byte values. Nested fields still use inline encoding. | Reopened 2 MiB under 512 KiB and checked the 64 MiB boundary. Metadata and salvage exceptions below. |
| Inspect a file quickly or verify all bytes | [Read-only open](../src/engine/read_only.rs#L5), [inspection](../src/storage/inspection.rs) | The read-only lease is exclusive. A matching witness permits deferred payload verification. Full check traverses current and retained data. Writable open checks strictly and may stabilize recovery. | Workspace paging and corruption tests. A successful fast open alone says nothing about unvisited payload checksums. |
| Custom memory policy | [Allocator owner, budget and limits](../src/memory.rs), [contract](memory-budget.md) | Providers live through the last owner. Engine allocations, caller-owned models, buffers, the runtime and OS caches have different accounting. File capacity and logical transaction size are independent. | Allocator and migration refusal tests, C callback example and terminal handle measurement. |
| Typed CRUD and evolution | [Models](../crates/weekend-db-typed/src/store.rs), [macros](../crates/weekend-db-macros/src), [schemas](../src/schema.rs) | Stable field IDs, explicit migrations, unknown fields carried forward. Typed unique keys live in a shared index collection. Record and index edits use one transaction. Raw writes can bypass this. | Typed and raw examples, defaulted-but-missing unique field tests, migration, conflicts, undo and registration probes. |
| Shared native library | [C header](../include/weekend_db.h), [FFI](../src/ffi.rs), [Odin](../bindings/odin/README.md) | Opaque handles, explicit release and status codes. Binding declaration checks cannot establish identical runtime semantics. | C memory/file and Odin coexistence passed. Custom compaction and recovery parity reviewed by trace. |
| Recover, copy, change format or move data | [Operations](operations.md), [logical stream](../src/storage/logical/stream.rs), [salvage](../src/storage/salvage.rs) | Normal recovery respects witnesses. Salvage deliberately ignores them and writes elsewhere. An identity-preserving restored branch needs explicit authority and replication enrollment decisions. | Simulator, native reopen, admin round trip and fresh-copy experiments. |
| Two local processes need serialized writes | [Coordinator](../apps/write-coordinator/README.md) | One file owner, conditional update and explicit conflict. Use durable request receipts for reconciliation. The simple client can lose a reply. The example serves a narrow counter model. | Tests `two_processes_edit_one_record_and_the_stale_writer_conflicts` and `durable_request_receipts_survive_lost_reply_restart_and_competing_requests` passed. |
| Disaster recovery replica | [Primary](../src/replication/mod.rs#L154), [follower](../src/replication/follower.rs), [CLI](replication-operations.md) | A verified whole snapshot, including retained roots, travels independently of local commit. Live export pins a revision. Poll or retry the same export on reply loss. No election, automatic promotion or incremental change log. | Test `lost_terminal_reply_reopens_exact_receipt_and_retries_same_export` passed. CLI capture failed on the larger imported value. |
| Two disconnected writers | [CRDTs](../src/crdt.rs), [Study](../apps/study-peer), [operations](crdt-operations.md) | Two enrolled actors, versioned policy and application-supplied merge laws. Register conflict policy applies per field. This cannot promise global uniqueness for arbitrary offline writes. | Two policy examples and convergence/retry tests passed. Worker failure and uncertain edits need operational checks. |
| Ship a private artifact and reproduce results | [xtask](xtask.md), [release contract](release-contract.md), [qualification](qualification-automation.md), [CI](../.github/workflows) | Separate source, binary, platform, feature set and evidence identities. Independent tools, fault runners, concurrency model, benchmarks, power-cut harness, fuzz targets and acceptance ledgers cover different questions. | Workspace tests exercised orchestration. The standalone workspaces and release campaigns were inventoried only. |

## Spec

Six findings concern behavior across subsystem contracts. Priority reflects what a caller can lose or misunderstand. The proposed checks are acceptance criteria for future changes.

### S1 · High · Streamed backend writes can bypass the recovery rule

**Reproduced.** For the same 8,000-byte replacement, the first five sampled destination write failures returned `Io` with `requires_recovery() == false`. An immediate retry on each handle committed revision 3. A first-sync failure returned `Io`, set recovery required, and rejected that retry. The fault was in the simulated database backend. The caller’s input was an infinite valid byte stream.

The [publication contract](../DESIGN.md#L562) says a definite append or first-sync failure requires recovery. [Large BLOB staging](../src/engine/pages.rs#L301) writes [payload, padding and header](../src/storage/codec/packed/blob.rs#L170) before [ordinary publication](../src/storage/mod.rs#L613) sets its failure state. The [existing interruption sweep](../tests/packed_blobs.rs#L717) drops the handle before checking its next operation. These bytes are still unreachable. The observed problem is inconsistent permission to continue writing.

**Change and test.** Give the storage layer ownership of all destination writes and their phase, including pre-publication streaming. Distinguish input EOF, validation reads, backend appends and uncertain metadata writes. Keep the three flushes and the witness. At each fault, check the original handle’s reads, recovery flag, new draft, retain and release, then crash and check both current and bookmarked data. Add an input-reader failure control so a bad upload does not masquerade as disk failure.

### S2 · High · A supported database can exceed its own operations tools

**Reproduced.** A single 2 MiB byte value exported and imported through `weekend-admin` in a 2,097,306-byte stream with 82,714 peak charged bytes per direction. On the imported file, `check`, `backup`, `compact` and `weekend-replicate capture` all returned `Limit`. Rust inspection and backup with explicit limits succeeded on the source. This is a policy mismatch, with no evidence of a damaged file.

[Admin](../tools/admin.rs#L110) uses different limits for streaming, migration and regular operations. [Capture and reopen](../apps/weekend-replicate/src/native.rs#L358) use defaults. Raising transfer bytes alone cannot change the decoder’s [1 MiB value and 4,096-key defaults](../src/memory.rs#L254). By trace, C/Odin can select a larger key count at creation, while [compaction](../src/ffi.rs#L321) uses defaults. Typed convenience file methods also use defaults, though callers can construct a configured raw database.

**Change and test.** Pass one explicit operator-selected limits profile through every file-opening workflow, with an additive options-aware native compactor. Keep engine live bytes, logical input, file capacity, transfer and transaction limits independent. On failure report which limit was hit, its configured value and required size where known. Never raise resource budgets solely because a file requests them. Run create → reopen → check → backup → restore → compact → capture → install → reopen on a 2 MiB value and 4,097 keys, with current and retained hashes. Exercise rejection with the smaller profile too.

### S3 · High · Salvage has a smaller value ceiling than backup

**Reproduced.** With a 256 MiB V4 capacity, an unrestricted engine live budget and adequate value and transaction limits, inspection and backup succeeded at both 2 MiB and 64 MiB. Salvage succeeded at 2 MiB and returned `Limit` at 64 MiB. The source was intact. This is a control for the copy path, not a promise that salvage can recover arbitrary corruption.

[Salvage](../src/storage/salvage.rs#L63) verifies a slot-filtered view through eager recovery. [Packed recovery](../src/storage/codec/packed.rs#L442) materializes values. Re-encoding uses [ordinary object alignment](../src/storage/codec.rs#L685), where the legacy ceiling includes the header. The streaming path uses the extended capacity.

**Change and test.** Keep candidate selection and explicit witness bypass local to salvage. Give the selected view to the same bounded copier used by verified backup. Check a payload just below, at and above the object boundary, a retained-only large value, and a damaged newest candidate. Resource failure must still abort selection. Do not silently choose an older slot on a budget error.

### S4 · High · Typed opening discards the reason the catalog could not be read

**Reproduced.** A valid V4 typed store reopened through the raw engine. Refusing the first subsequent marker read produced `NotInitialized` at [Store::from_database](../crates/weekend-db-typed/src/store.rs#L260). The trace showed a 39-byte backend read. `.ok().flatten()` discards the engine error before interpreting the marker. An operator could mistake a transient read failure for a missing store. Fresh initialization has a revision guard, so this probe did not overwrite data.

**Change and test.** Distinguish absent catalog, invalid marker or unsupported version, and engine failure. Preserve the cause and diagnostics. Test a fresh empty database, missing key, invalid marker, transient I/O, allocation refusal and successful retry. Keep initialization explicit.

### S5 · Medium · Metadata questions can require an entire BLOB

**Reproduced.** On a reopened V4 image with a 512 KiB live cap, snapshot count returned 1 and `copy_blob` delivered 2,097,152 bytes. Transaction `contains` and `count` each returned `Limit`. After deleting the only row in the draft, a scan of the now empty logical collection still returned `Limit`. The deletion committed successfully at revision 3.

[Observation](../src/engine.rs#L794) already reads the base revision. [Presence](../src/engine.rs#L837) then loads the value, [count](../src/engine.rs#L918) constructs every row, and the [overlay](../src/engine/pages.rs#L175) sees a [decoded base row](../src/storage/codec/packed.rs#L235) before deciding to hide it.

**Change and test.** Return base presence from the dependency observation and apply the overlay. Count the merged collection metadata. Select visible keys before decoding their values. Preserve collection observations for absence and scans, point conflicts for existing keys and explicit payload verification through get, copy and check. Repeat with deletion, replacement, a concurrent insertion and an unread damaged payload. Keep the materializing scan API’s ownership guarantee.

### S6 · Medium · Interrupted logical publication can leave two names for one image

**Trace.** [Unix installation](../src/storage/logical/stream.rs#L103) publishes with a hard link, syncs the parent and relies on best-effort staging cleanup. A process exit after linking may leave both names. [In-place replacement](../src/storage/file.rs#L548) intentionally rejects multiply linked sources. The destination can be valid and still unavailable for future in-place maintenance.

**Change and test.** Interrupt immediately after link and parent sync, reopen the destination, verify retained roots and attempt compaction. Specify how to identify a surviving staging alias safely, or use a qualified no-replace rename per platform. Preserve collision refusal and never delete an unrelated alias.

## Standards

Eight findings concern the public contract, developer experience and maintainability. Design preferences are labeled as such. Existing intentional tradeoffs are called out separately from broken behavior.

### D1 · High · The native commit contract does not tell clients when to reopen

**Test and trace.** The [C header](../include/weekend_db.h#L181) says I/O and unknown outcomes both block future writes. [Validation read failure](../tests/packed_directory.rs#L574) explicitly expects `Io`, a terminal draft, a healthy writer and a successful new draft. Rust exposes [requires_recovery](../src/engine.rs#L485). The C and Odin interfaces lack an equivalent query. The [FFI test](../src/ffi.rs#L1538) also demonstrates an invalid output pointer rejected before entering commit, so the draft remains usable after that argument error.

Document the following states and expose a query in the native ABI. Until then, a native client can conservatively reopen after ambiguous I/O. Treat the streamed-write exception in S1 explicitly.

| Event | Local result | Safe next action |
|---|---|---|
| Invalid output argument before commit | Commit never entered | Fix the argument |
| Validation conflict or validation read error | Draft ends, no publication | Resolve the conflict or read failure and begin again |
| Destination append or first sync failure | Definite failure, recovery required under the design | Reopen, inspect, then decide whether to retry |
| Slot or witness write/sync error | Outcome unknown | Reopen and reconcile before repeating an effect |
| Commit succeeds, follower reply missing | Local revision is committed, remote state unknown | Poll or resend the identical export. Do not redo the local mutation |
| Follower reports an installed export | Separate durable remote result | Record the stream, revision and digest alongside the local result |

Run the same phase table through Rust, the delivered C library and generated Odin binding.

### D2 · High · Undo can fail after adding durable history

**Reproduced.** Undo of an unchanged 512-task table succeeded in memory. At 513 it failed. On disk, 513 ordinary calls to `Tasks::add` produced revision 523. I saved checkpoint 1 and marked one task done. Two separate CLI attempts to undo checkpoint 1 returned `Limit`. The task stayed done. Reopening showed three bookmarks and revision 527, data revision 525. The two added checkpoints are recoverable through history but their IDs were never returned by the failed commands.

[Undo](../apps/weekend-tasks/src/lib.rs#L116) publishes a redo bookmark before [restoring](../crates/weekend-db-typed/src/store.rs#L403). Restore deletes all current rows and index keys and reinserts the old rows. Even unchanged data can require 513 × 2 = 1,026 distinct writes under a 1,024-write default. Each new attempt can add a bookmark.

**Recommendation.** Compute a minimal row and index diff against one consistent base, including unique-key swaps, and preflight it before retaining the redo point. Preserve all-or-nothing row/index restore and the monotonic task counter. If redo must commit separately, report its ID on every later failure, including outcome unknown. A stronger engine design could publish a bookmark and edits together. Test 512, 513, a true over-limit diff, concurrent changes and repeated failure. Whole-table migration can instead use the existing explicit `migrate_ids` batches if resumability is part of its contract.

### D3 · Medium · The allocator can stay charged after a transaction is terminal

**Reproduced.** After committing deletion of a 512 KiB in-memory value, engine live usage was **525,545 bytes** with the terminal draft in scope and **392 bytes** after dropping it. [Commit and abort](../src/engine.rs#L979) clear vectors, while the draft still owns the [base head](../src/engine.rs#L670) and reserved capacity. This is lifetime retention. It ends on drop and is distinct from a leak.

Document prompt drop/release. Consider moving the base and buffers into an active-state payload dropped on every terminal transition, keeping only status for existing APIs. Check commit, abort, conflict and preparation failure under a cap, with and without a live snapshot that should still pin the old value.

### D4 · Medium · Typed setup, shared indexes and repeated reads surprise callers

**Reproduced tradeoffs.** With `max_writes = 1`, fresh store initialization succeeded. Two failed attempts to register the same new table advanced the revision 4 → 5 → 6. [Registration](../crates/weekend-db-typed/src/store.rs#L374) explicitly creates the collection outside the catalog transaction. The guide documents possible unregistered collections. Preflight deterministic refusals now. Consider transactional collection allocation if applications will create schemas dynamically.

Two overlapping inserts with different IDs and different unique strings into separate tables produced one success and one `Conflict`. Typed unique keys share a collection, so absence validation can couple otherwise independent writers. This is conservative and consistent with the [typed contract](../crates/weekend-db-typed/README.md#L151). Explain the distinction from the raw example’s dedicated index. Benchmark concurrent independent inserts before paying for separate index roots or precise absence tracking.

**Trace.** [Typed lookup](../crates/weekend-db-typed/src/store.rs#L612) reloads table/schema information already available during decoding. [Task history](../apps/weekend-tasks/src/main.rs#L203) materializes and sorts all records at every checkpoint to print counts. Add a typed count, reuse the decoded document’s descriptor within the operation and keep schema caches scoped to a snapshot. Parse and validate CLI commands before `Tasks::attach` can write schema metadata. For derives, parse each field into one validated description shared by descriptor, index and codec generation. Keep wire IDs explicit.

### D5 · High · Study can keep accepting edits after sync workers stop

**Trace.** A fatal accept or worker-start error exits [admission](../apps/study-peer/src/native/admission.rs#L120). The shared stop flag ends outgoing work. The [command loop](../apps/study-peer/src/native.rs#L310) can keep processing local edits and showing an earlier peer success until shutdown joins the workers. Continued offline editing is useful. Operators need to see that sync has stopped.

Publish terminal worker health immediately, separately from last successful exchange. Test a successful exchange followed by worker-start refusal, then a local command, status, restart and catch-up. For ambiguous local `practice` edits, [show](../apps/study-peer/src/native/protocol.rs#L54) reports aggregate minutes. A local increment and an intervening remote increment can look alike. Expose per-actor progress with a recorded pre-edit target or provide an idempotent edit receipt before advising retry. The [operations guide](crdt-operations.md#L44) already requires reconciliation.

### D6 · High · Blocking diagnostics can defeat service deadlines

**Trace.** The coordinator [reports connection errors](../apps/write-coordinator/src/native/service.rs#L126) synchronously to stderr inside a counted worker. All eight slots can wait on an undrained output pipe, and shutdown must join them. The [snapshot sender](../apps/weekend-replicate/src/native.rs#L410) also writes between retries. Ignoring a returned error addresses a closed pipe. A full open pipe can still suspend the thread.

Reuse bounded status storage or lossy, nonblocking delivery with a dropped-event count. Separate required command output from optional telemetry. Adapt the existing [follower backpressure test](../apps/weekend-replicate/tests/cli/log_backpressure.rs) to demonstrate a valid command and shutdown while diagnostics cannot drain, and a second snapshot attempt despite blocked notices. Keep diagnostics independent from the commit and receipt states.

### D7 · Medium · Follower progress can look healthy after capacity runs out

**Trace and historical evidence.** A [previous run](replication-operations.md#L187) reached maintenance after 81 successful installs. The 1 MiB manifest had grown to 1,044,480 bytes. Polling and duplicate delivery still correctly returned revision 84. The next revision was refused. The number of installs is workload-specific. [Follower status](../src/replication/follower.rs#L375) knows the remaining space. [Serve](../apps/weekend-replicate/src/native/admission.rs#L43) suppresses per-exchange errors when progress is still readable. The separate [status command](../apps/weekend-replicate/src/native.rs#L148) needs the held lease.

Expose online manifest bytes, maintenance state, last accepted revision, last rejection and time since progress from the running owner. Test polling, refused advancement, verified rotation and restart under a small manifest. Keep every previously acknowledged receipt authoritative. Define a rotation or reseed window before setting an expected capture frequency.

### D8 · Medium · Documentation and proof volume make the current contract hard to find

**Checked.** The [task guide](../apps/weekend-tasks/README.md#L30) and [typed guide](../crates/weekend-db-typed/README.md#L156) still say 64 bookmarks. [Retention tests](../tests/retention.rs#L186) exceed that number. The [paging](paged-reads.md#L11) and [packed](packed-directory.md#L10) opening snippets raise `max_entries` while collection count now uses `max_collection_keys`. [README](../README.md#L32) states zero default external crates. The Linux normal-dependency tree contains `libc 0.2.191`. The [Odin package guide](odin-private-package.md#L9) says 49 C functions. The header has 62 distinct function declarations.

The tracked Rust sources include 59,242 lines under `xtask` and 14,975 under `tools`, versus 35,970 under `src`. These counts include tests and comments. The [design](../DESIGN.md), [remaining roadmap](remaining-roadmap.md) and [roadmap status](roadmap-status.md) together contain 17,814 lines. At `ae98c7ad`, `current-scope.json` alone changed by 317 additions and 225 deletions. This makes review expensive and encourages stale summaries.

The [latest ledger entry](remaining-roadmap.md#L8331) records 13,268 decisions, zero individual runtime gaps, 7,959 open tooling records and 5,925 blind spots. The [earlier headline](roadmap-status.md#L30) gives 7,760 open tooling records. Keep dates and source revisions with each figure. These are different evidence categories. Zero runtime rows awaiting disposition does not measure compiler-wide independence or cross-system behavior.

**Recommendation.** Maintain a short front page for current support, a generated limits and API matrix, and a generated source-bound qualification summary. Archive historical campaigns separately. Compile documentation snippets and run the examples against actual configured limits. Automate relocation of unchanged decision records only with unambiguous target and syntax identity. Require manual review for semantic changes. Keep independent oracles separate from production implementations.

## Where to simplify

**1. Separate storage format, runtime policy and deployment policy.** A new file chooses a physical layout once. Opening discovers that layout. A caller supplies allocator, budget and verification intent on every open. Operators separately choose upload, copy and transfer limits. Today [two creation builders](../src/engine.rs#L171) overwrite the same selection and several tools reconstruct limits from scratch. Prefer one explicit format choice and a reusable limits profile with a printable effective configuration. Keep a strict default and require an explicit opt-in for deferred verification.

A useful comparison came from the same 513 individual task inserts with title `t`, a unique slug, a single writer and a fresh database. Both reopened at witnessed revision 523 with no bookmarks before the comparison.

| Format | File length after insert 513 | What changed |
|---|---:|---|
| Default V2 | 43,417,600 B | `Store::create_file` |
| V4, 64 MiB capacity | 17,944,576 B | `Store::initialize` on an explicitly configured database |

V4 used **58.7% fewer file bytes** in this workload. The same result repeated. These are append-heavy lengths before compaction. This comparison does not establish latency, idle footprint, or the best default for all workloads. Offer a first-class typed options constructor and measure small and large edit, retained-history, backup and reopen costs before changing the default. A different format alone cannot solve D2.

**2. Make metadata and payload access separate internally.** One ordered view should select visible keys and revisions, apply draft edits and project only the requested data. Point presence, count, lazy visitation, typed history and streaming copy can reuse it. Keep materialized results for callers who require independent ownership. Make the potential for deferred I/O and partial sink output clear in API names and examples.

**3. Give publication a single owner.** Route each destination write through a phase-aware storage operation. Keep the writer authority, strict recovery, immutable heads and existing barriers. A large [`put_blob`](../src/engine/pages.rs#L277) currently commits a single key and consumes the input while holding the publication gate. An attachment and its metadata cannot be committed atomically through that method. If that is a target use case, first design a private staged upload with a revision-bound reference consumed by one transaction. Budget temporary space, validate before publishing, discard unused stages and test competing edits. Avoid adding a second mutable database authority.

**4. Keep distributed protocols separate and share operational support.** Conditional writes, snapshot installation and two-actor merge have different notions of success. Share bounded diagnostics, termination, stable request identities where applicable, and a status schema. Keep independent protocol-specific receipts. Before adding gossip or another writer, specify who owns each key, how divergence after restore is detected and which operations are safe to repeat. A transport cannot decide those semantics.

**5. Make the common path obvious.** Put a decision table beside the first examples. Show raw versus typed unique indexes, memory versus durable bookmarks, read-only fast open versus full verification, and upload versus atomic edits. Include one failure and safe retry for each. Use distinct examples for a single application, an operator handling a restored primary, and a peer resuming offline work.

Three design precedents inform these suggestions. SQLite [documents runtime limits separately](https://sqlite.org/limits.html), [makes incremental BLOB handle invalidation explicit](https://sqlite.org/c3ref/blob_open.html), and [describes the snapshot produced by backup](https://sqlite.org/backup.html). Weekend DB’s graph, ownership, retained roots and durable receipts require their own semantics. The useful precedent is the precision of the caller contract.

## Suggested delivery order

| Batch | Acceptance test | Keep invariant |
|---|---|---|
| 1. Failure semantics | S1, S4 and D1. Inject faults before, during and after destination writes. Check same-handle state, native status and reopened roots. | No skipped barriers, no automatic replay after an unknown result, no normal fallback past a verified newer slot. |
| 2. Operations parity | S2, S3 and S6. One limits profile through the whole lifecycle with current and retained-only values and interrupted installation. | Explicit resource admission, no destination overwrite, separate salvage policy. |
| 3. Read and memory cost | S5 and D3. Observe charges and payload reads for metadata-only operations and terminal drafts. | Conflict detection, deferred verification contract and independent snapshot lifetime. |
| 4. Typed workflows | D2 and D4. Minimal diffs, unique swaps, explicit redo result, resumable migration, cross-table conflict examples and a count path. | Atomic row/index changes, stable IDs, unknown fields and missing-field behavior. |
| 5. Service health | D5–D7. Simulate failed workers, undrained diagnostics, uncertain edits and manifest exhaustion with active clients. | Local success, remote installation and convergence remain distinct. |
| 6. Developer and release evidence | D8. Run executable guides, regenerate support and evidence summaries, and retain independent verifiers. | A passing result is specific to a source, artifact, target and workload. |

Add small versions of these lifecycle scenarios to ordinary PR checks. Keep heavy capacity, hardware-specific and complete qualification runs on their designated schedules. Do not spend the next cycle adding thousands of source-level dispositions while the caller-visible contracts above remain undecided. Once a fix changes runtime behavior, refresh its tests, decision pairs and controls in the same batch.

**Review totals** — Spec has six findings, with streamed append recovery the most consequential. Standards has eight findings, with the native recovery contract the most consequential. This review changed no runtime code or release status.

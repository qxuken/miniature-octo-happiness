# Weekend DB today

This is an experimental, private Cargo workspace. Start with the [raw and typed examples](../README.md), [compiled defaults and native API](defaults-and-api.md) or the [source qualification snapshot](qualification.md). The [architecture review](architecture-review.md) describes the earlier behavior at `822c4c5f`.

## Choosing a path

| Need | Use | Boundary |
|---|---|---|
| Local records and stable reads | Rust `Database`, C header or Odin binding | One writer authority per file. An open snapshot pins a version in memory. A retained bookmark survives reopening. |
| Packed rows or large streaming BLOBs | Format 4 with explicit file capacity and a separate live budget | A growing file still has platform, offset and resource limits. [Capacity](storage-capacity.md) |
| Low-memory reads | [Paged open](paged-reads.md) or a Rust read-only lease | Writable open verifies the graph. A witnessed read-only image can defer payload verification. Call `check()` to include unread and retained data. |
| Schemas and exact uniqueness | [Typed Rust](../crates/weekend-db-typed/README.md) | A unique field claims a key in a shared index collection in the row transaction. Unstored defaults have no claim. Even separate tables can conflict on absence. |
| Undo and redo | `Store::restore_with_redo` or [task CLI](../apps/weekend-tasks/README.md) | A single commit publishes changed rows, index changes and a bookmark of the previous head. Both scans must fit memory. Releasing a bookmark does not shrink the file. |
| Multiple submitting processes | [Coordinator](coordinator-operator-handoff.md) | One owner serializes admission. Keep request identities and receipts for retry. |
| Passive copy | [Snapshot replication](replication-operations.md) | Local commit and follower durability have separate acknowledgments. An installed revision says nothing about available manifest capacity. |
| Two offline writers | [Study peers](crdt-operations.md) | Two enrolled actors exchange CRDT state. Local success does not promise peer convergence. |

## After a failed write

A commit attempt ends its transaction. Release the handle and retry only with a fresh draft.

| Result | Next action |
|---|---|
| Conflict | Read again and recompute the edit. Avoid repeating external side effects. |
| I/O error | Query `Database::requires_recovery()` or `wdb_database_requires_recovery`. An input or validation read can leave the writer usable. A destination append or first flush failure blocks publication. |
| Recovery required | Release handles, reopen and inspect the recovered state. |
| Unknown outcome | Reopen and reconcile the operation against durable state before retrying. For redo, check the restored rows and bookmark together. |
| Typed open fails | An absent marker, malformed catalog and failed marker read are distinct. Never initialize over a failed read. |

A terminal draft frees its base and scratch. Other readers keep their own pins. Membership and count avoid decoding whole payloads. The first observation, page access and draft edits can still consume budget. These queries do not verify skipped values.

## Operating a file

Use the same [profile](operations.md) for maintenance and replication, including historical values. For example, supply `--db-limits max_bytes=2097152,max_collection_keys=4097,max_live_bytes=67108864` before the verb. Physical file capacity, logical stream caps, network transfer caps and engine heap limits are independent. A custom allocator covers the core allocations described in the [header](../include/weekend_db.h), not application outputs or total process memory.

Use native local storage on macOS, supported Linux targets or Windows fixed NTFS. In-place exchange is a macOS/Linux operation. On Windows make a verified copy at a fresh path. Streaming import installs a verified image without overwriting the destination. If an error follows installation, inspect the destination before choosing another action. Use [salvage](operations.md) only as explicit recovery. Ordinary open rejects a broken newest graph.

## Reproducing the summaries

Run from the workspace root with the repository toolchain and dependencies cached.

```sh
cargo +1.100.0 test --offline --locked -p weekend-db --test current_contract
cargo +1.100.0 test --offline --locked -p weekend-db --doc --all-features
cargo +1.100.0 xtask odin-bindings --check
cargo +1.100.0 r1-review
cmp target/r1/review/qualification.md docs/qualification.md
```

For the tooling queues, suggested decision pairs and independent replay, see the [tooling review guide](tooling-review.md).

To regenerate the defaults, set `WDB_REGENERATE_GUIDE=1` for the first command. After a reviewed manifest refresh, copy the generated `qualification.md` into `docs/`. The summary binds source and manifest digests. It carries no execution credit.

For a source change, save the earlier production `inventory.json` and its matching manifest before editing. To propose selector moves, run

```sh
cargo +1.100.0 run --release --offline --locked --manifest-path tools/decision-inventory/Cargo.toml -- . target/r1/proposals --relocate OLD_INVENTORY OLD_MANIFEST
```

Review the proposed offsets in `target/r1/proposals/relocations.json`. Ambiguous, missing or structurally changed predicates require manual handling. Even an unchanged predicate can have different callers or effects. The command never edits the manifest or moves test results. [Try the affected controls locally](mutations.md#local-feedback) and rerun strict reconciliation and qualification.

See the [remaining roadmap](remaining-roadmap.md) for release gates. A passing host run cannot stand in for a different platform, configuration or delivered artifact.

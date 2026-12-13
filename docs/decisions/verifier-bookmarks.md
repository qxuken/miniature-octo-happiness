# Read-only bookmark verification

The recovery verifier opens a read-only database with an exclusive lease, checks its graph and current root, and lists the retained IDs. When the ledger expects one bookmark, the verifier checks that the list contains exactly its expected ID before opening it. Both calls use the same immutable catalog. The lookup returns a handle to the listed head. Reading values through that handle can still require storage I/O.

At `148cbf8`, refusing the selected allocator's first request made listing return `OutOfMemory`. Listing then succeeded on retry. With storage reads and allocator requests both set to fail, selecting the listed ID succeeded with zero selected-allocator requests and zero storage operations. Reading its first value returned `Io`. Clearing that fault recovered the historical value and the distinct current value. Reopen verified revisions 2 and 4 and byte-for-byte equality of the durable image. The test exercises the listing error at the read-only API boundary. The verifier delegates the error through its direct return path.

| Source | SHA-256 |
| --- | --- |
| `tools/power_cut/main.rs` | `ba32586c5a5117362ad07854ecfe449c0b3ad97081b27938464f99df443f9531` |

| Status | Target | Position | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| D | weekend-db::power-cut | tools/power_cut/main.rs:322:32– | 10387..10388 | try_propagation | verify | Read-only listing returns the allocation error unchanged. The list-refusal mutation changes the tested error. |
| I | weekend-db::power-cut | tools/power_cut/main.rs:328:49– | 10579..10580 | try_propagation | verify | The exact ID has already been found in the same immutable catalog. The checked-id mutation selects the adjacent missing ID and fails the healthy verifier case. |

The select-current mutation returns the wrong snapshot for a valid bookmark. It fails the historical-value assertion. All three substitutions are named in the mutation registry and were caught on macOS and Docker Linux in debug and release. [Restored evidence checksum](verifier-bookmarks-148cbf8.sha256)

# Installing the published directory

A packed write produces a head whose collections refer to the new on-disk
directory. An eager write leaves the candidate head in memory. The regression
performs the same insertion with both writers and observes the next point
lookup before reopening. It requires a backend read for the packed value
and zero backend reads for the eager value. The old snapshot stays empty,
and reopening returns the committed revision and value in both formats.

The two controls discard the replacement directory or reinstall the previous
head when the writer supplied no replacement. The source-level pattern and
its enclosing branch observe the same option exactly once.

| Source | SHA-256 |
|---|---|
| `src/engine.rs` | `e3f51b521df6b4419563d285e3dcf7630e81184122225e460a7965437ec4c384` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
|---|---|---|---|---|---|---|
| C | weekend-db::weekend_db | src/engine.rs:124:9– | 2935..2937 | if | publish | Control flow follows the adjacent tested Some pattern. |

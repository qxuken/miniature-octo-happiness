# Qualification automation

The private Unix Rust command `verify-coverage` now replays
[separate executable reports](coverage-executables.md). The run at
`6f81e7b` completed 68 harnesses and returned 1. Its 53 measured reports,
nine empty scopes and six empty test runs explain why a single exit code
cannot describe the evidence. An exit code alone must never waive a gate.

## Freeze and verify a plan

The private Unix commands `qualify plan` and `qualify verify-plan` cover
the R1 matrix, the separate Windows logical publication selection and
two full-workspace coverage runs. They neither launch jobs nor certify
the candidate. Hosted CI still uses `r1-plan` and shares its selection
and rendering code with these commands.

Run from the repository root, with an existing parent directory and a
fresh output path. Save the printed SHA-256 independently of the plan.
Use the same planner build or rebuild its source from the same revision.

```sh
sha=$(git rev-parse HEAD)
plan=target/qualification-plan
pin=$(cargo +1.100.0 xtask qualify plan --revision "$sha" --output "$plan")
cargo +1.100.0 xtask qualify verify-plan --revision "$sha" \
  --plan "$plan" --plan-sha256 "$pin"
```

For a pull request pass the same `--base "$base"` to both commands,
using a full commit ID with a common ancestor in local history. Omitting
the base requests the complete matrix and both coverage runs. With a
base, changes to shared tooling can still select the complete R1 matrix.
The separate Windows publication job follows its workflow path filter.
An empty PR comparison schedules zero jobs.

The planner reads the candidate and merge-base blobs from Git, ignoring
local edits and replacement objects. It records the exact commit and
tree, base and merge base, all tracked Cargo lockfile hashes, registry
and ledger hashes, planner source hashes, toolchain settings, matrix
and ordered case-list hashes. The files are directly usable by the
existing workers. Verification recomputes the plan from the supplied
commit and comparison, checks the independently retained pin and
requires the exact file set and contents. It rejects changed ordering,
missing files, symlinks and extra entries. Discard incomplete outputs
and choose a fresh directory for a retry.

Plan identity and execution evidence are separate. A runner must still
verify its own source, toolchain, platform, filesystem, features, actual
execution and cleanup before its results can satisfy a planned job.
The full release also needs the other [roadmap gates](remaining-roadmap.md#follow-up-implementation-and-qualification).

## Reuse existing commands

Keep `coverage-executables` for collection, `r1-plan` for mutation case
selection, `mutations --cases-file` for exact execution and `proof-set`
for copying and validating archives. Keep each existing verifier for
fuzzing, delivery, soak and resource evidence. The missing pieces are a
common receipt index and a scheduler
that knows which receipts are still missing for one candidate.

See the [verified replay commands](coverage-executables.md#rust-replay-at-736fd9c)
for the required independent evidence digest and exact selection. The
following scheduling and audit commands remain proposals.

```sh
cargo xtask qualify run --plan "$plan" --output "$runs" --resume
cargo xtask qualify audit --plan "$plan" --input "$runs" --output "$summary"
```

## Verify before scheduling more work

1. Freeze the exact source tree and commit. Bind Cargo lockfiles, feature
   sets, compiler and LLVM binaries, target, filesystem, runner version,
   case lists and exclusion rules. Keep dirty developer files out of the
   candidate. Refuse to combine different candidate identities.
2. Reconstruct the expected set from Cargo metadata, manifests and raw
   build messages. Check exclusions and custom harnesses independently
   of the collector. Verify all artifact hashes. Require exactly one
   terminal record per selected object and none for an unselected one.
3. Recheck process supervision, stdout and stderr lengths, clean exit,
   complete final stdout verdict, PID and raw profile inventory. Rebuild
   each parent profile separately using pinned LLVM tools. Re-export
   against its exact executable, compare complete exports, source hashes
   and integer totals, and retain the raw files and any diagnostics.
   Never execute binaries or scripts supplied by a receipt during replay.
4. Emit deterministic JSON and CSV with one row per object. Keep process
   success, replay integrity and qualification separate. A replay can
   succeed for a faithfully recorded degraded run. The release gate must
   still report unqualified rows. Report unexpected zero denominators,
   missing expected targets, rejected results and changes to declared
   scope. Keep compiler MC/DC separate from branch counts.
5. Test the verifier against a known-good fixture and one independently
   altered input at a time. Include a missing object, a swapped executable,
   wrong source tree, ambiguous aliases, a child substituted for a parent,
   stderr-only success, failed cleanup, a changed export, a truncated
   receipt and an unexpected empty scope. Corruptions must be detected
   even when a new checksum list is generated for the modified files.

## Control cost and preserve evidence

| Trigger | Work |
|---|---|
| Local edit | Run affected unit and regression tests. Show missing evidence and estimated local disk requirements before a full run. |
| Pull request | Keep the existing affected R1 plan. Run replay fixture tests on Linux. Avoid a new macOS lane. |
| Weekly or manual | Run the full R1 matrix and a separate full coverage campaign on the pinned toolchain. Publish per-object changes and failures in the job summary. |
| Release candidate | Require exact-source receipts across all promised platforms and profiles, including distributed features. Restore from independent storage and verify again. |

Reuse a completed task only after replay verifies every input binding.
Retry a failed shard in a new attempt directory. Preserve earlier failures,
record the reason for retry and distinguish runner interruptions from test
failures. Verify the complete planned set before producing a final report.
A changed shared tool still requires full selection under the current R1
policy. Optimizing that dependency graph requires its own negative tests.

Store identical binaries once by digest. Exclude regenerable build caches
and rendered HTML from long-term proofs. Keep raw profiles, logs, source,
original machine-readable exports and the trusted checksum list outside
the archive. After a fresh local replay, stage the archive with `proof-set`
when the NAS is mounted. Restore to a new directory and replay again before
discarding the last local proof. If storage is unavailable, mark custody
pending. Do not silently create a local directory at the mount point.
Deployment budgets, legal approval, support ownership and actual operator
acceptance remain explicit human gates.

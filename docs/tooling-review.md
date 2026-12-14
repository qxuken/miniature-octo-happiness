# Reviewing qualification tooling

Use the [source summary](qualification.md) for the size of each queue.
The [engine support guide](current-support.md) and
[release gates](remaining-roadmap.md#follow-up-implementation-and-qualification)
describe separate questions. A clean source queue alone cannot certify a
database, a platform or an artifact.

## Assign the cost of review according to the effect of a mistake

| Tier | A mistake could… | Expected evidence |
| --- | --- | --- |
| A | Turn a failure into a pass, drop a required check or accept evidence for the wrong build | Independent expected outcomes, positive and negative controls, source decision pairs where feasible, and mutations that fail the intended test |
| B | Break an operation such as setting up a workload, copying a package or filling a test volume | Successful execution, representative failures and cleanup, with pairs for consequential guards |
| C | Break a demonstration or a diagnostic explanation | Build and smoke tests with observable results |

An unclassified function defaults to A. The [policy](../tools/decision-inventory/src/tooling.rs)
lists specific source files and owners eligible for B or C. This makes
A a conservative queue that includes functions still needing triage.
Review changes to those functions against their callers. If the same
function can admit evidence and run an operation, keep the higher tier.
Revisit the rule whenever a new target reuses a helper. For example,
the package copier is B and export verification is A. The preview's
explanation is C and its rebuild check is A. Benchmark validation,
including reading retained inputs, stays in A.

Each record uses the resolved Cargo target scope. Only tooling records
get a tier. The planner adds suggestions to open records after strict
reconciliation. It cannot issue a disposition, mark a case as executed,
exclude a record or relax the CI plan. Changing tier never closes a gap.

## Work from a reproducible queue

Run the following from the repository root. CI also compares the
checked-in summary and exercises the independent replay.

```sh
cargo +1.100.0 r1-review
cmp target/r1/review/qualification.md docs/qualification.md
cargo +1.100.0 test --offline --locked --manifest-path tools/decision-inventory/Cargo.toml \
  --test plan -- --include-ignored --nocapture
```

To batch propagation checks by target, file and function, use the
generated report. Replace `propagation` with `iteration` to find loops.

```sh
jq -r '.records[]
  | select(.tooling_tier == "A" and .suggestion.work == "propagation")
  | [.target, (.id | split(":") | .[-4]), .suggestion.owner] | @tsv' \
  target/r1/review/review.json | sort | uniq -c | sort -nr | head
```

| Suggestion | Review before recording evidence |
| --- | --- |
| `propagation` | Compare success with the first failing call. Check the exact error, side effects, cleanup and whether the caller can still publish a pass. Group identical contracts only when the same fixture demonstrates them. |
| `iteration` | Check empty, singleton and multiple inputs as applicable. Include a bad later element so taking only the first item cannot pass. |
| `predicate` | Review the ordered source conditions, feasibility, masking and the observable effect of each pair. |
| `alternatives` | Identify each match arm, pattern or early exit and exercise its distinct effect. |
| `manual` | Review predicates wider than 64 inputs separately. This bound limits draft size only. |

For the exact source of a predicate, join on the complete decision ID.

```sh
jq -n --slurpfile inv target/r1/review/inventory.json \
      --slurpfile rev target/r1/review/review.json '
  INDEX($inv[0].decisions[]; .id) as $source
  | first($rev[0].records[]
      | select(.tooling_tier == "A" and .suggestion.work == "predicate")
      | {id, conditions: [$source[.id].conditions[].source],
         pairs: .suggestion.draft_pairs})'
```

Pair `i` flips only input `i`, in source order. The first string should
evaluate to false and the second to true. For `a && (b || c)`, the pair
for `b` is `100` and `110`. Each sibling gets the neutral value of its
parent operator. The planner treats each occurrence as an independent
atom. Real inputs may be correlated, unreachable or skipped by short
circuiting. Review those cases individually before adding controls.
The [existing mutation workflow](mutations.md) still requires an
unmodified baseline and a detected change. Retain the small reviewed
table and the receipts. Regenerate the complete queue on demand.

## Trust boundary and next batches

1. Keep the [hand-authored verdict and planner fixtures](decisions/tooling-boundary-current.md)
   independent of the planner. A separate [integration test](../tools/decision-inventory/tests/plan.rs)
   evaluates every emitted pair from the root of the postfix tree. It
   checks scope, row identity, changes to one input and both outcomes.
   The replay shares the scanner's expression representation. It cannot
   discover an expression the scanner missed or prove compiler MC/DC.
2. Prioritize Tier A functions that decide whether a run counts. Start
   with missing and stale evidence, supervisor completion, candidate
   identity and coverage aggregation. Use one valid fixture and break
   one obligation at a time. Manually inspect the expected rejection
   and the output that the runner would publish.
3. Reassess the remaining A defaults by function before spending the
   same effort on workload setup or examples. Keep unresolved native
   and delegated obligations visible in the release gates.

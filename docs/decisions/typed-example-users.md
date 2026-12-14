# Typed users example decision checks

The target is `weekend-db::typed`. The [schema integration tests](../../tests/schema.rs)
import the [same handwritten Users implementation](../../examples/support/users.rs)
as the example. These are application conventions. The engine permits raw
writes, which the tests use to construct inconsistent states.

At `7270d0fb24bbc229fe63798701c256d89a4f0b04`, the [source ledger](current-scope.json)
binds 35 named `USERS-` controls to byte offsets, expressions, tests and
[mutations](../../xtask/tests/mutations.json). They cover 24 if decisions,
two presence checks, one iteration and eight error propagation sites.
Three nested expressions reference their enclosing pair. For this file
121 of 159 individual gaps remain. No production source changed.

## Compound decisions

Each row uses the first input as the comparison point for the other two.
The second operand is masked when the first determines the answer.
The input values below describe the fixtures even when evaluation stops early.

| Decision | Comparison input | Change first condition only | Change second condition only |
|---|---|---|---|
| Empty name or email | Existing ID 42, Ann and ann reach AlreadyExists | Empty name returns InvalidValue | Empty email returns InvalidValue |
| Foreign type or unsupported version | User v1 with its descriptor absent reaches NotFound | Foreign type v1 returns UnsupportedVersion | User v4 returns UnsupportedVersion |
| Legacy writer and version above 2 | Legacy v3 rename returns UnsupportedVersion | Current v3 writer can rename | Legacy v2 writer can rename |

The first campaign at `53a5b58a` caught 35 of 38 mutations on both hosts
in both profiles. Omitting either blank-field check still let the decoder
reject an insert into a fresh ID. Omitting the foreign type check still
let the decoder reject the loaded record. The revised fixtures make these
early checks observable by selecting different downstream errors. The
original fresh-ID cases remain in the suite.

## Other decision outcomes

| Area | Successful path | Alternative and observable result |
|---|---|---|
| Descriptors and decoding | v1 uses name and age in years. v2 changes the label and supplies a guest default. | v3 uses the months ID and label. The typed age changes from 25 years to 300 months. The original snapshot still returns 25 years. |
| Insert | A fresh nonzero ID with an unclaimed email is readable in the draft and after commit. | Zero ID, duplicate ID, duplicate email and either blank field reject. The earlier staged user also disappears. |
| Lookup | A matching email returns ID 42. Absent record and index keys return no user. | A non-integer, zero, dangling or mismatched target returns IndexInconsistent. |
| Index maintenance | Keeping an address, moving it and deleting the record preserve agreement in the draft. | Missing, malformed or mismatched existing entries and malformed destination entries return IndexInconsistent. A claimed address returns UniqueViolation. An empty address returns InvalidValue. |
| Name and nickname | Version 2 accepts a nickname and v3 preserves it. | Version 1 refuses the nickname. A blank current name rejects. |
| Migration | A scan converts two rows and terminates. Repeating the current version changes zero rows. | Downgrade rejects. An existing target field or multiplication overflow on the second row aborts the migration, including the staged descriptor. |

For the draft rejection cases, the tests check the aborted state,
closed commit, unchanged revision and contents of the schema, primary
and secondary collections. The existing conversion failure test checks
the previous row and absence of the target descriptor. The propagated
errors are scoped to the exercised paths. The ledger leaves the
unexercised paths and compiler MC/DC open.

## Verification

At `7270d0fb`, macOS and Docker Linux arm64 each passed the 20 schema
integration tests and 82 mutation and R1 planning tests per profile.
All 38 new controls caught their assigned mutation on both hosts in
debug and release. The affected plan against `7fd138fe` also selected
five existing schema scratch controls. Linux caught those in both
profiles, covering all 43 planned cases in two selections per profile.
Formatting, strict schema-test Clippy and inventory reconciliation passed
on macOS.

To repeat the new controls from a clean checkout of the tested revision,
use an empty output directory outside the checkout and Rust 1.100.0.

```sh
cargo +1.100.0 test --offline --locked -p weekend-db --all-features --test schema
cargo +1.100.0 test --offline --locked -p weekend-db --all-features --test schema --release
cargo +1.100.0 xtask mutations --case r1-users- --output "$out/debug"
cargo +1.100.0 xtask mutations --case r1-users- --release --output "$out/release"
```

Check the [archive digest](typed-users-7270d0fb.sha256) under
`qualification-7270d0fb` on the NAS. Extract to a new directory and run
`bash "$extracted/verify"` with its absolute path. The root holds the
original campaign and `final/` holds the revised one. The check verifies
the expected source, profile, selection, successful unmodified test,
exact test outcome and exit status for each mutation. It also checks the
union of the two Linux selections against the planner. Fresh extraction
reproduced the original misses and final results. This is a local
readback of recorded evidence, separate from independent custody and
qualification of a release candidate.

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

## Decoder and migration contracts at cafa3054

The five additional tests at `cafa3054a71a6edbfdbdc3e1784b8336888fd2a3`
exercise the same handwritten implementation through the schema integration
suite. The ledger adds 41 `USER-DECODE-` controls covering eight Boolean or
iteration decisions, two matches and 31 error propagation sites. Two nested
expressions share the evidence for their enclosing decisions. The two
two-condition prefixes of the three-term expressions remain separate open records.

### Descriptor and value pairs

For each mandatory field (name, email and years), the accepted descriptor
has the expected kind, disallows null and requires a stored value. For
nickname, the accepted descriptor allows null and makes the field optional.
The test changes one descriptor property per row. When the kind changes,
it supplies a matching integer so that **engine validation succeeds** on
every row. It also removes each field from the descriptor in turn while
leaving the stored field present. The typed reader must reject all these
variants as `Incompatible`.

| Decision | Accepted input | Independently rejected inputs |
|---|---|---|
| Mandatory field shape | Expected kind, non-nullable, required | Wrong kind, nullable, optional |
| Nickname shape | Bytes, nullable, optional | Wrong kind, non-nullable, required |
| Empty strings | Both nonempty | Empty name alone, empty email alone |

Each shape uses the all-false comparison row and three rows with one
true rejection condition. Later conditions can be masked by an earlier
true operand. The name and email checks use the analogous two-condition
table. Separate invalid UTF-8 cases exercise each string conversion.

A single draft updates a nickname from text to explicit null to missing.
The reader must return the corresponding physical state and the effective
value (`Al`, absent, then `guest`). A malformed default fails only when
the physical field is missing. A v1 record carrying invalid bytes in the
future nickname field must fail when migration decodes the v2 result.

### Rollback and propagation

The tests distinguish absent IDs from malformed values for rename,
nickname update, email update and delete. Foreign collection handles,
a short key, a missing mandatory field, a broken secondary index and
missing or immutable descriptors exercise separate propagation sites.
For failed writes the tests check draft termination and compare the
published data with the pre-operation snapshot. The successful controls
cover the same APIs with valid input. Changing one propagated error to
`InvalidDescriptor` tests whether the caller observes the original cause.

### Verification at cafa3054

The affected plan against `2e216d4c` selected 93 mutations. These comprise
50 new cases, the preceding 38 user cases and five schema scratch cases.
macOS and Docker Linux arm64 each caught 93/93 in debug and release.
All 25 schema tests and 82 mutation and planning tests passed per host
and profile. Formatting, strict schema-test Clippy and clean-source
inventory reconciliation passed on macOS.

To repeat the selection from the tested checkout, set `out` to a fresh
directory outside the checkout. Use the schema test commands above and
the following commands for both profiles.

```sh
cargo +1.100.0 xtask r1-plan --base "$(git rev-parse 2e216d4c)" --output "$out/plan"
for profile in debug release; do
  flag=
  if test "$profile" = release; then flag=--release; fi
  cargo +1.100.0 test --offline --locked -p xtask --bin xtask $flag -- mutations:: r1_plan::
  cargo +1.100.0 xtask mutations --cases-file "$out/plan/ubuntu-latest-0.txt" --output "$out/$profile" $flag
done
```

The [archive digest](typed-decode-cafa3054.sha256) identifies the bundle
in `qualification-cafa3054` on the NAS. After checking the digest and
extracting the bundle, run `bash "$extracted/verify"`. Fresh readback
matched the planner, the registered edits, the source revision, the
successful baseline commands and all 372 exact-test failures. These
manual controls leave 78 open records in the example, including 65
propagation sites. They do not establish compiler MC/DC.

## Refusal paths at 5e7c838f

The [schema suite](../../tests/schema.rs) uses a per-database test
allocator. Each sweep allows zero requests, then one, and so on until
the operation completes without a refusal. The allocator counts attempts
and refuses every request after the allowance. A successful run must
actually cross the allocation boundary in earlier iterations. None of
the tests assume a fixed request count across platforms.

| Operation | Failure oracle | Success oracle |
|---|---|---|
| Create the three collections | Each published prefix of length 0, 1 and 2 occurs. Retry on the same database adds three consecutive collection IDs. | Revision advances by three and the v1 descriptor can be installed. |
| Build a descriptor | Versions 0, 4 and the maximum u64 return UnsupportedVersion without requesting memory. | Versions 1 through 3 return the requested version. |
| Reinstall v1, insert, rename or patch nickname | Refusal returns OutOfMemory, aborts an earlier edit to Bob, closes commit and preserves revision, schemas, rows and index. | The draft still contains Bob's edit. Lookup checks the inserted email or the expected name, version or nickname state. |
| Reassign email, delete or migrate to v3 | The existing durable sweep reopens the same v2 fixture for every allowance, then checks OutOfMemory, aborted draft, closed commit, recovery flag, logical state and exact durable image. | The first run with sufficient allowance commits. |

The collection prefix is intentional. Each call to create a collection
publishes immediately. A retry creates a fresh group and leaves any
previously published collections in place. The write helpers instead
operate within a transaction. The tests seed a physical nickname before
testing removal, explicit null and text replacement.

### Remaining paths to review

The following grouping keeps the residuals visible for independent
review. It does not assign infeasibility or award coverage.

* Five final key conversions repeat the nonzero ID check already made
  during load. A migration also looks up each scanned ID in the same
  transaction. Review the key round trip and overlay behavior before
  classifying a missing row.
* Sixteen conversions and lookups in text decoding, field access and
  migration follow schema or record validation. Review the exact field
  IDs and kinds, default handling and the limits checked by map access.
* Twelve other records cover the version match, decoder envelope and
  nested shape expressions, abort guard, email uniqueness pattern and
  migration age pattern. The email tests already distinguish a free
  address, the same owner and a different owner. The second operand
  has no bound target for a free address, so an independence argument
  needs to account for that masking.

### Verification at 5e7c838f

At `5e7c838f90c66895f5d6cd176ef378ee8d7d086b`, the planner against
`c53a68a2` selected two shards with 69 and 68 cases. Their union matched
the 137 distinct schema cases run in registry order on each arm64 host.
macOS and Docker Linux each passed 28 schema tests and 82 mutation and
planning tests per profile. Each caught 137/137 mutations in both debug
and release. Formatting, strict schema-test Clippy and clean-source
inventory reconciliation passed on macOS.

Repeat the test commands above at this checkout. For the new plan
and the combined mutation list use the following commands.

```sh
cargo +1.100.0 xtask r1-plan --base "$(git rev-parse c53a68a2)" --output "$out/plan"
jq -r '.cases[] | select(.test=="schema") | .name' xtask/tests/mutations.json > "$out/cases"
diff -u <(sort "$out/cases") <(sort "$out"/plan/ubuntu-latest-*.txt)
cargo +1.100.0 xtask mutations --cases-file "$out/cases" --output "$out/debug"
cargo +1.100.0 xtask mutations --cases-file "$out/cases" --release --output "$out/release"
```

The [archive digest](typed-alloc-5e7c838f.sha256) identifies the bundle
in `qualification-5e7c838f` on the NAS. A fresh extraction and
`bash "$extracted/verify"` checked all 548 exact mutation outcomes,
their successful baselines and both sides of the assertion for every
new case. The 43 propagation mutations changed the observed allocation
error to InvalidDescriptor. Removing the version guard instead caused
an allocation refusal where UnsupportedVersion was expected.

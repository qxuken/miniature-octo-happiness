# Tier A review of tooling recommendations and mutation verdicts

[Review policy](../tooling-review.md) separates priority from evidence.
This ledger covers the first Tier A batch. The `r1-tier-` prefix
selects 35 mutations. Expected outcomes below come from hand-authored
fixtures, independently of generated pairs.

## Mutation verdicts

Each row changes one condition from the positive row. Inputs to the
right of a failing condition are masked. A valid summary is on stdout.
The empty-selection rows include a second, valid summary so that only
the empty-selection veto changes the outcome.

| Baseline | Clean exit 0 | Positive pass count and zero failures | No empty selection | Accept |
| --- | --- | --- | --- | --- |
| Complete | T | T | T | yes |
| Exit 1, timeout or cancellation | F | T | T | no |
| Zero passes | T | F | T | no |
| Additional empty run | T | T | F | no |

The timeout and cancellation fixtures deliberately omit the usual
supervisor failure string. The previous exit-only check accepted
these inconsistent baselines. The baseline now asks the same
supervisor validator used by detection to confirm clean completion.

| Detection | Exit 101 | Clean negative control with marker | Positive failure count | No empty selection | Accept |
| --- | --- | --- | --- | --- | --- |
| Complete | T | T | T | T | yes |
| Exit 1 | F | T | T | T | no |
| Timeout or cancellation | T | F | T | T | no |
| Zero failures with marker | T | T | F | T | no |
| Additional empty run | T | T | T | F | no |

The existing exact-test parser and stream tests cover wrong test names,
compiler errors, missing logs and lost cleanup. Neither a failed build nor
a failing unrelated test establishes detection for an exact case.

## Planner

The fixture mixes seven records from three scopes, including a closed
tooling decision. It checks exact tier counts, unchanged dispositions
and untouched runtime and driver rows. Swapped IDs or unequal lengths
fail. A second fixture supplies missing fields one at a time. An error
must propagate before a recommendation can be emitted.

For `(a && b) || c` the three pairs are `010→110`, `100→110` and
`000→001`. For `a && (b || c)` they are `011→111`, `100→110` and
`100→101`. A five-input test evaluates a separate Rust expression.
Malformed formulas include an extra operand with declared width one
so accepting just the first subtree cannot pass. A 64-input formula
has 64 drafts. A wider predicate stays open for manual review.

| Source | SHA-256 |
| --- | --- |
| `tools/decision-inventory/src/tooling.rs` | `79d56b45ef63b0c906478b5d300c6bf9a339ddfb3a620bc6e58902c7d6b4d2db` |
| `tools/decision-inventory/src/main.rs` | `7982a75a38267925a6e393346aa1518056abd1844f05abbd3a61eb5fc5542d0c` |
| `xtask/src/mutations.rs` | `2d786a7e5904214166a634379c4f843d9df5b3616fe6c69c23a0f411febaec56` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| D | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:689:76–689:77 | 26258..26259 | try_propagation | main | The CLI propagates planning errors before writing review output. The planner tests exercise malformed input directly. |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/tooling.rs:71:5–71:8 | 2970..2973 | for_iteration | pairs | Single token, nested mixed expressions, invalid operator and incomplete input. |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/tooling.rs:85:9–85:12 | 3497..3500 | for_iteration | pairs | Each left row receives the right neutral suffix, including the two-leaf left subtree. |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/tooling.rs:147:5–147:8 | 5522..5525 | for_iteration | annotate | Seven mixed-scope rows, a truncated list and a swapped first pair. |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/tooling.rs:176:5–176:8 | 6700..6703 | for_iteration | annotate | Distinct counts for A, B and C in the synthetic report. |
| C | xtask::xtask | xtask/src/mutations.rs:305:5–306:74 | 10221..10325 | short_circuit_and | caught | Prefix of the four-input detection conjunction. See TIER-CAUGHT. |
| C | xtask::xtask | xtask/src/mutations.rs:305:5–309:27 | 10221..10463 | short_circuit_and | caught | Prefix of the four-input detection conjunction. See TIER-CAUGHT. |
| C | xtask::xtask | xtask/src/mutations.rs:297:5–300:27 | 9918..10091 | short_circuit_and | baseline | Prefix of the three-input baseline conjunction. See TIER-BASELINE. |

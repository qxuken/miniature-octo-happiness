# Task command admission and migration

The CLI checks argument counts and parses user input before attaching
a store. A command can otherwise register a schema or initialize the ID
counter even if the edit is invalid. The rejection test runs against a
sentinel file, requires exit code 1, compares the exact input diagnostic
and checks that the file is unchanged. A storage error or a panic fails
the test even though both also exit unsuccessfully.

The manifest binds ten `r1-tasks-admission-` controls to the selected CLI
process tests. Each guard compares valid input in the lifecycle or edit
tests with a refusal in the admission tests. The list arity control
compares live and retained reads directly.

| Decision | Accepted | Rejected |
| --- | --- | --- |
| Demo and compact | No extra arguments | Extra argument |
| List shape | Empty or two arguments with the snapshot flag | Lone flag or wrong flag |
| Checkpoint parsing | Numeric ID for undo, forget or retained list | Non-numeric ID in each position |
| Add | Nonblank slug and title | Whitespace in either position |
| Rename, title and tag | Nonblank value | Whitespace value |
| Priority | 5 | 6 fails policy, 256 fails integer conversion |

The lifecycle test observes the old task from a checkpoint, restores
it with undo, checks listing without a new revision and releases the
checkpoint. The library reads the retained table before calling the
typed restore operation with redo. Explicit upgrade scans for older
versions and writes chunks of 128 IDs. The 129-row fixture observes
two revisions across the upgrade and its idempotent rerun.

Of 56 runtime records, 35 carry forward a matching decision from
`822c4c5f` after reviewing the surrounding edits. The ten named controls
and eleven other dispositions cover new or ambiguous records. E records
execution, D delegates errors and I states a control-flow invariant.
The earlier rows preserve their original status and scope.

| Source | SHA-256 |
| --- | --- |
| `apps/weekend-tasks/src/lib.rs` | `e0a0b09e77adf33e6f66d37cbf09890a1199575dcc17d47ce0ffc8eac126acfe` |
| `apps/weekend-tasks/src/main.rs` | `c9d0a6d32a4adea1c88222dfa64ac532044e3c5d4f3ead7abb648de2ed9fa9bb` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:66:5–66:7 | 2507..2509 | if | run | [command-line.md line 291](command-line.md#L291) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:67:85–67:86 | 2651..2652 | try_propagation | run | [command-line.md line 292](command-line.md#L292) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:70:5–70:8 | 2694..2697 | let_else | run | [command-line.md line 293](command-line.md#L293) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:76:54–76:55 | 2878..2879 | try_propagation | run | [command-line.md line 294](command-line.md#L294) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:82:32–82:33 | 3070..3071 | try_propagation | run | [command-line.md line 295](command-line.md#L295) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:83:5–83:7 | 3077..3079 | if | run | [command-line.md line 296](command-line.md#L296) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:87:5–87:7 | 3187..3189 | if | run | [command-line.md line 297](command-line.md#L297) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:91:30–91:31 | 3336..3337 | try_propagation | run | [command-line.md line 299](command-line.md#L299) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:94:5–94:7 | 3372..3374 | if | run | [command-line.md line 300](command-line.md#L300) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:100:51–100:52 | 3620..3621 | try_propagation | run | [command-line.md line 302](command-line.md#L302) |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:112:20–112:25 | 3977..3982 | match | run | [command-line.md line 303](command-line.md#L303) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:125:5–125:7 | 4418..4420 | if | run | [command-line.md line 305](command-line.md#L305) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:128:5–128:7 | 4538..4540 | if | run | [command-line.md line 306](command-line.md#L306) |
| C | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:128:8–128:45 | 4541..4578 | short_circuit_and | run | [command-line.md line 307](command-line.md#L307) |
| C | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:128:8–128:72 | 4541..4605 | short_circuit_and | run | [command-line.md line 308](command-line.md#L308) |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:133:22–133:27 | 4824..4829 | match | run | Checkpoint dispatch covers undo, forget, retained list and live list. |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:138:20–138:25 | 5014..5019 | match | run | The edit and admission tests exercise blanks, priority parsing and fallthrough. |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:148:13–148:15 | 5462..5464 | if | run | [command-line.md line 329](command-line.md#L329) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:155:51–155:52 | 5652..5653 | try_propagation | run | [command-line.md line 309](command-line.md#L309) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:156:42–156:43 | 5696..5697 | try_propagation | run | [command-line.md line 310](command-line.md#L310) |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:157:5–157:10 | 5703..5708 | match | run | [command-line.md line 311](command-line.md#L311) |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:164:26–164:31 | 5950..5955 | match | run | The lifecycle test reads the live table and the older checkpoint. |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:165:78–165:79 | 6046..6047 | try_propagation | run | Listing a retained table delegates read and decoding errors to the typed store. |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:166:61–166:62 | 6109..6110 | try_propagation | run | [command-line.md line 313](command-line.md#L313) |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:168:13–168:16 | 6139..6142 | for_iteration | run | [command-line.md line 316](command-line.md#L316) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:174:70–174:71 | 6337..6338 | try_propagation | run | [command-line.md line 317](command-line.md#L317) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:175:55–175:56 | 6393..6394 | try_propagation | run | [command-line.md line 318](command-line.md#L318) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:181:11–181:12 | 6572..6573 | try_propagation | run | [command-line.md line 319](command-line.md#L319) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:184:17–184:19 | 6672..6674 | if | run | [command-line.md line 321](command-line.md#L321) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:190:15–190:16 | 6869..6870 | try_propagation | run | [command-line.md line 322](command-line.md#L322) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:194:17–194:19 | 6966..6968 | if | run | [command-line.md line 324](command-line.md#L324) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:198:15–198:16 | 7103..7104 | try_propagation | run | [command-line.md line 325](command-line.md#L325) |
| P | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:201:22–201:24 | 7192..7194 | if | run | [command-line.md line 326](command-line.md#L326) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:207:11–207:12 | 7342..7343 | try_propagation | run | [command-line.md line 327](command-line.md#L327) |
| I | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:209:69–209:70 | 7437..7438 | try_propagation | run | Only priority reaches this arm after successful conversion to Some. |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:213:15–213:16 | 7558..7559 | try_propagation | run | [command-line.md line 330](command-line.md#L330) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:215:51–215:52 | 7621..7622 | try_propagation | run | [command-line.md line 331](command-line.md#L331) |
| E | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:218:13–218:16 | 7720..7723 | for_iteration | run | [command-line.md line 332](command-line.md#L332) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:218:38–218:39 | 7745..7746 | try_propagation | run | [command-line.md line 333](command-line.md#L333) |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:219:79–219:80 | 7827..7828 | try_propagation | run | History lists a live checkpoint and delegates count failures to the retained reader. |
| I | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:232:90–232:91 | 8266..8267 | try_propagation | run | Forget must already have parsed a checkpoint ID. |
| D | weekend-tasks::weekend-tasks | apps/weekend-tasks/src/main.rs:232:92–232:93 | 8268..8269 | try_propagation | run | Forget forwards release errors, including the missing checkpoint case. |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:119:43–119:44 | 3730..3731 | try_propagation | upgrade | Upgrade delegates the initial scan before collecting any migration IDs. |
| E | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:125:9–125:12 | 3901..3904 | for_iteration | upgrade | 129 pending rows publish two batches and the next pass finds none. |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:126:93–126:94 | 4028..4029 | try_propagation | upgrade | Each migration batch forwards its own write result. No claim of atomicity across batches. |
| D | weekend-tasks::weekend_tasks | apps/weekend-tasks/src/lib.rs:132:57–132:58 | 4267..4268 | try_propagation | undo | [command-line.md line 364](command-line.md#L364) |

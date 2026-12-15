# Examples and preview diagnostics

[Method and replay instructions](../tooling-review.md#compare-executed-rows) · macOS arm64 · Rust 1.100.0 · debug and release

E records execution of each site in a smoke test with checked output.
The typed example runs in memory and on disk. The preview fixture
checks the exact stderr for missing logs, a surviving test and a build error.
A successful call alone says nothing about the error path.

| Source | SHA-256 |
| --- | --- |
| `examples/crdt_policy_migration.rs` | `22b9e35114d1f922a01bb04bb252f255c74f63239e16354bc3f8e71172f48d2a` |
| `examples/file.rs` | `4cec06b13cc0fc8ac10a94bd357118681de8b658f6fe50098df783a604db2fc8` |
| `examples/memory.rs` | `698133206c0f46b8f1e456b21f10ea0bd40c0cc0146ace1a27cc64ac4a9eccc0` |
| `examples/raw_tasks.rs` | `d106d09d1f1b9416bb3ad6d2202974021fa64993bfa983d0d2ccb5343e844ff6` |
| `examples/simulated.rs` | `2ab450d00ecc9e54b05358ad26de6803ef0e6f06084d8c3d1a26d1aefae157ea` |
| `examples/storage_lifecycle.rs` | `4da7d05f6b531ffa74b348fde35e6a235ab7653e7ea239902a5d3073ccc35eb6` |
| `examples/study_progress.rs` | `955a8a62fe2985ff37788d30e93b679137985e9e93ec228a894c8c10c024b8a0` |
| `examples/typed.rs` | `2cf1f8d30a277ecad9cca3fbee5e20170d94c7fcd9a85264d2f787c8deb9ab37` |
| `xtask/src/mutations/preview.rs` | `0d962477f98b8588b03f1e09c5e42e1b3b89d4b55a339d021b93443d409aa78c` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:170:28–170:29 | 5401..5402 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:171:28–171:29 | 5431..5432 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:172:73–172:74 | 5506..5507 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:172:95–172:96 | 5528..5529 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:173:73–173:74 | 5603..5604 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:173:95–173:96 | 5625..5626 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:175:48–175:49 | 5705..5706 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:176:30–176:31 | 5737..5738 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:177:35–177:36 | 5774..5775 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:178:40–178:41 | 5816..5817 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:180:7–180:8 | 5867..5868 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:182:48–182:49 | 5947..5948 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:183:30–183:31 | 5979..5980 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:184:40–184:41 | 6021..6022 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:186:7–186:8 | 6072..6073 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:188:29–188:30 | 6183..6184 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:189:39–189:40 | 6224..6225 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:189:54–189:55 | 6239..6240 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:189:56–189:57 | 6241..6242 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:190:32–190:33 | 6275..6276 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:191:32–191:33 | 6309..6310 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:192:71–192:72 | 6382..6383 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:195:53–195:54 | 6568..6569 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:196:53–196:54 | 6623..6624 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:197:28–197:29 | 6653..6654 | try_propagation | main | Checked output and assertions |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:200:28–200:29 | 6840..6841 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:48:28–48:29 | 1370..1371 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:7:61–7:62 | 316..317 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:8:39–8:40 | 357..358 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:13:18–13:19 | 448..449 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:13:56–13:57 | 486..487 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:13:58–13:59 | 488..489 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:14:6–14:7 | 496..497 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:15:16–15:17 | 514..515 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:18:38–18:39 | 597..598 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:21:27–21:28 | 676..677 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:23:47–23:48 | 742..743 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:23:49–23:50 | 744..745 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:24:35–24:36 | 781..782 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:25:16–25:17 | 799..800 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:29:59–29:60 | 903..904 | try_propagation | main | Checked output and assertions |
| E | weekend-db::file | examples/file.rs:30:39–30:40 | 944..945 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:35:27–35:28 | 1039..1040 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:37:26–37:27 | 1084..1085 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:41:27–41:28 | 1168..1169 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:43:26–43:27 | 1213..1214 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:5:39–5:40 | 132..133 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:7:15–7:16 | 168..169 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:8:46–8:47 | 215..216 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:8:48–8:49 | 217..218 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:9:37–9:38 | 255..256 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:9:69–9:70 | 287..288 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:9:71–9:72 | 289..290 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:9:73–9:74 | 291..292 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:11:35–11:36 | 359..360 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:15:18–15:19 | 423..424 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:15:54–15:55 | 459..460 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:15:56–15:57 | 461..462 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:16:6–16:7 | 469..470 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:17:18–17:19 | 489..490 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:23:27–23:28 | 642..643 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:25:47–25:48 | 708..709 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:25:49–25:50 | 710..711 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:27:27–27:28 | 760..761 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:29:47–29:48 | 826..827 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:29:49–29:50 | 828..829 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:30:36–30:37 | 866..867 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:31:35–31:36 | 903..904 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:4:29–4:30 | 91..92 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:32:19–32:20 | 924..925 | try_propagation | main | Checked output and assertions |
| E | weekend-db::memory | examples/memory.rs:33:20–33:21 | 946..947 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:30:67–30:68 | 1054..1055 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:30:69–30:70 | 1056..1057 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:30:71–30:72 | 1058..1059 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:31:18–31:19 | 1078..1079 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:34:39–34:40 | 1149..1150 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:34:63–34:64 | 1173..1174 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:34:73–34:74 | 1183..1184 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:36:42–36:43 | 1246..1247 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:37:32–37:33 | 1279..1280 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:5:39–5:40 | 139..140 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:41:43–41:44 | 1483..1484 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:42:40–42:41 | 1525..1526 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:42:64–42:65 | 1549..1550 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:44:40–44:41 | 1625..1626 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:45:21–45:22 | 1648..1649 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:47:46–47:47 | 1697..1698 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:47:70–47:71 | 1721..1722 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:6:41–6:42 | 211..212 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:12:15–12:16 | 357..358 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:13:42–13:43 | 400..401 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:13:44–13:45 | 402..403 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:14:57–14:58 | 460..461 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:14:59–14:60 | 462..463 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:15:45–15:46 | 508..509 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:15:47–15:48 | 510..511 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:18:5–18:7 | 551..553 | if | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:18:8–18:82 | 554..628 | short_circuit_or | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:18:31–18:32 | 577..578 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:18:71–18:72 | 617..618 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:21:35–21:36 | 713..714 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:22:47–22:48 | 762..763 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:22:49–22:50 | 764..765 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:23:20–23:21 | 786..787 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:25:52–25:53 | 841..842 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:29:37–29:38 | 961..962 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:29:61–29:62 | 985..986 | try_propagation | main | Checked output and assertions |
| E | weekend-db::raw_tasks | examples/raw_tasks.rs:4:29–4:30 | 98..99 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:30:71–30:72 | 1042..1043 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:32:71–32:72 | 1150..1151 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:32:73–32:74 | 1152..1153 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:34:16–34:17 | 1211..1212 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:36:17–36:18 | 1256..1257 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:45:59–45:60 | 1478..1479 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:45:61–45:62 | 1480..1481 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:7:36–7:37 | 172..173 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:52:31–52:32 | 1764..1765 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:53:56–53:57 | 1822..1823 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:8:88–8:89 | 262..263 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:9:44–9:45 | 308..309 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:11:50–11:51 | 389..390 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:11:52–11:53 | 391..392 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:12:16–12:17 | 409..410 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:15:31–15:32 | 505..506 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:17:64–17:65 | 585..586 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:28:40–28:41 | 914..915 | try_propagation | main | Checked output and assertions |
| E | weekend-db::simulated | examples/simulated.rs:29:53–29:54 | 969..970 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:45:54–45:55 | 1817..1818 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:48:50–48:51 | 1948..1949 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:49:35–49:36 | 1985..1986 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:57:40–57:41 | 2265..2266 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:60:37–60:38 | 2435..2436 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:62:41–62:42 | 2511..2512 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:64:20–64:21 | 2569..2570 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:66:39–66:40 | 2660..2661 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:67:9–67:11 | 2696..2698 | if | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:69:56–69:57 | 2816..2817 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:73:9–73:11 | 2934..2936 | if | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:73:30–73:31 | 2955..2956 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:79:35–79:36 | 3152..3153 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:82:37–82:38 | 3307..3308 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:98:5–98:8 | 3822..3825 | for_iteration | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:100:52–100:53 | 3925..3926 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:103:41–103:42 | 4073..4074 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:109:61–109:62 | 4292..4293 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:117:66–117:67 | 4559..4560 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:123:61–123:62 | 4739..4740 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:125:46–125:47 | 4848..4849 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:128:52–128:53 | 4926..4927 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:129:5–129:8 | 4933..4936 | for_iteration | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:130:32–130:33 | 4998..4999 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:135:67–135:68 | 5180..5181 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:135:69–135:70 | 5182..5183 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:142:51–142:52 | 5382..5383 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:144:37–144:38 | 5478..5479 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:146:24–146:25 | 5592..5593 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:148:51–148:52 | 5659..5660 | try_propagation | main | Checked output and assertions |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:150:37–150:38 | 5755..5756 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:36:31–36:32 | 1260..1261 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:37:31–37:32 | 1293..1294 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:45:33–45:34 | 1510..1511 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:48:6–48:7 | 1560..1561 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:51:33–51:34 | 1656..1657 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:54:6–54:7 | 1706..1707 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:57:34–57:35 | 1773..1774 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:58:52–58:53 | 1827..1828 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:59:44–59:45 | 1873..1874 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:61:7–61:8 | 1928..1929 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:63:39–63:40 | 1999..2000 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:64:44–64:45 | 2045..2046 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:66:7–66:8 | 2100..2101 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:69:17–69:18 | 2245..2246 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:70:17–70:18 | 2264..2265 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:72:26–72:27 | 2293..2294 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:86:17–86:18 | 2831..2832 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:87:17–87:18 | 2850..2851 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:98:69–98:70 | 3188..3189 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:99:17–99:18 | 3207..3208 | try_propagation | main | Checked output and assertions |
| E | weekend-db::study_progress | examples/study_progress.rs:100:26–100:27 | 3235..3236 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:33:52–33:53 | 1091..1092 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:36:16–36:17 | 1193..1194 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:39:69–39:70 | 1307..1308 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:40:16–40:17 | 1325..1326 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:43:50–43:51 | 1420..1421 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:44:16–44:17 | 1438..1439 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:47:44–47:45 | 1535..1536 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:53:51–53:52 | 1757..1758 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:56:61–56:62 | 1904..1905 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:57:16–57:17 | 1922..1923 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:61:56–61:57 | 2051..2052 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:65:44–65:45 | 2197..2198 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:73:5–73:7 | 2491..2493 | if | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:73:8–73:11 | 2494..2497 | pattern_test | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:75:57–75:58 | 2603..2604 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:76:62–76:63 | 2667..2668 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:78:56–78:57 | 2772..2773 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:86:61–86:62 | 3016..3017 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:10:14–10:16 | 305..307 | if | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:87:49–87:50 | 3067..3068 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:10:17–10:20 | 308..311 | pattern_test | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:13:59–13:60 | 472..473 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:23:24–23:25 | 760..761 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:25:35–25:36 | 803..804 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:28:35–28:36 | 896..897 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:29:73–29:74 | 971..972 | try_propagation | main | Checked output and assertions |
| E | weekend-db::typed | examples/typed.rs:30:16–30:17 | 989..990 | try_propagation | main | Checked output and assertions |
| E | xtask::xtask | xtask/src/mutations/preview.rs:279:5–279:7 | 9379..9381 | if | explain | Diagnostic fixture |
| E | xtask::xtask | xtask/src/mutations/preview.rs:279:8–279:11 | 9382..9385 | pattern_test | explain | Diagnostic fixture |
| E | xtask::xtask | xtask/src/mutations/preview.rs:281:12–281:14 | 9516..9518 | if | explain | Diagnostic fixture |

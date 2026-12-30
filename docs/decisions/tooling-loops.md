# Tier A bounded iteration and omitted second item

Rows for `quota_guest.rs`, `quota_host.rs`, `quota_oracle.rs` and
`quota_writeback.rs` use the [Linux quota replay](../tooling-review.md#linux-quota-replay).
All other rows use the macOS replay. Each requires both debug and release
on its own host.

The two [offline storage drills](../tooling-review.md#offline-storage-drills)
check retry destinations and serialized row contents in private test
executables. Neither issues a native device receipt.

Each E row binds a target, original source span, zero-based invocation
ordinal and exact unit test. An unmodified baseline must pass. Ordinarily
both profiles must naturally exhaust the loop after at least two items.
Replay selects the first such invocation by ordinal.

The two `break-0` pressure fixtures require a real refusal before
exhaustion. Each must see first and later items, then break after more
than two entries with equal pull and entry counts. Neither receives
natural exhaustion credit. Both still require all five bounded trials
and a failing workload assertion on the full second omission.

In three fresh processes the original iterator is limited to zero, one
and two items. A probe records pulls, body entries and the first delivered
position. Each bounded prefix must exhaust and fall through the loop.
An early return or break in a prefix earns no credit. Two more runs pull two items and suppress
delivery of the first or second item. Normally both fail the probe assertion
with the expected counts and position. For these five bounded runs only,
the fixture unwinds on completion and checks the private observation at
the test boundary.

For `ordered-N-HASH` the first omission instead triggers an original
assertion after item two enters the body first. A separate unbounded
first omission must do the same before another pull or loop exit.
The hash pins the assertion location and header. The natural exhaustion,
three ordinary prefixes and both second omissions remain mandatory.
See the [eight trials](../tooling-review.md#bounded-loop-replay).
An ordered binding with a `-calls-` suffix also requires the recorded
surviving omissions before the later call detects the missing item.
Only the unsaturated native fault sink admits `caught-0-HASH`. A second
baseline checks its expected ceiling panic. The final omission must add
the exact same-thread count mismatch described in the replay protocol.

A final run omits the second item from the original iterator, leaves the
remaining input intact and executes the original fixture without an
early unwind. **The named test must detect the omission with its own
assertion.** An unwrap, unrelated failure, timeout, missing activation
or survived omission cannot qualify on its own.

For `prefix-N` all seven trials apply to the selected invocation N.
For `next-N` the first omission activated and survived cleanly at N.
An eighth process omits the second item at N+1 in the same test. This
must trigger the fixture assertion. N+1 cannot supply the exhaustion
evidence for N.

For `calls-N-I-…-J` the test survives an omission at N. Each subsequent
trial starts a fresh process and waits for the first call after the
previous index to pull a second item. Empty calls, singletons and calls
that stop after one item cannot activate the change. The probe drops
just that second item and reports the absolute call index. All attempts
before J must activate and pass cleanly. J must trigger the named
assertion. Stop after six additional attempts or any inconclusive trial.
Use `next-N` for a detection at N+1. Both profiles must reproduce the
same ordered indices and outcomes, including every survivor.

These rows cover bounded loop behavior and sensitivity to a lost later
item. They do not establish natural empty or singleton inputs, the identity
of every value, rejection of malformed items, all cleanup effects, or
compiler MC/DC. Keep the natural event report separate.

The macOS pressure controller uses scripted command receipts and private files. Resource campaign fixtures replay copy and observation rows. Only the selected iterator is shortened. A passing trial says nothing about a live volume or peer.

## Source pins

| Source | SHA-256 |
| --- | --- |
| `fuzz/src/crash.rs` | `566728dab74379be3583338901a6af39cd90b566fbef7645ddb900f6316bdd51` |
| `fuzz/src/image.rs` | `63de519f564af89680e12d47201bc4696b1002f7ef8a5147f5a97146890f3884` |
| `fuzz/src/lib.rs` | `a94667d125c5f8371dd12932b9a0891514ae94be77d10086fbbb34c70632554e` |
| `fuzz/src/operations.rs` | `699520bfb6c1d8e9d34548176618b8aeefef3d5957e7eac187a793876265cc71` |
| `fuzz/src/registers.rs` | `88f2ce21409b69c670287872731b89a52cbc6eb1141eeae0498f14c839571fc7` |
| `fuzz/src/schedule.rs` | `6a1bed4fe291ce9ad20bcaf61352a5897d657e0cbae7b85dd6a47e63960f62d2` |
| `tools/decision-inventory/src/relocate.rs` | `a85fce9b4f217ae160b8431489cc6dd72edce9d0b6ad9327e1b373828709779c` |
| `tools/decision-inventory/src/review.rs` | `d9c9bc2dae9f1c66cdaee6e8466925a4cf80819f4be9d362effef7ed4c0a1bc9` |
| `xtask/src/artifact_trace.rs` | `55d849e84a52c849128f59b5833a99192e9bd4d516287f9664397c613593971e` |
| `xtask/src/benchmark.rs` | `3653c9156ce1af8f1b27d0e362419dd69706fac80f6dba29459455f105faddcf` |
| `xtask/src/compatibility.rs` | `036b3da70dc40dcbce45d4d0fe61894591c0674c180824fef40c7e89abfc37f4` |
| `xtask/src/coordinator_recovery.rs` | `44348037701dc920aef2c1347811959dd59825118fdc84e85110b18d616d750d` |
| `xtask/src/coverage.rs` | `3d07d03d270d14d16c4c9d960635c958dddb4e96a7ea17438da69a21e71fa5b6` |
| `xtask/src/coverage_verify.rs` | `fc387e1831c3817da904fcb651ee65cb353bd42b0f73a11c8401d1c86587c5a1` |
| `xtask/src/coverage_verify/tooling.rs` | `c58981ed21beb92033a2ebf1e46a21af218d8b66f52dca10de657f891752bfc5` |
| `xtask/src/delivery_matrix.rs` | `4f9dd091d8c13b533556b4a01b0fbe263f92cd37f64e904baabe54171751d0cf` |
| `xtask/src/instrumentation.rs` | `3854dbf5a03081fa56d57c1ca385054b5d6c2a4468e7cb26b87bd0d885d1632d` |
| `xtask/src/mutations.rs` | `2d786a7e5904214166a634379c4f843d9df5b3616fe6c69c23a0f411febaec56` |
| `xtask/src/mutations/preview.rs` | `0d962477f98b8588b03f1e09c5e42e1b3b89d4b55a339d021b93443d409aa78c` |
| `xtask/src/notices.rs` | `2d6834d5a92a0a43df738e84df3ef501a04a4ba380ac71949324cf930335862a` |
| `xtask/src/package.rs` | `54dca0ec2792e8aae7b97d68784f1369bb9151858c39bd02af18f6f61baedb34` |
| `xtask/src/probe.rs` | `5793e44937c675d43785de54db30ae555a4148038e8affc47377e2866e0c542b` |
| `xtask/src/r1_plan.rs` | `dc0e440a1089e4648441f38fa6888090b1e25f07358c737f9e572d5a67fd661b` |
| `xtask/src/r1_plan/qualify/dispatch/unix.rs` | `52fb4930781ba67ea34c2e9aca307607391f52b30d8cc2ab9264513eb4ba04d2` |
| `xtask/src/r1_plan/qualify/dispatch/unix/stage.rs` | `26b629a985b79c39cb86de70590cb497fbf22d128ec3b2bb93e1b4919884da49` |
| `xtask/src/r1_plan/qualify/worker.rs` | `b8b71f4cd12c9b9090140ce927196fc8fcd116e86d759c6bd6cd89e608f9d122` |
| `xtask/src/rust_source.rs` | `5b2e70c6ca96494204ea94d1adf8be2205135815724c321aa9739a2100434e17` |
| `xtask/src/sqlite_baseline.rs` | `ae7333775bfd88b326acd7a2dcf713ba3f756efb11d8cbced8c57a3413a2dc5f` |
| `xtask/src/trace_model.rs` | `34b77532f317f1a3a0edae74e4c89150b7b709668b2a6ad9ffcdb7904350627c` |
| `crates/weekend-db-macros/src/record.rs` | `328a45d7cfe315b3f1ff23e0627a8216ade91dcd265f62fae95a0c1b918e5ee8` |
| `tools/sqlite-baseline/src/sqlite.rs` | `895ce1949577b7f732eefae4ee771ac916cd32f353520710dee4dfbee629d236` |
| `xtask/src/clean.rs` | `6f6ee36687033547a9c1e1e47b1ba89091a51a76a0691a2a2b185866980bd241` |
| `xtask/src/r1_plan/qualify/bundle.rs` | `84293b3abe6373f0423264440d848c38a7059c0bab09166ef956bc5e58ae4249` |
| `xtask/src/snapshot_proof.rs` | `3a6f37f065f74bab278f2f6136cad970b979512f8daac485dabf77bc09811d0c` |
| `xtask/src/toolchain.rs` | `a0e44e9f90a3d893fa9402a64e4c860e44f0e3029020ce9f8395978fa92fa7b5` |
| `xtask/src/msrv.rs` | `d876ce05f0186880ecaccad0127023f48c865fccdd936665f47f4995be3e7910` |
| `xtask/src/r1_plan/qualify.rs` | `f990f8e5692180f61d8f4fb28b21513b5335ef1f53ab30b30283a1e7a0ec1e96` |
| `xtask/src/resource_campaign.rs` | `e4d14e6d1c316de2b553231802838ac9be62635ee70053e815b27af8adf2bf54` |
| `xtask/src/support.rs` | `d64da26cd4d4d511db3767fbf1ff37873f0b884268bbe0b214e10ef253e4add7` |
| `xtask/src/faults.rs` | `03fa8f55b5f08c20217d81f76ad25c615adb69bc875147dd1a59b7b7406c92c1` |
| `xtask/src/monthly_workload.rs` | `71ac19554b3062ff652d998987b1581f0ff47b948d26ae267b85b96f5c7e43a2` |
| `xtask/src/quota_enospc.rs` | `43bd939ce215ae97035dfed92fb610e0e2dd7c88ef18caa7255bdcc9bd4ccd34` |
| `xtask/src/snapshot_upgrade_linux.rs` | `daf6113e3e0039b56478371ec341d472f582c7fa5efb675cc59d46dc6c1ae853` |
| `xtask/src/supervise.rs` | `38dfdc2d4277992317fb1f675abc0ad57bb18059fa7ba6a8e7b26a4215bdf175` |
| `xtask/src/windows_trace.rs` | `4f34977a84b584686fd4182f4bac0e59a1aadcd9fba7419d991cf9214e7770d2` |
| `tools/decision-inventory/src/discovery.rs` | `a429a53f3a115e3e9727a90d9f14016efe220502268f2a3d6a9c3a03f34a6ffb` |
| `tools/decision-inventory/src/main.rs` | `7982a75a38267925a6e393346aa1518056abd1844f05abbd3a61eb5fc5542d0c` |
| `tools/resource-envelope/src/breadth.rs` | `d2e74da6de36c084220ec8667cd1217d780c6e9b095346fb4d99ec1016173007` |
| `tools/resource-envelope/src/breadth_sustained.rs` | `15f71391ac4aa121ed8c042c19019d6bf85c49e62cf8830e9dfd0da429e62284` |
| `tools/resource-envelope/src/compound.rs` | `8d34a9c2288017ceee1908099c6933e5519228d377c8062952d56af2f7f6e624` |
| `xtask/src/atomic_model.rs` | `50448779f151c6fa1e422f2cb26b4c849d97bdaacfbfb0384af531fe33da7084` |
| `xtask/src/c_sanitizers.rs` | `3382c0606e6bf6190b6f2899a9daee640f05ee981f08806644c6207f313bdb21` |
| `xtask/src/check.rs` | `3bb7eb71500eb443f0b2289608e3ae82eae5f196e97c7259629355c4d7cc445a` |
| `xtask/src/coverage_verify/children.rs` | `c3074f0b8bc18e754afe5ea8ce6c1e26a1a4856af332897b803c11f919825ed7` |
| `xtask/src/fuzz.rs` | `c49a25a0031ab3cbeaa6b4d303e0c396e2f7c2df8bf2825646403dcd41988680` |
| `xtask/src/helper_controls.rs` | `49040ad27c589978b71c5a956206dea29c0f5c2425d429e2389ada5604fecb37` |
| `xtask/src/mutations_windows.rs` | `975752a2f4a406e8ad1909b2a72a13de5a208cce1c0324e8dbbd3d21fc14b3c8` |
| `xtask/src/proof_set.rs` | `1c699f7f270eda5e1d46313c84de2d05a3acf37d3c68614f6afdc7ed307695d4` |
| `xtask/src/r1_plan/qualify/bundle/candidate.rs` | `d609688bb080b05c9688bdb2fd0d32eb1a7b2625cc971a019074e0de72f1f90c` |
| `xtask/src/resource_probe.rs` | `4b65da88f64119524ce2fe0257917214b1993625c022e07b131287eea1d2594d` |
| `xtask/src/sanitizers.rs` | `628faa18b3cdda609095732c491cb4b7d6da858440832c0a61c22feed421c6d7` |
| `xtask/src/source_inventory.rs` | `e62886bfb78ec71d344f598e85b065028c32ce1d77fe8896739cffdc52bda02d` |
| `xtask/src/quota_guest.rs` | `82ac24eb28590eb30de368270d622418d0d190e4f2ba1968b9df9c1f3f5565a9` |
| `xtask/src/quota_host.rs` | `a10d5cdb3722771de8b5a4e683b90fdc7e772dd3c13e2a25d8f408999de656c9` |
| `xtask/src/quota_oracle.rs` | `2e2be7f19cfd404eabe99e716a53f5eb97558b68431da95f1ba29b4ecc5c9bf9` |
| `xtask/src/quota_writeback.rs` | `946fba589218567fc275f45e648b8fed8cb87a91ef1dcc3a3bbf071b0fe2d4b4` |
| `xtask/src/maintenance_space.rs` | `402ec5e967227f12fc6e901e393fdedb253bef1bb235b510a94f8948753b43a0` |
| `fuzz/src/crdt.rs` | `d1e4d28b8725696dea685c90c8bc19961e07b8cc23b03c62acdb1b2902b57ad0` |
| `xtask/src/incident_recovery.rs` | `31caed485012a32064b678a8813c2536b8af550f3396bab2cc9acde893397cdb` |
| `xtask/src/mutations/receipt.rs` | `90d205e2a5b63fa25d149f7f2f1a4f65d5e0309d886f59bdf4e79f5ba65276ee` |
| `xtask/src/mutations/windows_receipt.rs` | `63446c8e6801230d98b1502df2ae43b4f65223c42bb76e3036adaca215a07b9b` |
| `xtask/src/serialization_scale.rs` | `396f0888a76395d2878c189d3a5a922206b0d055fa3b673cdaa84b88e36a78be` |
| `xtask/src/study_upgrade.rs` | `7624ba2e3597701b188598d0619a48560c4c512c12c0ff84838cedaeb7734782` |
| `tools/resource-envelope/src/main.rs` | `509a7f9b4dab43c6b2d79c3fe30f19df84ca76d5f5cd132891f7dcc74040eba6` |
| `xtask/src/snapshot_upgrade.rs` | `acf857f2c4cc8a40b9a1f64651cdb39fcda163aa42e792b6d9e4479edf60b73f` |
| `xtask/src/windows_faults.rs` | `eb3b485757058424ab0cb8f6a22eaba8f60bbbce0b50986eb04dc0788aea5e2d` |
| `apps/weekend-replicate/examples/live_month/native.rs` | `841d7a9611dc2232437056acbcd227d78e791d49a6885d0cbaa33629bb558b5e` |
| `apps/write-coordinator/src/native/sequenced.rs` | `05b48dac35ba15d3dd70ccb32c39cfec7913f3ae81d25e8792af52738cfa7ad2` |
| `examples/recovery_scale.rs` | `fa756312fabf321d8bc293556188cb3d0d9837ae7f63190625f5c00819d4ff86` |
| `tools/resource-envelope/src/resilience.rs` | `9968790397356be1f0c0f79136abf65de9bbd89983eb57165605372cbfc28b50` |
| `tools/serialization-scale/src/main.rs` | `0909b8979b84c66038abec340e86539bf10ada0df1f3d72e65672fc7708c01e8` |
| `xtask/src/apfs_exhaustion.rs` | `12ef784c0759564a5798981e461077ac58052af67d22ba3ff6f0e0ed0419c3b4` |
| `xtask/src/snapshot_month.rs` | `86bde06a13cae25ff0fd2ec05acef8cefb0988e08b14fde6ef7617f269be434a` |
| `xtask/src/study_soak.rs` | `430b55111e7145ab89fe9ce1ec5cfe94280dbb18b11087c4164a78e818cf650b` |
| `xtask/src/windows_compatibility.rs` | `addca6fc20d300c52b5dcd956e1fadc0e6e38dc6795799d0849a2367b5935f46` |
| `xtask/src/windows_quota.rs` | `a94ff2b36494652e075060f4c815dd941c6e45d65ef50d1fd3b8888ed080572e` |
| `tools/incident-recovery/src/main.rs` | `d111b97b7bd2dfee105d4e5a7c9b35a1666017fe5bc56250454d0a162179b56c` |
| `tools/sqlite-baseline/src/main.rs` | `c23d589cd3c1833cde4b1d10a7afd41af5664919de3cdbcbaae7a1d11d6cbe2f` |
| `tools/sqlite-baseline/src/workload.rs` | `bb225f63aac6d6fe49a0f35f9ff00cecd160a4104a084c2d005e167cddfc4c40` |
| `xtask/src/coverage_executables.rs` | `b66a6ffd7f2dee9b2fa0f4ce4986eddf4c6f8451dc9389c0cafd50f4da9c8634` |
| `xtask/src/coverage_verify/macros.rs` | `422aea797412ad07a56da62216dcc5a3b7b3ad9148d2b604d702042c031ece2e` |
| `xtask/src/soak.rs` | `16cfd322e40357f821510107c35500f24548edd4021f1396f3219a678bd3ad94` |
| `xtask/src/r1_plan/qualify/comparison.rs` | `c811104872c2502013343a80e481e0335c447f87ae974a0341014048c3b5fefd` |
| `crates/weekend-db-macros/src/model.rs` | `eda445d9f33ed95e5fa60ff06d2a4029242a927119bedda2c337aaa02f2b1447` |
| `crates/weekend-db-macros/src/resolution.rs` | `d0ed3f2be4e0ec996449970e5dd7964427a4cf7dc732a6ca391caaa3901c8d39` |
| `examples/crdt_policy_migration.rs` | `22b9e35114d1f922a01bb04bb252f255c74f63239e16354bc3f8e71172f48d2a` |
| `xtask/src/abi.rs` | `f7f089dfd602962861fe05505d6e0938c64cbc85098ef1677f555fb118a7df7a` |
| `xtask/src/quota_append.rs` | `d5990604414837b4892388b794167d8dc3d34e07073782d88d6ed022643b8c55` |
| `fuzz/src/adversarial.rs` | `6f5ba52ac952a27254b11d549e285881bfc77790a00f064cb70d7633193187ab` |
| `fuzz/src/history.rs` | `e0dd4f80613e9d92a5245d0349055ac64f76aae50af0e8f846ae530365459732` |
| `fuzz/src/namespace.rs` | `4b6255be88ad490dcdbf0d37bcac5f7220d7027348419b863add6675b9ca1568` |
| `fuzz/src/typed.rs` | `24b7fe87c47222a7a7db431cda2bcf7d9df6c8884c8e22b78385caa1cc1dbbb0` |
| `fuzz/src/values.rs` | `b3330f3d996c0f2bd5932c11e169195a5e19258915bfda8f08b97352b4ce896c` |
| `tools/monthly_workload.rs` | `693a87afddca4922dea6504ce7df666691c991011db24a6d282c1e0470e36ebf` |
| `tools/serialization-scale/examples/cache-forks.rs` | `e504d96c0ebc13bdf2ec04547d2934de7844486698585576ee2b6cce6603ff0d` |
| `tools/soak/src/main.rs` | `4c8ef94a3f9e98df11d79e558d1f242032ba9a2e4402e88e7e053cca2090910f` |
| `xtask/src/incident_recovery/verify.rs` | `158273827d1d93d524cecc3a0584ed1b32d4d62b23abb3eab6eb3f0ecfe97bb3` |
| `examples/storage_lifecycle.rs` | `4da7d05f6b531ffa74b348fde35e6a235ab7653e7ea239902a5d3073ccc35eb6` |
| `fuzz/src/coordinator.rs` | `1427f64e32c15a5f255c50b4cb429320757d36e0fd9aa3d14be4b74fd1ff2e10` |
| `fuzz/src/derive.rs` | `09da8b335c76ab3ef393ce8f64a31480e0ad0f4dbe6f492b685593731532e448` |
| `fuzz/src/peer.rs` | `8313a8b86ae207c8aa404266bef1ec115c06655b9f620a701788a9d6b2c13259` |
| `fuzz/src/snapshot.rs` | `5494ffef0ccb1a202a2b7f0874d38844742d06e2f38a6a95d6819892498b6969` |
| `xtask/src/coordinator_recovery/verify.rs` | `8dbf3a3f51369d9618e0fac4328bfe8d6d2e92013608bc686eea3946fa793f87` |
| `xtask/src/delivery.rs` | `6fd257af131db1925e24b1ed44752d824be5e615f5f59e8361b184fb372f0d63` |
| `xtask/src/r1_plan/qualify/dispatch.rs` | `a82765777a30f97159c2507d35c68137c4ae792541c93e9dfb59eb99b2526a4e` |
| `xtask/src/r1_plan/qualify/worker/hosts.rs` | `82d87aaa74ba5880da85da85ab5efa2ef1089ee5ed08309bfb023bdd5146b620` |
| `examples/rust_package/src/main.rs` | `d3cf18dc8a86672f871f72e3102b0791ecfb82e7624cdc5f5b81765edd27e045` |
| `examples/study_progress.rs` | `955a8a62fe2985ff37788d30e93b679137985e9e93ec228a894c8c10c024b8a0` |
| `apps/study-peer/src/native/protocol.rs` | `78dbf484dab58555b5a066b5c1cfef3df5b8f3970d651d656c8a4579a4fc11e9` |
| `examples/native_faults.rs` | `9ebc913b03ec6a550e10865c1628379514c54bf32bd7e3c2ef74913f6adba140` |
| `tools/quota/fixture.rs` | `04758e5f7ba804c3348f9f6602d51679dd348d52e2c1edc9a66bf42f5de958aa` |
| `xtask/src/windows_process.rs` | `89549e971c4e51a4f9ef2a8c177107cb7da04144dac73f0e9d5c0d3ee439698d` |
| `xtask/src/follower_backup.rs` | `27635ce94ecaebc27c6ba86dc3ec6d7ef63761bcaa260300522b734c4dfbc713` |
| `xtask/src/r1_plan/qualify/dispatch/retry.rs` | `effaa47a37a8758cf2976a9cf2e1c8be079673142113275f84e22143dca85e63` |
| `xtask/src/replica_progress/monitor.rs` | `53081b155fe4a54391d4cee507f711013dcbac79cfb2c181963f05b26066061c` |
| `src/storage/replacement.rs` | `758de2d4ff064a05b11d046097206602d2f2504f9748d2d0e99ec3693b12ebdf` |
| `xtask/src/delivered_faults.rs` | `adb0c3f9e44844324ba67e6550123424b4b6fd2231605c3c39dd23d01c795861` |
| `fuzz/src/foreign.rs` | `f905795854b2abf39ed250b5931a879bd4b6afbdada9498188a4cd96fad648f9` |
| `tools/atomic-model/src/main.rs` | `c1f7d1dbc214e94b68c0b32b8953dded87711d13c42b1346e9fc100a903e1ad2` |

| Status | Target | Source span | Bytes | Kind | Owner | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:38:5–38:8 | 1130..1133 | for_iteration | stage | prefix-0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:289:5–289:8 | 9723..9726 | for_iteration | commit_crash | prefix-0=tests::publication_and_interrupted_witness_repair_replay |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:63:5–63:8 | 1906..1909 | for_iteration | crc | prefix-0=image::fixture_crc_matches_the_ecma_vector |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:65:9–65:12 | 1973..1976 | for_iteration | crc | prefix-0=image::fixture_crc_matches_the_ecma_vector |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/lib.rs:35:9–35:12 | 1053..1056 | for_iteration | fixture_image | prefix-0=namespace::replay_namespace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:36:5–36:8 | 1161..1164 | for_iteration | logical_crc | prefix-0=operations::tests::replay_operations |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:87:9–87:12 | 2595..2598 | for_iteration | resolve | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:100:9–100:12 | 3038..3041 | for_iteration | union | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:108:9–108:12 | 3378..3381 | for_iteration | wire | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:110:13–110:16 | 3465..3468 | for_iteration | wire | prefix-0=registers::replay_register_causality |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:155:5–155:8 | 4341..4344 | for_iteration | txn_schedule | prefix-0=schedule::checked_in_schedules_replay |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:10:5–10:8 | 416..419 | for_iteration | group | prefix-15=relocate::tests::moves_only_unique_unchanged_selectors |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:800:9–800:12 | 33485..33488 | for_iteration | markdown | prefix-0=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | xtask::xtask | xtask/src/artifact_trace.rs:59:5–59:8 | 1904..1907 | for_iteration | clean_env | prefix-0=artifact_trace::tests_artifacts::trace_environment_retains_only_expected_toolchain_inputs |
| E | xtask::xtask | xtask/src/benchmark.rs:161:5–161:8 | 5576..5579 | for_iteration | summarize | prefix-0=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/benchmark.rs:163:9–163:12 | 5662..5665 | for_iteration | summarize | prefix-0=benchmark::tests::aggregation_preserves_raw_case_order_median_range_and_image_size |
| E | xtask::xtask | xtask/src/compatibility.rs:316:9–316:12 | 10453..10456 | for_iteration | storage_cases | prefix-0=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:357:5–357:8 | 11876..11879 | for_iteration | snapshot_cases | prefix-0=compatibility::tests_workloads::both_snapshot_directions_must_bind_the_receipts_to_the_export |
| E | xtask::xtask | xtask/src/compatibility.rs:429:5–429:8 | 14387..14390 | for_iteration | typed_cases | prefix-0=compatibility::tests_workloads::staged_migration_requires_preserved_bytes_then_new_writes |
| E | xtask::xtask | xtask/src/compatibility.rs:287:5–287:8 | 9271..9274 | for_iteration | storage_cases | prefix-0=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/compatibility.rs:300:9–300:12 | 9822..9825 | for_iteration | storage_cases | prefix-0=compatibility::tests::storage_matrix_preserves_both_writer_directions_and_rejects_mutating_readers |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:126:5–126:8 | 4268..4271 | for_iteration | validate | prefix-0=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coverage.rs:37:9–37:12 | 1383..1386 | for_iteration | append_exclusion | prefix-0=coverage::tests::custom_cargo_home_is_literal_and_does_not_expand_product_scope |
| E | xtask::xtask | xtask/src/coverage_verify.rs:72:5–72:8 | 2120..2123 | for_iteration | stages | prefix-0=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify.rs:73:9–73:12 | 2185..2188 | for_iteration | stages | prefix-0=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify.rs:77:5–77:8 | 2310..2313 | for_iteration | stages | prefix-0=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify.rs:84:9–84:12 | 2729..2732 | for_iteration | stages | prefix-1=coverage_verify::tests_artifacts::coverage_stages_follow_each_execution_status |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:29:5–29:8 | 1122..1125 | for_iteration | summarize | prefix-0=coverage_verify::tooling::tests::tooling_filters_dependencies_and_records_unmapped_files |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:61:5–61:8 | 2390..2393 | for_iteration | aggregate | prefix-0=coverage_verify::tooling::tests::tooling_filters_dependencies_and_records_unmapped_files |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:487:5–487:8 | 16928..16931 | for_iteration | verify_isolated | prefix-0=delivery_matrix::tests_artifacts::unix_lane_requires_every_relocation_and_isolated_package |
| E | xtask::xtask | xtask/src/instrumentation.rs:23:5–23:8 | 627..630 | for_iteration | environment | prefix-0=instrumentation::tests::hostile_inherited_flags_and_suppressions_are_replaced |
| E | xtask::xtask | xtask/src/mutations.rs:431:9–431:12 | 14381..14384 | for_iteration | finish_output | prefix-0=mutations::tests::standalone_cleanup_requires_success_and_keeps_receipt_inputs |
| E | xtask::xtask | xtask/src/mutations/preview.rs:156:9–156:12 | 5146..5149 | for_iteration | acquire | prefix-0=mutations::preview::tests::cache_leases_are_exclusive_and_refresh_even_backdated_inputs |
| E | xtask::xtask | xtask/src/notices.rs:121:5–121:8 | 4152..4155 | for_iteration | candidates | prefix-0=notices::tests::actual_packages_not_unused_metadata_and_review_gates |
| E | xtask::xtask | xtask/src/package.rs:82:5–82:8 | 2572..2575 | for_iteration | source_hashes | prefix-0=package::tests_artifacts::package_source_pins_include_untracked_inputs_and_skip_output |
| E | xtask::xtask | xtask/src/probe.rs:35:5–35:8 | 1047..1050 | for_iteration | labels | prefix-0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/probe.rs:36:9–36:12 | 1090..1093 | for_iteration | labels | prefix-0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/probe.rs:54:9–54:12 | 1604..1607 | for_iteration | labels | prefix-0=probe::tests::full_inventory_preserves_29_cases_and_explicit_skips |
| E | xtask::xtask | xtask/src/r1_plan.rs:243:5–243:8 | 7393..7396 | for_iteration | render | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan.rs:260:13–260:16 | 8197..8200 | for_iteration | render | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix.rs:145:5–145:8 | 4132..4135 | for_iteration | collect | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:126:5–126:8 | 4147..4150 | for_iteration | stage | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:179:5–179:8 | 5979..5982 | for_iteration | stage | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::pinned_retry_stages_both_unix_hosts_and_windows_without_certifying_contents |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:56:5–56:8 | 1514..1517 | for_iteration | jobs | prefix-0=r1_plan::qualify::worker::tests::selection_never_substitutes_a_different_host_or_profile |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:84:5–84:8 | 2412..2415 | for_iteration | attempts | prefix-0=r1_plan::qualify::worker::tests::incomplete_latest_attempt_blocks_fallback_and_gaps_are_rejected |
| E | xtask::xtask | xtask/src/rust_source.rs:40:5–40:8 | 1313..1316 | for_iteration | copy_sources | prefix-0=rust_source::tests::source_inventory_is_explicit_private_and_in_tree |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:223:17–223:20 | 7360..7363 | for_iteration | summarize | prefix-0=sqlite_baseline::tests::frozen_forward_digest_and_timing_sample_admission |
| E | xtask::xtask | xtask/src/trace_model.rs:158:25–158:28 | 5913..5916 | for_iteration | expected | prefix-1=trace_model::tests::finite_v1_conflicts_and_durable_history |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:67:5–67:8 | 2679..2682 | for_iteration | expand | next-0=derive::record::tests_local::later_field_must_not_redeclare_record_options |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:82:5–82:8 | 3063..3066 | for_iteration | expand | prefix-0=derive::record::tests_local::later_field_must_not_redeclare_record_options |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:37:9–37:12 | 1190..1193 | for_iteration | logical_crc | next-0=operations::tests::replay_operations |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:84:5–84:8 | 2206..2209 | for_iteration | sizes | next-0=tests::history_survives_reopen_gc_vacuum_backup_and_restore |
| E | xtask::xtask | xtask/src/artifact_trace.rs:628:5–628:8 | 22609..22612 | for_iteration | verify_frozen | next-0=artifact_trace::tests_artifacts::frozen_consumers_require_all_three_unchanged_inputs |
| E | xtask::xtask | xtask/src/clean.rs:49:5–49:8 | 1486..1489 | for_iteration | plan | next-0=clean::tests::cleanup_keeps_proofs_and_runner_until_explicitly_requested |
| E | xtask::xtask | xtask/src/clean.rs:29:9–29:12 | 892..895 | for_iteration | plan | next-0=clean::tests::all_paths_are_validated_before_removing_any |
| E | xtask::xtask | xtask/src/coverage.rs:290:5–290:8 | 9763..9766 | for_iteration | calibrate | prefix-0=coverage::tests_artifacts::independent_effects_are_calibrated_before_workspace_reporting |
| E | xtask::xtask | xtask/src/coverage_verify.rs:126:5–126:8 | 3809..3812 | for_iteration | commands_with_exit | prefix-0=coverage_verify::macros::tests_artifacts::replay_rejects_changed_merged_profile_after_exact_diagnostic |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:84:9–84:12 | 3362..3365 | for_iteration | aggregate | next-0=coverage_verify::tests_artifacts::child_and_tooling_reports_keep_separate_mappings |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:396:5–396:8 | 13382..13385 | for_iteration | verify_windows_trace | next-0=delivery_matrix::tests::delivery_windows_trace_requires_each_outcome_and_the_delivered_dll |
| E | xtask::xtask | xtask/src/notices.rs:116:5–116:8 | 3982..3985 | for_iteration | candidates | prefix-0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices |
| E | xtask::xtask | xtask/src/notices.rs:203:5–203:8 | 7335..7338 | for_iteration | collect | prefix-0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices |
| E | xtask::xtask | xtask/src/notices.rs:231:9–231:12 | 8704..8707 | for_iteration | collect | prefix-0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices |
| E | xtask::xtask | xtask/src/r1_plan.rs:107:5–107:8 | 3105..3108 | for_iteration | affected | next-0=r1_plan::tests::ledger_bound_cases_survive_full_and_affected_planning |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:119:5–119:8 | 3764..3767 | for_iteration | replay | prefix-0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/rust_source.rs:250:13–250:16 | 8694..8697 | for_iteration | qualify | prefix-0=rust_source::tests_planning::compile_only_the_delivered_private_consumer_offline |
| E | xtask::xtask | xtask/src/snapshot_proof.rs:76:5–76:8 | 2627..2630 | for_iteration | scrub_keys | prefix-1=snapshot_proof::tests_workloads::snapshot_artifacts_exclude_discarded_keys_and_combined_errors_are_preserved |
| E | xtask::xtask | xtask/src/toolchain.rs:326:5–326:8 | 10423..10426 | for_iteration | consumers | prefix-1=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | xtask::xtask | xtask/src/toolchain.rs:393:5–393:8 | 13180..13183 | for_iteration | plan | prefix-0=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | xtask::xtask | xtask/src/toolchain.rs:464:9–464:12 | 15870..15873 | for_iteration | plan | prefix-0=toolchain::tests_artifacts::discovery_parses_private_utf16_and_only_plans_packaged_consumers |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/record.rs:11:5–11:8 | 404..407 | for_iteration | expand | prefix-0=derive::record::tests_local::both_struct_attributes_supply_required_options |
| E | xtask::xtask | xtask/src/artifact_trace.rs:298:5–298:8 | 10139..10142 | for_iteration | local | prefix-0=artifact_trace::tests_artifacts::offline_relocation_binds_overlaid_sources_all_consumers_and_library |
| E | xtask::xtask | xtask/src/msrv.rs:357:5–357:8 | 12147..12150 | for_iteration | run_isolated | prefix-0=msrv::tests_artifacts::offline_minimum_delivery_checks_odin_and_every_isolated_library |
| E | xtask::xtask | xtask/src/msrv.rs:105:9–105:12 | 3418..3421 | for_iteration | run_checks | prefix-0=msrv::tests_artifacts::offline_checks_split_the_locked_compile_and_execution_deadlines |
| E | xtask::xtask | xtask/src/r1_plan.rs:157:5–157:8 | 4941..4944 | for_iteration | campaign_cases | prefix-0=r1_plan::tests_local::all_three_hosts_keep_both_profiles_for_their_first_shard |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:232:5–232:8 | 8466..8469 | for_iteration | save | prefix-0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:252:5–252:8 | 9025..9028 | for_iteration | verify_files | prefix-0=r1_plan::qualify::tests_planning::archived_schedule_indexes_missing_and_rejected_receipts_separately |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:207:9–207:12 | 6456..6459 | for_iteration | job | prefix-0=r1_plan::qualify::worker::tests_planning::isolated_worker_completes_the_next_attempt_and_audits_without_rerunning |
| E | xtask::xtask | xtask/src/resource_campaign.rs:583:5–583:8 | 22478..22481 | for_iteration | archive | prefix-0=resource_campaign::tests_workloads::driver_overlay_tracks_each_current_input_while_pin_comes_from_the_archive |
| E | xtask::xtask | xtask/src/support.rs:331:9–331:12 | 10760..10763 | for_iteration | hash_tree::visit | prefix-1=support::tests_local::copied_tree_preserves_nested_contents_and_rejects_aliases_before_creation |
| E | xtask::xtask | xtask/src/artifact_trace.rs:418:5–418:8 | 14655..14658 | for_iteration | docker_retire | prefix-0=artifact_trace::tests_artifacts::cleanup_needs_absence_even_when_both_removals_returned_success |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:773:5–773:8 | 26897..26900 | for_iteration | verify | prefix-0=delivery_matrix::tests_artifacts::each_controller_must_match_its_platform_and_original_tree |
| E | xtask::xtask | xtask/src/faults.rs:828:9–828:12 | 28079..28082 | for_iteration | exercise_package | prefix-0=faults::tests_workloads::relocated_package_rejects_a_failed_build_before_running_a_consumer |
| E | xtask::xtask | xtask/src/faults.rs:864:9–864:12 | 29795..29798 | for_iteration | exercise_package | prefix-0=faults::tests_workloads::relocated_package_rejects_a_failed_build_before_running_a_consumer |
| E | xtask::xtask | xtask/src/monthly_workload.rs:701:13–701:16 | 24803..24806 | for_iteration | run | prefix-0=monthly_workload::tests_local::incomplete_first_day_cannot_publish_a_month_for_either_driver |
| E | xtask::xtask | xtask/src/monthly_workload.rs:270:9–270:12 | 9017..9020 | for_iteration | run | prefix-0=monthly_workload::tests_local::incomplete_first_day_cannot_publish_a_month_for_either_driver |
| E | xtask::xtask | xtask/src/quota_enospc.rs:113:9–113:12 | 3440..3443 | for_iteration | run | prefix-0=quota_enospc::tests_workloads::offline_worker_copyback_requires_a_complete_receipt_and_unchanged_driver |
| E | xtask::xtask | xtask/src/r1_plan.rs:256:9–256:12 | 7937..7940 | for_iteration | render | prefix-0=r1_plan::tests_local::adjacent_shards_preserve_the_exact_stripe_and_both_profiles |
| E | xtask::xtask | xtask/src/resource_campaign.rs:680:9–680:12 | 26092..26095 | for_iteration | docker | prefix-0=resource_campaign::tests_local::a_failed_worker_receipt_cannot_qualify_even_after_successful_copyback_and_cleanup |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:297:13–297:16 | 10252..10255 | for_iteration | prepare | prefix-0=snapshot_upgrade::linux::tests_local::preparation_tracks_both_copied_executables_and_the_archived_lock |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:207:9–207:12 | 6796..6799 | for_iteration | prepare | prefix-0=snapshot_upgrade::linux::tests_local::preparation_tracks_both_copied_executables_and_the_archived_lock |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:332:9–332:12 | 11972..11975 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:219:5–219:8 | 7200..7203 | for_iteration | summarize | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:222:13–222:16 | 7322..7325 | for_iteration | summarize | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/supervise.rs:743:13–743:16 | 25755..25758 | for_iteration | descendants | prefix-0=supervise::unix::controls::discovery_walks_known_ancestors_and_never_reuses_a_reaped_root_pid |
| E | xtask::xtask | xtask/src/windows_trace.rs:91:5–91:8 | 2842..2845 | for_iteration | verified | prefix-0=windows_trace::tests_artifacts::only_declared_features_and_all_three_payloads_can_pass |
| E | xtask::xtask | xtask/src/windows_trace.rs:124:9–124:12 | 4066..4069 | for_iteration | verified | prefix-2=windows_trace::tests_artifacts::only_declared_features_and_all_three_payloads_can_pass |
| E | xtask::xtask | xtask/src/windows_trace.rs:154:5–154:8 | 5159..5162 | for_iteration | canonical_windows | prefix-0=windows_trace::tests_artifacts::loader_aliases_stay_within_the_selected_drive_or_unc_share |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:326:5–326:8 | 12559..12562 | for_iteration | discover | prefix-0=catalog::pins_exact_workspace_and_separates_test_targets |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:252:13–252:16 | 9156..9159 | for_iteration | discover | prefix-0=catalog::pins_exact_workspace_and_separates_test_targets |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:553:5–553:8 | 19359..19362 | for_iteration | markdown | prefix-0=cli::explicit_test_scope_and_parse_failures_are_visible_in_both_reports |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:577:9–577:12 | 20893..20896 | for_iteration | markdown | prefix-1=cli::explicit_test_scope_and_parse_failures_are_visible_in_both_reports |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:594:5–594:8 | 21569..21572 | for_iteration | markdown | next-2=cli::legacy_and_empty_scopes_keep_module_totals_and_ledger_links |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:649:5–649:8 | 24041..24044 | for_iteration | main | prefix-1=cli::explicit_test_scope_and_parse_failures_are_visible_in_both_reports |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:42:5–42:8 | 1260..1263 | for_iteration | pins | prefix-1=review::tests::cached_test_names_are_scoped_to_the_pinned_file_and_current_review |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:515:5–515:8 | 19557..19560 | for_iteration | reconcile | prefix-0=review::tests::cached_test_names_are_scoped_to_the_pinned_file_and_current_review |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:53:5–53:8 | 1337..1340 | for_iteration | dag | prefix-0=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:67:5–67:8 | 1686..1689 | for_iteration | dag | prefix-0=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:81:5–81:8 | 2166..2169 | for_iteration | check_transaction_budget | prefix-0=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:100:5–100:8 | 2813..2816 | for_iteration | stage | prefix-2=breadth::tests_local::drafts_write_exactly_the_half_open_key_range |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:198:5–198:8 | 5647..5650 | for_iteration | verify_values | next-0=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:207:9–207:12 | 5991..5994 | for_iteration | verify_values | prefix-0=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:212:9–212:12 | 6175..6178 | for_iteration | verify_values | next-0=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:255:5–255:8 | 7553..7556 | for_iteration | verify_retained | prefix-0=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth_sustained.rs:51:5–51:8 | 1463..1466 | for_iteration | snapshot_sample | prefix-0=breadth::sustained::tests_local::samples_distinguish_seeded_and_advanced_lane_boundaries |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:56:5–56:8 | 1489..1492 | for_iteration | hash | prefix-2=tests_local::byte_oracle_is_incremental_and_order_sensitive |
| E | xtask::xtask | xtask/src/artifact_trace.rs:800:9–800:12 | 29274..29277 | for_iteration | run | prefix-0=artifact_trace::tests_artifacts::offline_relocation_rejects_mismatched_package_and_publishable_manifest |
| E | xtask::xtask | xtask/src/atomic_model.rs:38:9–38:12 | 1201..1204 | for_iteration | run | prefix-0=atomic_model::tests_artifacts::both_models_require_their_own_failures_under_the_selected_toolchain |
| E | xtask::xtask | xtask/src/benchmark.rs:51:5–51:8 | 1622..1625 | for_iteration | parse | prefix-12=benchmark::tests::malformed_incomplete_and_inconsistent_samples_reject |
| E | xtask::xtask | xtask/src/c_sanitizers.rs:135:9–135:12 | 4945..4948 | for_iteration | run | prefix-0=c_sanitizers::tests_artifacts::shared_runtime_transcript_requires_four_calibrations_before_all_consumers |
| E | xtask::xtask | xtask/src/c_sanitizers.rs:176:9–176:12 | 6257..6260 | for_iteration | run | prefix-0=c_sanitizers::tests_artifacts::shared_runtime_transcript_requires_four_calibrations_before_all_consumers |
| E | xtask::xtask | xtask/src/check.rs:183:5–183:8 | 5849..5852 | for_iteration | run | prefix-2=check::tests_artifacts::failed_prelude_or_first_profile_prevents_further_checks |
| E | xtask::xtask | xtask/src/clean.rs:10:5–10:8 | 205..208 | for_iteration | no_symlinks | next-1=clean::tests_artifacts::dry_plan_and_cleanup_agree_on_cache_files_nested_builds_and_proofs |
| E | xtask::xtask | xtask/src/clean.rs:87:5–87:8 | 2779..2782 | for_iteration | run | next-0=clean::tests_artifacts::dry_plan_and_cleanup_agree_on_cache_files_nested_builds_and_proofs |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:240:9–240:12 | 8768..8771 | for_iteration | run | prefix-0=coordinator_recovery::tests_workloads::replay_moves_both_products_out_of_each_build_and_refuses_incomplete_schedules |
| E | xtask::xtask | xtask/src/coverage_verify.rs:432:5–432:8 | 14784..14787 | for_iteration | target_set | prefix-1=coverage_verify::tests_artifacts::replay_relativizes_each_target_and_rejects_manifest_or_source_outside_checkout |
| E | xtask::xtask | xtask/src/coverage_verify.rs:437:9–437:12 | 15018..15021 | for_iteration | target_set | prefix-1=coverage_verify::tests_artifacts::replay_relativizes_each_target_and_rejects_manifest_or_source_outside_checkout |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:78:5–78:8 | 2739..2742 | for_iteration | bind | next-0=coverage_verify::children::tests::every_launch_needs_one_distinct_child_profile_for_the_exact_binary |
| E | xtask::xtask | xtask/src/fuzz.rs:192:9–192:12 | 7210..7213 | for_iteration | run | prefix-0=fuzz::tests_artifacts::clean_exit_cannot_hide_an_artifact_or_zero_completed_runs |
| E | xtask::xtask | xtask/src/helper_controls.rs:441:5–441:8 | 14784..14787 | for_iteration | test_package | prefix-0=helper_controls::tests_workloads::helper_campaign_records_both_profiles_and_only_approved_skips |
| E | xtask::xtask | xtask/src/helper_controls.rs:471:5–471:8 | 15865..15868 | for_iteration | qualify | prefix-0=helper_controls::tests_workloads::helper_campaign_records_both_profiles_and_only_approved_skips |
| E | xtask::xtask | xtask/src/mutations.rs:336:5–336:8 | 11359..11362 | for_iteration | copy_source | prefix-0=mutations::preview::tests_planning::incremental_preview_distinguishes_survival_and_restores_source |
| E | xtask::xtask | xtask/src/mutations_windows.rs:180:5–180:8 | 6804..6807 | for_iteration | artifact_path | prefix-2=mutations::windows::tests::windows_artifact_requires_one_real_owned_test_executable |
| E | xtask::xtask | xtask/src/notices.rs:46:5–46:8 | 1497..1500 | for_iteration | relative | prefix-7=notices::tests_artifacts::workspace_and_package_notice_discovery_have_distinct_boundaries |
| E | xtask::xtask | xtask/src/notices.rs:49:5–49:8 | 1551..1554 | for_iteration | relative | next-2=notices::tests_artifacts::workspace_and_package_notice_discovery_have_distinct_boundaries |
| E | xtask::xtask | xtask/src/proof_set.rs:109:5–109:8 | 3214..3217 | for_iteration | verify_files | prefix-2=proof_set::tests::copy_stops_at_the_first_failed_file_or_readback |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:163:5–163:8 | 5641..5644 | for_iteration | plan_for | prefix-0=r1_plan::qualify::tests::committed_inputs_ignore_worktree_and_later_head |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle/candidate.rs:79:5–79:8 | 2732..2735 | for_iteration | check | prefix-0=r1_plan::qualify::bundle::candidate::tests::every_candidate_receipt_is_required_even_after_schedule_success |
| E | xtask::xtask | xtask/src/resource_campaign.rs:491:17–491:20 | 18423..18426 | for_iteration | worker | prefix-0=resource_campaign::tests_workloads::recovery_driver_replays_all_phases_and_distinguishes_a_missing_control_image |
| E | xtask::xtask | xtask/src/resource_probe.rs:369:9–369:12 | 12444..12447 | for_iteration | run | prefix-0=resource_probe::tests_workloads::cache_measurements_bind_the_unmodified_reference_to_the_instrumented_copy |
| E | xtask::xtask | xtask/src/sanitizers.rs:124:5–124:8 | 3184..3187 | for_iteration | calibrate_runtime | prefix-0=sanitizers::tests_artifacts::recorded_runtime_and_both_calibration_diagnostics_precede_workspace_tests |
| E | xtask::xtask | xtask/src/source_inventory.rs:32:5–32:8 | 1064..1067 | for_iteration | snapshot | next-0=source_inventory::tests_local::source_and_seed_snapshots_hash_different_scopes |
| E | xtask::xtask | xtask/src/source_inventory.rs:8:5–8:8 | 300..303 | for_iteration | snapshot | next-0=source_inventory::tests_local::source_and_seed_snapshots_hash_different_scopes |
| E | xtask::xtask | xtask/src/trace_model.rs:61:9–61:12 | 2004..2007 | for_iteration | encode | prefix-0=trace_model::tests::v2_validation_matrix_and_v1_prefix_are_frozen |
| E | xtask::xtask | xtask/src/trace_model.rs:62:13–62:16 | 2042..2045 | for_iteration | encode | prefix-0=trace_model::tests::v2_validation_matrix_and_v1_prefix_are_frozen |
| E | xtask::xtask | xtask/src/quota_guest.rs:61:5–61:8 | 1670..1673 | for_iteration | identity | next-0=quota_guest::tests_local::identity_needs_both_credential_rows_and_all_four_ids |
| E | xtask::xtask | xtask/src/quota_guest.rs:75:5–75:8 | 2201..2204 | for_iteration | identity | next-0=quota_guest::tests_local::identity_checks_each_capability_and_requires_empty_groups |
| E | xtask::xtask | xtask/src/quota_host.rs:592:9–592:12 | 19506..19509 | for_iteration | cleanup_with | prefix-0=quota_host::tests_local::cleanup_observes_absence_together_and_detaches_only_original_devices |
| E | xtask::xtask | xtask/src/quota_host.rs:602:5–602:8 | 19778..19781 | for_iteration | cleanup_with | prefix-1=quota_host::tests::cleanup_requires_both_absences_in_one_observation |
| E | xtask::xtask | xtask/src/quota_host.rs:739:9–739:12 | 24055..24058 | for_iteration | normal | prefix-0=quota_host::tests_local::guest_calibrates_then_preserves_revision_three_until_retry |
| E | xtask::xtask | xtask/src/quota_host.rs:1288:9–1288:12 | 45206..45209 | for_iteration | maintenance | prefix-0=quota_host::tests_local::maintenance_replays_failures_reopens_and_retries_across_all_three_operations |
| E | xtask::xtask | xtask/src/quota_oracle.rs:305:5–305:8 | 12201..12204 | for_iteration | owned_loops | prefix-0=quota_oracle::tests_local::loop_inventory_requires_every_owner_in_order_and_exact_mount_identity |
| E | xtask::xtask | xtask/src/quota_oracle.rs:134:5–134:8 | 4461..4464 | for_iteration | verify_probe | next-0=quota_oracle::tests_local::identity_probe_needs_headroom_in_both_space_measurements |
| E | xtask::xtask | xtask/src/quota_writeback.rs:596:9–596:12 | 19180..19183 | for_iteration | qualify | prefix-0=quota_host::writeback::tests_local::offline_publication_distinguishes_retry_from_witness_repair |
| E | xtask::xtask | xtask/src/maintenance_space.rs:1122:9–1122:12 | 41038..41041 | for_iteration | qualify | prefix-0=maintenance_space::native::tests_workloads::protected_images_survive_all_three_partial_copies_and_retries |
| E | xtask::xtask | xtask/src/maintenance_space.rs:1419:13–1419:16 | 53215..53218 | for_iteration | run | prefix-0=maintenance_space::native::tests_workloads::cleanup_checks_publication_while_ballast_stays_present |
| E | xtask::xtask | xtask/src/resource_campaign.rs:753:5–753:8 | 28493..28496 | for_iteration | check_breadth | next-0=resource_campaign::tests_planning::breadth_copies_must_match_the_backup_and_the_concurrent_reopen_size |
| E | xtask::xtask | xtask/src/resource_campaign.rs:203:5–203:8 | 6930..6933 | for_iteration | observe_with | next-0=resource_campaign::tests_planning::existing_observation_report_is_rejected_before_dispatch |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:150:9–150:12 | 5006..5009 | for_iteration | merge | calls-0-1-2=crdt::deterministic_crdt_inputs_replay |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:357:9–357:12 | 13295..13298 | for_iteration | reconcile | calls-0-2=review::tests::catalog_review_keeps_zero_record_targets_and_pins_every_cargo_input |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:385:9–385:12 | 14360..14363 | for_iteration | reconcile | prefix-1=review::tests::catalog_review_rejects_target_omissions_unknown_scopes_and_zero_count_changes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:215:13–215:16 | 6342..6345 | for_iteration | verify_values | calls-0-1-2=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | xtask::xtask | xtask/src/benchmark.rs:112:5–112:8 | 3864..3867 | for_iteration | workload | calls-0-1-2-5=benchmark::tests::workload_requires_each_case_and_the_final_history_size_in_both_modes |
| E | xtask::xtask | xtask/src/compatibility.rs:94:5–94:8 | 3001..3004 | for_iteration | overlay | prefix-0=compatibility::tests_workloads::archived_storage_runs_publish_each_writer_after_both_readers_preserve_bytes |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:65:5–65:8 | 2028..2031 | for_iteration | artifacts | prefix-0=coordinator_recovery::tests_workloads::replay_moves_both_products_out_of_each_build_and_refuses_incomplete_schedules |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:125:5–125:8 | 4971..4974 | for_iteration | receipt | calls-0-2=coverage_verify::tooling::tests::pinned_tooling_reports_bind_all_parents_and_recompute_file_totals |
| E | xtask::xtask | xtask/src/helper_controls.rs:456:5–456:8 | 15400..15403 | for_iteration | run | prefix-0=helper_controls::tests_workloads::helper_campaign_records_both_profiles_and_only_approved_skips |
| E | xtask::xtask | xtask/src/helper_controls.rs:109:5–109:8 | 3280..3283 | for_iteration | integration_registry | prefix-0=helper_controls::tests_workloads::helper_campaign_records_both_profiles_and_only_approved_skips |
| E | xtask::xtask | xtask/src/helper_controls.rs:153:5–153:8 | 4647..4650 | for_iteration | discover | prefix-0=helper_controls::tests_workloads::helper_campaign_records_both_profiles_and_only_approved_skips |
| E | xtask::xtask | xtask/src/helper_controls.rs:201:5–201:8 | 6323..6326 | for_iteration | test_list | prefix-0=helper_controls::tests_workloads::helper_campaign_records_both_profiles_and_only_approved_skips |
| E | xtask::xtask | xtask/src/incident_recovery.rs:557:17–557:20 | 20073..20076 | for_iteration | handoff | prefix-0=incident_recovery::tests_workloads::handoff_replays_both_journals_and_preserves_the_stale_precondition |
| E | xtask::xtask | xtask/src/incident_recovery.rs:621:9–621:12 | 22655..22658 | for_iteration | handoff | prefix-0=incident_recovery::tests_workloads::handoff_replays_both_journals_and_preserves_the_stale_precondition |
| E | xtask::xtask | xtask/src/maintenance_space.rs:637:9–637:12 | 22488..22491 | for_iteration | partial_path | prefix-0=maintenance_space::native::tests_workloads::cleanup_checks_publication_while_ballast_stays_present |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:83:9–83:12 | 3187..3190 | for_iteration | check | calls-0-2=mutations::receipt::tests::recheck_requires_matching_command_streams_and_exact_exit_reason |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:433:13–433:16 | 15274..15277 | for_iteration | receipt | calls-0-1-2=mutations::windows_receipt::tests_artifacts::publication_rechecks_patches_streams_and_binary_digests_across_profiles |
| E | xtask::xtask | xtask/src/package.rs:297:5–297:8 | 10429..10432 | for_iteration | qualify | prefix-0=package::tests_artifacts::offline_export_mismatch_preserves_inputs_and_rejects_candidate |
| E | xtask::xtask | xtask/src/r1_plan.rs:99:5–99:8 | 2827..2830 | for_iteration | affected | calls-0-1-2-3=r1_plan::tests::selection_tracks_case_content_source_and_oracles |
| E | xtask::xtask | xtask/src/resource_probe.rs:292:5–292:8 | 9783..9786 | for_iteration | validate_reference | calls-0-3=resource_probe::tests::clean_reference_requires_exact_source_and_every_successful_profile |
| E | xtask::xtask | xtask/src/serialization_scale.rs:331:9–331:12 | 11400..11403 | for_iteration | workload | prefix-0=serialization_scale::tests_workloads::paired_driver_replays_all_six_shapes_from_an_archived_revision |
| E | xtask::xtask | xtask/src/serialization_scale.rs:89:5–89:8 | 2368..2371 | for_iteration | phases | prefix-0=serialization_scale::tests_workloads::paired_driver_replays_all_six_shapes_from_an_archived_revision |
| E | xtask::xtask | xtask/src/serialization_scale.rs:127:5–127:8 | 3522..3525 | for_iteration | validate_events | calls-0-1-2-3-4=serialization_scale::tests::breadth_rejects_early_limit_skipped_maintenance_and_wrong_result_types |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:118:9–118:12 | 3868..3871 | for_iteration | prepare | prefix-0=snapshot_upgrade::linux::tests_local::preparation_tracks_both_copied_executables_and_the_archived_lock |
| E | xtask::xtask | xtask/src/source_inventory.rs:64:5–64:8 | 1785..1788 | for_iteration | walk | calls-1-4=source_inventory::tests_local::source_and_seed_snapshots_hash_different_scopes |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:339:13–339:16 | 12220..12223 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/study_upgrade.rs:309:9–309:12 | 11069..11072 | for_iteration | worker | prefix-0=study_upgrade::tests_local::native_upgrade_binds_the_copied_report_to_both_archives_and_detects_a_changed_binary |
| E | xtask::xtask | xtask/src/study_upgrade.rs:533:9–533:12 | 19122..19125 | for_iteration | run | prefix-0=study_upgrade::tests_local::native_upgrade_binds_the_copied_report_to_both_archives_and_detects_a_changed_binary |
| E | xtask::xtask | xtask/src/study_upgrade.rs:135:5–135:8 | 4490..4493 | for_iteration | source_locks | calls-0-2=study_upgrade::tests_workloads::generated_scenario_and_source_locks_detect_drift_before_execution |
| E | xtask::xtask | xtask/src/study_upgrade.rs:242:9–242:12 | 8160..8163 | for_iteration | worker | prefix-0=study_upgrade::tests_local::native_upgrade_binds_the_copied_report_to_both_archives_and_detects_a_changed_binary |
| E | xtask::xtask | xtask/src/toolchain.rs:58:5–58:8 | 1821..1824 | for_iteration | configuration | calls-0-2-3=toolchain::tests_artifacts::overrides_require_utf8_and_distinct_config_precedence |
| E | xtask::xtask | xtask/src/windows_trace.rs:28:5–28:8 | 695..698 | for_iteration | relative_name | calls-0-5=windows_trace::tests::windows_path_escapes_devices_and_aliases_reject |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:318:5–318:8 | 12306..12309 | for_iteration | discover | prefix-0=discovery::tests_local::duplicate_target_names_require_workspace_and_kind_and_stable_sorting |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:132:5–132:8 | 4546..4549 | for_iteration | lock_pins | prefix-0=discovery::tests_local::duplicate_target_names_require_workspace_and_kind_and_stable_sorting |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:166:9–166:12 | 5831..5834 | for_iteration | discover | prefix-0=discovery::tests_local::duplicate_target_names_require_workspace_and_kind_and_stable_sorting |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:195:5–195:8 | 7033..7036 | for_iteration | discover | prefix-0=discovery::tests_local::duplicate_target_names_require_workspace_and_kind_and_stable_sorting |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:452:13–452:16 | 15427..15430 | for_iteration | visit_item_mod | prefix-0=cli::scanner_keeps_module_context_and_excludes_test_only_syntax |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:703:9–703:12 | 26867..26870 | for_iteration | main | prefix-0=cli::review_writes_both_scopes_and_relocation_does_not_copy_controls |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:41:5–41:8 | 1642..1645 | for_iteration | propose | calls-0-1-2=relocate::tests_local::malformed_baselines_and_ambiguous_candidates_cannot_propose_moves |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/relocate.rs:51:5–51:8 | 2040..2043 | for_iteration | propose | prefix-0=relocate::tests_local::two_offsets_require_matching_production_context_and_exact_start |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:775:5–775:8 | 32336..32339 | for_iteration | coordinator_source_pins | calls-0-2-4=review::tests_local::coordinator_oracle_needs_all_and_only_current_mutation_sources |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:795:5–795:8 | 33195..33198 | for_iteration | markdown | prefix-0=review::tests_local::legacy_markdown_preserves_independent_scope_counts_without_cargo_table |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:811:5–811:8 | 33963..33966 | for_iteration | markdown | prefix-0=review::tests_local::legacy_markdown_preserves_independent_scope_counts_without_cargo_table |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:101:5–101:8 | 3411..3414 | for_iteration | digest | prefix-1=tests_local::digest_hashes_every_byte_in_current_then_retained_key_order |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:103:9–103:12 | 3495..3498 | for_iteration | digest | prefix-1=tests_local::digest_hashes_every_byte_in_current_then_retained_key_order |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:114:13–114:16 | 3891..3894 | for_iteration | digest | prefix-0=tests_local::digest_hashes_every_byte_in_current_then_retained_key_order |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:27:5–27:8 | 883..886 | for_iteration | nested | prefix-0=tests_local::nested_root_is_the_same_with_or_without_catalog_enumeration |
| E | xtask::xtask | xtask/src/faults.rs:894:9–894:12 | 30830..30833 | for_iteration | exercise_package | prefix-0=faults::tests_workloads::delivered_worker_records_six_modes_and_separate_full_reopen |
| E | xtask::xtask | xtask/src/faults.rs:972:9–972:12 | 33620..33623 | for_iteration | exercise_package | prefix-0=faults::tests_workloads::delivered_worker_records_six_modes_and_separate_full_reopen |
| E | xtask::xtask | xtask/src/faults.rs:978:9–978:12 | 33900..33903 | for_iteration | exercise_package | prefix-0=faults::tests_workloads::delivered_worker_records_six_modes_and_separate_full_reopen |
| E | xtask::xtask | xtask/src/msrv.rs:65:5–65:8 | 1943..1946 | for_iteration | committed_locks | prefix-0=msrv::tests_local::changed_checkout_after_release_rejects_a_valid_trace |
| E | xtask::xtask | xtask/src/msrv.rs:125:5–125:8 | 4362..4365 | for_iteration | run_checks | prefix-0=msrv::tests_local::minimum_uses_both_profiles_and_binds_the_last_lock_check |
| E | xtask::xtask | xtask/src/notices.rs:32:5–32:8 | 1058..1061 | for_iteration | resolve | prefix-0=notices::tests_local::unresolved_suffix_stays_below_the_canonical_ancestor |
| E | xtask::xtask | xtask/src/package.rs:375:5–375:8 | 14042..14045 | for_iteration | qualify | prefix-0=package::tests_local::package_rechecks_bytes_revision_and_build_configuration |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:83:9–83:12 | 2359..2362 | for_iteration | from_build | prefix-0=snapshot_upgrade::tests_artifacts::cargo_inputs_keep_both_library_paths_and_both_search_directories |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:89:13–89:16 | 2635..2638 | for_iteration | from_build | prefix-1=snapshot_upgrade::tests_artifacts::cargo_inputs_keep_both_library_paths_and_both_search_directories |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:104:9–104:12 | 3330..3333 | for_iteration | from_build | next-0=snapshot_upgrade::tests_artifacts::cargo_inputs_keep_both_library_paths_and_both_search_directories |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:115:9–115:12 | 3623..3626 | for_iteration | flags | prefix-0=snapshot_upgrade::tests_artifacts::cargo_inputs_keep_both_library_paths_and_both_search_directories |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:120:9–120:12 | 3836..3839 | for_iteration | flags | prefix-0=snapshot_upgrade::tests_artifacts::cargo_inputs_keep_both_library_paths_and_both_search_directories |
| E | xtask::xtask | xtask/src/mutations_windows.rs:469:17–469:20 | 17395..17398 | for_iteration | run | prefix-0=mutations::windows::tests_local::offline_windows_replays_original_and_mutated_bytes_in_each_selected_profile |
| E | xtask::xtask | xtask/src/mutations_windows.rs:471:21–471:24 | 17519..17522 | for_iteration | run | calls-0-1-2=mutations::windows::tests_local::offline_windows_rejects_drift_false_detections_and_incomplete_cleanup |
| E | xtask::xtask | xtask/src/quota_guest.rs:209:13–209:16 | 7054..7057 | for_iteration | run | prefix-0=quota_guest::tests_local::offline_inode_denials_and_release_are_distinct |
| E | xtask::xtask | xtask/src/supervise.rs:605:9–605:12 | 19903..19906 | for_iteration | table | prefix-6=supervise::unix::tests_local::parse_observer_rows_and_sample_group |
| E | xtask::xtask | xtask/src/supervise.rs:674:9–674:12 | 22710..22713 | for_iteration | group_rss | prefix-13=supervise::unix::tests_local::parse_observer_rows_and_sample_group |
| E | xtask::xtask | xtask/src/supervise.rs:914:13–914:16 | 32656..32659 | for_iteration | retire | prefix-0=supervise::unix::tests_local::retire_attests_identity_before_signalling_survivors |
| E | xtask::xtask | xtask/src/windows_faults.rs:352:13–352:16 | 12732..12735 | for_iteration | run | prefix-0=windows_trace::tests_artifacts::offline_injection_requires_distinct_recovery_and_disabled_control |
| E | weekend-db-fuzz::weekend_db_fuzz | apps/write-coordinator/src/native/sequenced.rs:107:5–107:8 | 3385..3388 | for_iteration | hex | prefix-0=coordinator::protocol::sequenced::tests::malformed_receipts_fail_closed_for_lookup_and_retry |
| E | weekend-db-fuzz::weekend_db_fuzz | apps/write-coordinator/src/native/sequenced.rs:126:5–126:8 | 3907..3910 | for_iteration | unhex | prefix-0=coordinator::protocol::sequenced::tests::malformed_receipts_fail_closed_for_lookup_and_retry |
| E | weekend-db::recovery_scale | examples/recovery_scale.rs:22:9–22:12 | 812..815 | for_iteration | main | prefix-1=tests_local::scaling_reopens_each_shape |
| E | weekend-replicate::live_month | apps/weekend-replicate/examples/live_month/native.rs:56:5–56:8 | 2035..2038 | for_iteration | put_day | prefix-0=native::tests_local::retained_days_reopen_after_lost_reply_and_final_catch_up |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:169:5–169:8 | 5049..5052 | for_iteration | verify | prefix-0=tests_local::compound_oracle_covers_each_retained_root_and_changed_writer |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:182:5–182:8 | 5631..5634 | for_iteration | verify | prefix-0=tests_local::compound_oracle_covers_each_retained_root_and_changed_writer |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:195:5–195:8 | 6083..6086 | for_iteration | verify | prefix-0=tests_local::compound_oracle_covers_each_retained_root_and_changed_writer |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:206:9–206:12 | 6536..6539 | for_iteration | verify | prefix-0=tests_local::compound_oracle_covers_each_retained_root_and_changed_writer |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/resilience.rs:265:5–265:8 | 9757..9760 | for_iteration | native_failures | prefix-0=resilience::offline::tests_local::namespace_replies_preserve_original_or_orphan_and_retry_every_phase |
| E | weekend-serialization-scale::weekend-serialization-scale | tools/serialization-scale/src/main.rs:80:9–80:12 | 2876..2879 | for_iteration | main | prefix-0=tests_local::current_and_every_retained_value_survive_all_copies |
| E | weekend-serialization-scale::weekend-serialization-scale | tools/serialization-scale/src/main.rs:21:5–21:8 | 672..675 | for_iteration | root | prefix-0=tests_local::current_and_every_retained_value_survive_all_copies |
| E | xtask::xtask | xtask/src/apfs_exhaustion.rs:81:9–81:12 | 3181..3184 | for_iteration | run | prefix-0=faults::apfs_exhaustion::tests_local::offline_archive_captures_the_retry_after_releasing_ballast |
| E | xtask::xtask | xtask/src/artifact_trace.rs:660:9–660:12 | 23679..23682 | for_iteration | worker | prefix-0=artifact_trace::tests_artifacts::offline_detached_worker_binds_both_filesystems_and_rechecks_seed |
| E | xtask::xtask | xtask/src/artifact_trace.rs:672:9–672:12 | 24192..24195 | for_iteration | worker | prefix-0=artifact_trace::tests_artifacts::offline_detached_worker_binds_both_filesystems_and_rechecks_seed |
| E | xtask::xtask | xtask/src/monthly_workload.rs:290:17–290:20 | 10036..10039 | for_iteration | run | prefix-0=monthly_workload::offline_calendar::tests_local::replay_calendar_checks_every_daily_pair_and_receipt_resume |
| E | xtask::xtask | xtask/src/monthly_workload.rs:295:9–295:12 | 10219..10222 | for_iteration | run | prefix-0=monthly_workload::offline_calendar::tests_local::replay_calendar_checks_every_daily_pair_and_receipt_resume |
| E | xtask::xtask | xtask/src/monthly_workload.rs:273:9–273:12 | 9131..9134 | for_iteration | run | prefix-0=monthly_workload::offline_calendar::tests_local::replay_calendar_checks_every_daily_pair_and_receipt_resume |
| E | xtask::xtask | xtask/src/monthly_workload.rs:274:13–274:16 | 9165..9168 | for_iteration | run | prefix-0=monthly_workload::offline_calendar::tests_local::replay_calendar_checks_every_daily_pair_and_receipt_resume |
| E | xtask::xtask | xtask/src/monthly_workload.rs:284:13–284:16 | 9826..9829 | for_iteration | run | prefix-0=monthly_workload::offline_calendar::tests_local::replay_calendar_checks_every_daily_pair_and_receipt_resume |
| E | xtask::xtask | xtask/src/monthly_workload.rs:285:17–285:20 | 9872..9875 | for_iteration | run | prefix-0=monthly_workload::offline_calendar::tests_local::replay_calendar_checks_every_daily_pair_and_receipt_resume |
| E | xtask::xtask | xtask/src/monthly_workload.rs:289:13–289:16 | 9999..10002 | for_iteration | run | prefix-0=monthly_workload::offline_calendar::tests_local::replay_calendar_checks_every_daily_pair_and_receipt_resume |
| E | xtask::xtask | xtask/src/resource_campaign.rs:425:13–425:16 | 15557..15560 | for_iteration | worker | prefix-0=resource_campaign::reply::tests_local::offline_cycle_dispatch_requires_complete_rows_in_both_rss_modes |
| E | xtask::xtask | xtask/src/snapshot_month.rs:348:13–348:16 | 12279..12282 | for_iteration | run | prefix-0=snapshot_month::tests_workloads::offline_month_checks_reopened_receipt_and_exact_selected_image |
| E | xtask::xtask | xtask/src/snapshot_month.rs:51:5–51:8 | 1736..1739 | for_iteration | observations | prefix-0=snapshot_month::tests_workloads::offline_month_checks_reopened_receipt_and_exact_selected_image |
| E | xtask::xtask | xtask/src/study_soak.rs:416:13–416:16 | 12983..12986 | for_iteration | workload | prefix-0=study_soak::tests_artifacts::offline_restart_keeps_acknowledged_revisions_and_the_full_lesson_set |
| E | xtask::xtask | xtask/src/study_soak.rs:441:13–441:16 | 14076..14079 | for_iteration | workload | prefix-0=study_soak::tests_artifacts::offline_restart_keeps_acknowledged_revisions_and_the_full_lesson_set |
| E | xtask::xtask | xtask/src/study_soak.rs:455:13–455:16 | 14577..14580 | for_iteration | workload | prefix-0=study_soak::tests_artifacts::offline_restart_keeps_acknowledged_revisions_and_the_full_lesson_set |
| E | xtask::xtask | xtask/src/toolchain.rs:500:5–500:8 | 17181..17184 | for_iteration | windows_consumers | prefix-0=toolchain::tests_artifacts::offline_windows_consumers_stage_each_build_then_execute_in_order |
| E | xtask::xtask | xtask/src/windows_compatibility.rs:180:9–180:12 | 5807..5810 | for_iteration | restrict_directories | prefix-2=windows_compatibility::tests_artifacts::offline_private_campaign_restricts_each_directory_and_rejects_drift |
| E | xtask::xtask | xtask/src/windows_quota.rs:259:9–259:12 | 8509..8512 | for_iteration | run | prefix-0=windows_quota::tests_artifacts::offline_quota_reopens_then_raises_bound_before_retry |
| E | incident-recovery-consumer::incident-recovery-consumer | tools/incident-recovery/src/main.rs:22:5–22:8 | 739..742 | for_iteration | receipt | prefix-0=tests_local::server_and_journals_at_checkpoint_and_after_handoff |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:358:5–358:8 | 13687..13690 | for_iteration | discover | prefix-0=discovery::tests_local::metadata_keeps_sorted_targets_from_every_member_and_omits_nonmembers |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:235:9–235:12 | 8546..8549 | for_iteration | discover | prefix-0=discovery::tests_local::metadata_keeps_sorted_targets_from_every_member_and_omits_nonmembers |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:566:5–566:8 | 20017..20020 | for_iteration | markdown | prefix-0=tests_local::markdown_counts_all_kinds_and_each_target_independently |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:572:9–572:12 | 20703..20706 | for_iteration | markdown | prefix-0=tests_local::markdown_counts_all_kinds_and_each_target_independently |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/main.rs:249:9–249:12 | 7951..7954 | for_iteration | enter | prefix-1=tests_local::cfg_and_derive_attributes_do_not_leak_into_the_next_expression |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:410:9–410:12 | 15284..15287 | for_iteration | reconcile | calls-0-1-2=review::tests_local::missing_or_duplicate_target_and_group_inputs_are_rejected |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:433:5–433:8 | 16099..16102 | for_iteration | reconcile | calls-0-1-3=review::tests_local::missing_or_duplicate_target_and_group_inputs_are_rejected |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:455:13–455:16 | 16990..16993 | for_iteration | reconcile | calls-0-1-2-3=review::tests_local::missing_or_duplicate_target_and_group_inputs_are_rejected |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:471:5–471:8 | 17504..17507 | for_iteration | reconcile | prefix-0=review::tests_local::root_workspace_preserves_both_source_histories_and_named_controls |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:484:9–484:12 | 17969..17972 | for_iteration | reconcile | prefix-0=review::tests_local::root_workspace_preserves_both_source_histories_and_named_controls |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:540:5–540:8 | 20444..20447 | for_iteration | reconcile | next-2=review::tests_local::every_group_reference_and_boundary_record_needs_its_own_pin |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:541:9–541:12 | 20500..20503 | for_iteration | reconcile | calls-5-7=review::tests_local::every_group_reference_and_boundary_record_needs_its_own_pin |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:701:9–701:12 | 27410..27413 | for_iteration | reconcile | prefix-0=review::tests_local::root_workspace_preserves_both_source_histories_and_named_controls |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:189:5–189:8 | 6548..6551 | for_iteration | nested_case | prefix-0=tests_local::nested_pressure_rejects_the_draft_and_compacts_the_other_copy |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:280:5–280:8 | 9432..9435 | for_iteration | nested_case | prefix-0=tests_local::nested_pressure_rejects_the_draft_and_compacts_the_other_copy |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:355:5–355:8 | 12210..12213 | for_iteration | sqlite_run | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/workload.rs:64:9–64:12 | 2173..2176 | for_iteration | expected | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/workload.rs:75:13–75:16 | 2655..2658 | for_iteration | expected | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/workload.rs:79:9–79:12 | 2793..2796 | for_iteration | expected | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/workload.rs:81:13–81:16 | 2929..2932 | for_iteration | expected | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:41:5–41:8 | 1375..1378 | for_iteration | feed | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:65:5–65:8 | 2160..2163 | for_iteration | verify_snapshot | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:92:5–92:8 | 2911..2914 | for_iteration | verify | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:164:5–164:8 | 5747..5750 | for_iteration | main | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:174:9–174:12 | 6168..6171 | for_iteration | main | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:198:5–198:8 | 7084..7087 | for_iteration | main | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | xtask::xtask | xtask/src/artifact_trace.rs:525:5–525:8 | 18249..18252 | for_iteration | docker | prefix-0=artifact_trace::tests_artifacts::detached_copyback_rechecks_the_seed_and_retires_both_private_names |
| E | xtask::xtask | xtask/src/check.rs:80:5–80:8 | 2135..2138 | for_iteration | profile | prefix-0=check::tests_artifacts::both_profiles_run_all_examples_and_retire_distinct_scratch_paths |
| E | xtask::xtask | xtask/src/check.rs:98:5–98:8 | 2856..2859 | for_iteration | profile | prefix-0=check::tests::baseline_python_command_plans_are_preserved |
| E | xtask::xtask | xtask/src/check.rs:122:13–122:16 | 3675..3678 | for_iteration | profile | prefix-0=check::tests::baseline_python_command_plans_are_preserved |
| E | xtask::xtask | xtask/src/check.rs:133:9–133:12 | 4152..4155 | for_iteration | profile | prefix-0=check::tests::baseline_python_command_plans_are_preserved |
| E | xtask::xtask | xtask/src/check.rs:13:5–13:8 | 442..445 | for_iteration | relative | prefix-0=check::tests_artifacts::relative_paths_preserve_every_parent_and_destination_component |
| E | xtask::xtask | xtask/src/check.rs:16:5–16:8 | 506..509 | for_iteration | relative | prefix-0=check::tests_artifacts::relative_paths_preserve_every_parent_and_destination_component |
| E | xtask::xtask | xtask/src/check.rs:186:5–186:8 | 5917..5920 | for_iteration | run | prefix-0=check::tests_artifacts::both_profiles_run_all_examples_and_retire_distinct_scratch_paths |
| E | xtask::xtask | xtask/src/check.rs:188:9–188:12 | 6030..6033 | for_iteration | run | prefix-0=check::tests_artifacts::both_profiles_run_all_examples_and_retire_distinct_scratch_paths |
| E | xtask::xtask | xtask/src/coverage.rs:34:5–34:8 | 1254..1257 | for_iteration | append_exclusion | prefix-0=coverage::tests_artifacts::library_scope_excludes_workspace_apps_and_binds_real_and_logical_registry_paths |
| E | xtask::xtask | xtask/src/coverage.rs:435:9–435:12 | 15333..15336 | for_iteration | run | prefix-0=coverage::tests_artifacts::reports_bind_default_paths_and_every_extra_object |
| E | xtask::xtask | xtask/src/coverage.rs:462:9–462:12 | 16560..16563 | for_iteration | run | prefix-0=coverage::tests_artifacts::reports_bind_default_paths_and_every_extra_object |
| E | xtask::xtask | xtask/src/coverage_executables.rs:468:9–468:12 | 16969..16972 | for_iteration | run | prefix-0=coverage_executables::tests_artifacts::all_eligible_objects_receive_separate_reports_and_preserve_loader_search_order |
| E | xtask::xtask | xtask/src/coverage_executables.rs:500:9–500:12 | 18147..18150 | for_iteration | run | prefix-0=coverage_executables::tests_artifacts::all_eligible_objects_receive_separate_reports_and_preserve_loader_search_order |
| E | xtask::xtask | xtask/src/coverage_verify.rs:366:5–366:8 | 12609..12612 | for_iteration | profiles | prefix-0=coverage_verify::tests_artifacts::replay_preserves_raw_profile_order_and_rejects_overflowing_counts |
| E | xtask::xtask | xtask/src/coverage_verify.rs:373:5–373:8 | 12813..12816 | for_iteration | profiles | prefix-0=coverage_verify::tests_artifacts::replay_preserves_raw_profile_order_and_rejects_overflowing_counts |
| E | xtask::xtask | xtask/src/coverage_verify.rs:407:5–407:8 | 14021..14024 | for_iteration | checkout_key | prefix-0=coverage_verify::tests_artifacts::child_and_tooling_reports_keep_separate_mappings |
| E | xtask::xtask | xtask/src/coverage_verify.rs:563:13–563:16 | 19997..20000 | for_iteration | object | next-0=coverage_verify::tests_artifacts::parent_replay_rechecks_the_execution_profile_and_source |
| E | xtask::xtask | xtask/src/coverage_verify.rs:565:17–565:20 | 20148..20151 | for_iteration | object | calls-0-1-2-3=coverage_verify::tests_artifacts::parent_replay_rechecks_the_execution_profile_and_source |
| E | xtask::xtask | xtask/src/coverage_verify.rs:590:17–590:20 | 21320..21323 | for_iteration | object | prefix-0=coverage_verify::tests_artifacts::parent_replay_rechecks_the_execution_profile_and_source |
| E | xtask::xtask | xtask/src/coverage_verify.rs:233:5–233:8 | 7772..7775 | for_iteration | inventory | prefix-0=coverage_verify::tests_artifacts::archived_test_selection_preserves_every_object_but_executes_only_matching_harnesses |
| E | xtask::xtask | xtask/src/coverage_verify.rs:250:9–250:12 | 8440..8443 | for_iteration | inventory | prefix-1=coverage_verify::tests_artifacts::archived_test_selection_preserves_every_object_but_executes_only_matching_harnesses |
| E | xtask::xtask | xtask/src/coverage_verify.rs:267:5–267:8 | 8965..8968 | for_iteration | inventory | prefix-0=coverage_verify::tests_artifacts::archived_test_selection_preserves_every_object_but_executes_only_matching_harnesses |
| E | xtask::xtask | xtask/src/coverage_verify.rs:292:5–292:8 | 9958..9961 | for_iteration | inventory | prefix-0=coverage_verify::tests_artifacts::archived_test_selection_preserves_every_object_but_executes_only_matching_harnesses |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:39:5–39:8 | 1224..1227 | for_iteration | launches | prefix-0=coverage_verify::tests_artifacts::child_and_tooling_reports_keep_separate_mappings |
| E | xtask::xtask | xtask/src/coverage_verify/macros.rs:135:5–135:8 | 3924..3927 | for_iteration | collect | prefix-0=coverage_verify::macros::tests_artifacts::collection_records_all_inputs_but_rejects_the_first_missing_diagnostic |
| E | xtask::xtask | xtask/src/incident_recovery.rs:529:9–529:12 | 18916..18919 | for_iteration | handoff | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/incident_recovery.rs:996:5–996:8 | 37253..37256 | for_iteration | run | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/maintenance_space.rs:600:13–600:16 | 21215..21218 | for_iteration | headroom | prefix-0=maintenance_space::native::tests_local::copy_reserve_is_fully_written_before_fill_and_released_afterwards |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:33:5–33:8 | 1265..1268 | for_iteration | source | prefix-0=r1_plan::qualify::worker::tests_planning::isolated_worker_completes_the_next_attempt_and_audits_without_rerunning |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:307:9–307:12 | 10158..10161 | for_iteration | new | prefix-0=mutations::windows_receipt::tests_artifacts::publication_rechecks_patches_streams_and_binary_digests_across_profiles |
| E | xtask::xtask | xtask/src/probe.rs:338:9–338:12 | 11005..11008 | for_iteration | run | prefix-0=probe::tests_artifacts::archive_bound_matrix_checks_every_odin_and_wgpu_outcome |
| E | xtask::xtask | xtask/src/probe.rs:370:13–370:16 | 12338..12341 | for_iteration | run | prefix-0=probe::tests_artifacts::archive_bound_matrix_checks_every_odin_and_wgpu_outcome |
| E | xtask::xtask | xtask/src/probe.rs:385:13–385:16 | 13062..13065 | for_iteration | run | prefix-0=probe::tests_artifacts::archive_bound_matrix_checks_every_odin_and_wgpu_outcome |
| E | xtask::xtask | xtask/src/probe.rs:420:9–420:12 | 14394..14397 | for_iteration | run | prefix-0=probe::tests_artifacts::archive_bound_matrix_checks_every_odin_and_wgpu_outcome |
| E | xtask::xtask | xtask/src/probe.rs:498:13–498:16 | 16955..16958 | for_iteration | run | prefix-0=probe::tests_artifacts::archive_bound_matrix_checks_every_odin_and_wgpu_outcome |
| E | xtask::xtask | xtask/src/probe.rs:161:5–161:8 | 4843..4846 | for_iteration | consumers | prefix-0=probe::tests_artifacts::static_rust_consumers_bind_exact_native_libraries_in_both_languages |
| E | xtask::xtask | xtask/src/probe.rs:282:9–282:12 | 8868..8871 | for_iteration | run | prefix-0=probe::tests_artifacts::archive_bound_matrix_checks_every_odin_and_wgpu_outcome |
| E | xtask::xtask | xtask/src/quota_guest.rs:310:13–310:16 | 11511..11514 | for_iteration | run | prefix-0=quota_guest::tests_local::offline_seed_installation_binds_both_names_sizes_and_contents |
| E | xtask::xtask | xtask/src/quota_host.rs:1175:9–1175:12 | 40912..40915 | for_iteration | finish | prefix-0=quota_host::tests_local::offline_mapped_cleanup_directory_failure_preserves_the_original_inode |
| E | xtask::xtask | xtask/src/resource_campaign.rs:447:13–447:16 | 16468..16471 | for_iteration | worker | prefix-0=resource_campaign::reply::tests_local::offline_cycle_copy_binds_complete_transcript_and_rejects_stale_outputs |
| E | xtask::xtask | xtask/src/resource_campaign.rs:1048:5–1048:8 | 39023..39026 | for_iteration | check_compound_runs | next-0=resource_campaign::reply::tests_local::offline_cycle_copy_binds_complete_transcript_and_rejects_stale_outputs |
| E | xtask::xtask | xtask/src/serialization_scale.rs:607:9–607:12 | 20973..20976 | for_iteration | run | prefix-0=serialization_scale::tests_workloads::offline_archived_history_requires_exact_copyback_and_volume_retirement |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:264:9–264:12 | 8682..8685 | for_iteration | prepare_credentials | prefix-0=snapshot_upgrade::tests_local::offline_finite_follower_requires_reopened_slots_and_stable_retry |
| E | xtask::xtask | xtask/src/soak.rs:506:9–506:12 | 17920..17923 | for_iteration | run | prefix-0=soak::tests_local::offline_archived_driver_requires_matching_pinned_nested_history |
| E | xtask::xtask | xtask/src/soak.rs:184:9–184:12 | 6524..6527 | for_iteration | summary | prefix-0=soak::tests_local::offline_archived_driver_requires_matching_pinned_nested_history |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:389:13–389:16 | 14678..14681 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::offline_packed_rounds_bind_arrivals_to_all_three_images |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:392:17–392:20 | 14908..14911 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::offline_packed_rounds_bind_arrivals_to_all_three_images |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:175:5–175:8 | 5473..5476 | for_iteration | arrival_timings | prefix-0=sqlite_baseline::tests_workloads::offline_packed_rounds_bind_arrivals_to_all_three_images |
| E | xtask::xtask | xtask/src/study_upgrade.rs:97:9–97:12 | 3198..3201 | for_iteration | fixture | prefix-0=study_upgrade::tests_workloads::offline_legacy_windows_fixture_rewrites_only_unique_platform_inputs |
| E | xtask::xtask | xtask/src/supervise.rs:552:9–552:12 | 17945..17948 | for_iteration | proc_stats | prefix-0=supervise::unix::tests_local::linux_rows_account_for_disappearing_processes_and_live_group_pages |
| E | xtask::xtask | xtask/src/support.rs:375:9–375:12 | 12223..12226 | for_iteration | qualification_inventory::walk | prefix-1=support::tests_local::copied_tree_preserves_nested_contents_and_rejects_aliases_before_creation |
| E | xtask::xtask | xtask/src/support.rs:457:9–457:12 | 15323..15326 | for_iteration | copy_qualification_tree::copy | prefix-1=support::tests_local::copied_tree_preserves_nested_contents_and_rejects_aliases_before_creation |
| E | xtask::xtask | xtask/src/benchmark.rs:344:5–344:8 | 12399..12402 | for_iteration | verify | prefix-0=benchmark::tests_workloads::compact_replay_binds_both_samples_and_the_later_history |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:108:5–108:8 | 2889..2892 | for_iteration | compare_inventory | prefix-0=delivery_matrix::tests_artifacts::offline_archive_binds_candidate_tree_and_rejects_incomplete_matrix |
| E | xtask::xtask | xtask/src/mutations/preview.rs:298:5–298:8 | 10253..10256 | for_iteration | fresh_build | calls-1-2-3-5=mutations::preview::tests_planning::cargo_artifact_stream_requires_a_matching_fresh_build_and_final_status |
| E | xtask::xtask | xtask/src/mutations/preview.rs:98:9–98:12 | 3130..3133 | for_iteration | run | next-4=mutations::preview::tests_planning::list_only_preview_rechecks_draft_line_and_registry_source |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:184:5–184:8 | 6179..6182 | for_iteration | verify | prefix-0=mutations::windows_receipt::tests_artifacts::coordinator_replays_both_profiles_and_rejects_a_missing_cleanup_or_mismatched_list |
| E | xtask::xtask | xtask/src/mutations_windows.rs:447:9–447:12 | 16555..16558 | for_iteration | run | prefix-0=mutations::windows::tests_local::offline_windows_batch_checks_every_selection_and_invocation |
| E | xtask::xtask | xtask/src/quota_writeback.rs:191:5–191:8 | 5891..5894 | for_iteration | mapped_block | prefix-0=quota_host::tests_local::offline_mapped_append_preserves_revision_three_until_retry_or_witness_repair |
| E | xtask::xtask | xtask/src/r1_plan/qualify/bundle.rs:65:9–65:12 | 1789..1792 | for_iteration | check | prefix-3=r1_plan::qualify::bundle::tests_planning::delivery_requirements_follow_the_archived_plan_and_hosted_pins |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:158:5–158:8 | 5181..5184 | for_iteration | inspect | prefix-0=r1_plan::qualify::comparison::tests_planning::parent_results_preserve_shared_and_one_sided_gaps_and_reject_scope_drift |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:172:5–172:8 | 5652..5655 | for_iteration | inspect | prefix-0=r1_plan::qualify::comparison::tests_planning::parent_results_preserve_shared_and_one_sided_gaps_and_reject_scope_drift |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:259:5–259:8 | 8896..8899 | for_iteration | compare | prefix-0=r1_plan::qualify::comparison::tests_planning::parent_results_preserve_shared_and_one_sided_gaps_and_reject_scope_drift |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/model.rs:98:5–98:8 | 3581..3584 | for_iteration | expand | prefix-0=derive::tests_local::model_constants_distinguish_an_index_from_a_field_id |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/model.rs:109:9–109:12 | 4012..4015 | for_iteration | expand | prefix-0=derive::tests_local::model_constants_distinguish_an_index_from_a_field_id |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/model.rs:27:5–27:8 | 887..890 | for_iteration | expand | prefix-0=derive::tests_local::model_constants_distinguish_an_index_from_a_field_id |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/resolution.rs:48:9–48:12 | 1607..1610 | for_iteration | expand | prefix-2=derive::tests_local::resolution_keeps_field_order_and_renamed_crate |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/resolution.rs:8:5–8:8 | 325..328 | for_iteration | expand | prefix-0=derive::tests_local::resolution_keeps_field_order_and_renamed_crate |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:69:5–69:8 | 1888..1891 | for_iteration | review | prefix-0=tests_handoff::review_requires_agreement_and_copies_every_visible_entry |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:109:9–109:12 | 3333..3336 | for_iteration | stage_pair | prefix-0=tests_handoff::staging_preserves_both_absence_and_present_values |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:112:9–112:12 | 3430..3433 | for_iteration | stage_pair | prefix-0=tests_handoff::staging_preserves_both_absence_and_present_values |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/resilience.rs:428:5–428:8 | 16053..16056 | for_iteration | recovery | prefix-0=resilience::small::tests_local::replay_recovery_keeps_each_durable_head_and_its_retained_marker |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/resilience.rs:429:9–429:12 | 16082..16085 | for_iteration | recovery | prefix-0=resilience::small::tests_local::replay_recovery_keeps_each_durable_head_and_its_retained_marker |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/resilience.rs:108:9–108:12 | 3418..3421 | for_iteration | maintenance | prefix-0=resilience::small::tests_local::interrupted_compaction_checks_each_exchange_side_and_retries_exact_bytes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/resilience.rs:114:5–114:8 | 3599..3602 | for_iteration | maintenance | prefix-0=resilience::small::tests_local::interrupted_compaction_checks_each_exchange_side_and_retries_exact_bytes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/resilience.rs:115:9–115:12 | 3640..3643 | for_iteration | maintenance | prefix-0=resilience::small::tests_local::interrupted_compaction_checks_each_exchange_side_and_retries_exact_bytes |
| E | xtask::xtask | xtask/src/abi.rs:129:9–129:12 | 4488..4491 | for_iteration | smoke | next-0=abi::tests_artifacts::smoke_consumer_checks_binary_keys_leases_and_exact_library_identity |
| E | xtask::xtask | xtask/src/coverage_verify.rs:153:9–153:12 | 4969..4972 | for_iteration | commands_with_exit | calls-0-1-2-3-4-5-6=coverage_verify::tests_artifacts::archived_llvm_stages_require_both_streams_and_matching_diagnostics |
| E | xtask::xtask | xtask/src/coverage_verify.rs:164:5–164:8 | 5379..5382 | for_iteration | commands_with_exit | prefix-0=coverage_verify::tests_artifacts::archived_llvm_stages_require_both_streams_and_matching_diagnostics |
| E | xtask::xtask | xtask/src/coverage_verify.rs:176:5–176:8 | 5866..5869 | for_iteration | commands_with_exit | next-0=coverage_verify::tests_artifacts::archived_llvm_stages_require_both_streams_and_matching_diagnostics |
| E | xtask::xtask | xtask/src/mutations.rs:558:9–558:12 | 19411..19414 | for_iteration | campaign | prefix-0=mutations::tests_planning::campaign_groups_only_equal_baselines_and_cleans_the_selected_manifest |
| E | xtask::xtask | xtask/src/mutations.rs:587:9–587:12 | 20635..20638 | for_iteration | campaign | prefix-0=mutations::tests_planning::campaign_groups_only_equal_baselines_and_cleans_the_selected_manifest |
| E | xtask::xtask | xtask/src/mutations/preview.rs:224:13–224:16 | 7559..7562 | for_iteration | prepare | prefix-0=mutations::preview::tests_planning::cached_preview_refreshes_every_backdated_source |
| E | xtask::xtask | xtask/src/mutations_windows.rs:89:5–89:8 | 3521..3524 | for_iteration | verdict | next-0=mutations::windows::tests_artifacts::cargo_diagnostics_after_first_line_still_veto_the_result |
| E | xtask::xtask | xtask/src/notices.rs:221:9–221:12 | 8222..8225 | for_iteration | collect | prefix-0=notices::tests_artifacts::attribution_binds_locked_origin_workspace_and_package_notices |
| E | xtask::xtask | xtask/src/package.rs:339:5–339:8 | 12007..12010 | for_iteration | qualify | prefix-0=package::tests_artifacts::offline_artifacts_include_the_import_library_even_when_exports_fail |
| E | xtask::xtask | xtask/src/package.rs:343:5–343:8 | 12160..12163 | for_iteration | qualify | prefix-0=package::tests_artifacts::offline_artifacts_include_the_import_library_even_when_exports_fail |
| E | xtask::xtask | xtask/src/quota_append.rs:55:5–55:8 | 2360..2363 | for_iteration | verify | next-0=quota_append::tests_workloads::append_oracle_checks_the_commit_error_in_addition_to_the_write_block |
| E | xtask::xtask | xtask/src/quota_writeback.rs:588:9–588:12 | 18903..18906 | for_iteration | qualify | prefix-0=quota_host::writeback::tests_local::offline_publication_distinguishes_retry_from_witness_repair |
| E | xtask::xtask | xtask/src/r1_plan.rs:109:9–109:12 | 3212..3215 | for_iteration | affected | prefix-0=r1_plan::tests_local::second_test_selects_both_historical_controls_for_the_campaign |
| E | xtask::xtask | xtask/src/r1_plan.rs:115:13–115:16 | 3473..3476 | for_iteration | affected | prefix-0=r1_plan::tests_local::second_test_selects_both_historical_controls_for_the_campaign |
| E | xtask::xtask | xtask/src/r1_plan.rs:149:9–149:12 | 4685..4688 | for_iteration | campaign_cases | prefix-0=r1_plan::tests_local::second_test_selects_both_historical_controls_for_the_campaign |
| E | xtask::xtask | xtask/src/resource_probe.rs:319:9–319:12 | 10686..10689 | for_iteration | compare_runs | next-0=resource_probe::tests_workloads::chronological_totals_include_every_matching_line_and_each_nonterminal_phase |
| E | xtask::xtask | xtask/src/resource_probe.rs:221:5–221:8 | 7541..7544 | for_iteration | measurements | prefix-0=resource_probe::tests_workloads::chronological_totals_include_every_matching_line_and_each_nonterminal_phase |
| E | xtask::xtask | xtask/src/rust_source.rs:294:5–294:8 | 10327..10330 | for_iteration | qualify | prefix-0=rust_source::tests_artifacts::all_registry_roots_are_allowed_without_admitting_the_checkout |
| E | xtask::xtask | xtask/src/rust_source.rs:82:5–82:8 | 2957..2960 | for_iteration | validate_metadata | prefix-0=rust_source::tests_artifacts::all_registry_roots_are_allowed_without_admitting_the_checkout |
| E | xtask::xtask | xtask/src/rust_source.rs:143:5–143:8 | 4985..4988 | for_iteration | references_original | next-0=rust_source::tests_artifacts::all_registry_roots_are_allowed_without_admitting_the_checkout |
| E | xtask::xtask | xtask/src/rust_source.rs:248:5–248:8 | 8538..8541 | for_iteration | qualify | prefix-0=rust_source::tests_artifacts::all_registry_roots_are_allowed_without_admitting_the_checkout |
| E | xtask::xtask | xtask/src/rust_source.rs:274:5–274:8 | 9609..9612 | for_iteration | qualify | prefix-0=rust_source::tests_artifacts::all_registry_roots_are_allowed_without_admitting_the_checkout |
| E | xtask::xtask | xtask/src/study_soak.rs:578:9–578:12 | 19216..19219 | for_iteration | run | prefix-0=study_soak::tests_local::offline_archived_study_binds_copied_database_after_restart_and_removal |
| E | xtask::xtask | xtask/src/study_soak.rs:655:13–655:16 | 21757..21760 | for_iteration | run | prefix-0=study_soak::tests_local::offline_archived_study_binds_copied_database_after_restart_and_removal |
| E | xtask::xtask | xtask/src/supervise.rs:358:13–358:16 | 10452..10455 | for_iteration | drain | prefix-0=supervise::unix::tests_local::drain_yields_at_sixteen_reads_and_resumes_without_loss |
| E | xtask::xtask | xtask/src/supervise.rs:456:17–456:20 | 14012..14015 | for_iteration | probe | prefix-0=supervise::unix::tests_local::probe_checks_exit_between_full_turns_including_the_eof_read |
| E | xtask::xtask | xtask/src/supervise.rs:699:9–699:12 | 23998..24001 | for_iteration | journal | prefix-0=supervise::unix::tests_local::completed_journal_preserves_both_members |
| E | xtask::xtask | xtask/src/toolchain.rs:75:5–75:8 | 2419..2422 | for_iteration | configuration | prefix-0=toolchain::tests_planning::configuration_keeps_each_override_family_and_ancestor |
| E | xtask::xtask | xtask/src/toolchain.rs:176:5–176:8 | 5834..5837 | for_iteration | which | next-0=toolchain::tests_planning::path_search_skips_directories_and_nonexecutables_before_second_candidate |
| E | xtask::xtask | xtask/src/toolchain.rs:193:5–193:8 | 6433..6436 | for_iteration | windows_identity | prefix-0=toolchain::tests_planning::all_windows_identity_fields_survive_case_folding |
| E | xtask::xtask | xtask/src/windows_faults.rs:311:13–311:16 | 11314..11317 | for_iteration | run | prefix-0=windows_trace::tests_artifacts::offline_injection_requires_distinct_recovery_and_disabled_control |
| E | xtask::xtask | xtask/src/windows_trace.rs:761:5–761:8 | 25542..25545 | for_iteration | copy_package | prefix-0=windows_trace::tests_artifacts::offline_account_for_staged_sources_and_build_profiles |
| E | xtask::xtask | xtask/src/windows_trace.rs:800:9–800:12 | 27095..27098 | for_iteration | native | prefix-0=windows_trace::tests_artifacts::offline_account_for_staged_sources_and_build_profiles |
| E | xtask::xtask | xtask/src/windows_trace.rs:881:17–881:20 | 30631..30634 | for_iteration | native | prefix-0=windows_trace::tests_artifacts::offline_account_for_staged_sources_and_build_profiles |
| E | xtask::xtask | xtask/src/windows_trace.rs:923:13–923:16 | 32357..32360 | for_iteration | native | prefix-0=windows_trace::tests_artifacts::offline_account_for_staged_sources_and_build_profiles |
| E | xtask::xtask | xtask/src/windows_trace.rs:934:9–934:12 | 32702..32705 | for_iteration | native | prefix-0=windows_trace::tests_artifacts::offline_account_for_staged_sources_and_build_profiles |
| E | xtask::xtask | xtask/src/windows_trace.rs:962:13–962:16 | 34004..34007 | for_iteration | native | prefix-0=windows_trace::tests_artifacts::offline_account_for_staged_sources_and_build_profiles |
| E | xtask::xtask | xtask/src/windows_trace.rs:969:13–969:16 | 34268..34271 | for_iteration | native | prefix-0=windows_trace::tests_artifacts::offline_account_for_staged_sources_and_build_profiles |
| E | xtask::xtask | xtask/src/windows_trace.rs:183:5–183:8 | 6063..6066 | for_iteration | attestation | calls-0-2=windows_trace::tests_artifacts::attestation_distinguishes_path_aliases_from_every_other_field |
| E | monthly-workload::monthly-workload | tools/monthly_workload.rs:79:13–79:16 | 2116..2119 | for_iteration | verify | prefix-0=tests_local::calendar_roundtrip |
| E | monthly-workload::monthly-workload | tools/monthly_workload.rs:106:5–106:8 | 3234..3237 | for_iteration | verify | prefix-2=tests_local::calendar_roundtrip |
| E | monthly-workload::monthly-workload | tools/monthly_workload.rs:111:17–111:20 | 3427..3430 | for_iteration | verify | prefix-0=tests_local::calendar_roundtrip |
| E | monthly-workload::monthly-workload | tools/monthly_workload.rs:160:17–160:20 | 5212..5215 | for_iteration | main | prefix-0=tests_local::calendar_roundtrip |
| E | monthly-workload::monthly-workload | tools/monthly_workload.rs:228:29–228:32 | 8089..8092 | for_iteration | main | prefix-0=tests_local::calendar_roundtrip |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:49:5–49:8 | 1551..1554 | for_iteration | tree_adversarial_keys | prefix-0=adversarial::tests_local::map_updates_and_removals_have_distinct_key_counts |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:59:5–59:8 | 1885..1888 | for_iteration | tree_adversarial_keys | prefix-0=adversarial::tests_local::map_updates_and_removals_have_distinct_key_counts |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:109:5–109:8 | 3838..3841 | for_iteration | tree_adversarial_keys | prefix-0=adversarial::tests_local::radix_crossings_validate_every_item_and_second_snapshot |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/adversarial.rs:28:5–28:8 | 861..864 | for_iteration | check_list | prefix-0=adversarial::tests_local::map_updates_and_removals_have_distinct_key_counts |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:163:5–163:8 | 5537..5540 | for_iteration | verify | prefix-0=crdt::tests_local::every_merge_checks_two_counter_components_and_all_set_bits |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:166:5–166:8 | 5694..5697 | for_iteration | verify | prefix-0=crdt::tests_local::every_merge_checks_two_counter_components_and_all_set_bits |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:193:5–193:8 | 6710..6713 | for_iteration | crdt_schedule | prefix-0=crdt::tests_local::every_merge_checks_two_counter_components_and_all_set_bits |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:238:9–238:12 | 8656..8659 | for_iteration | crdt_schedule | prefix-0=crdt::tests_local::every_merge_checks_two_counter_components_and_all_set_bits |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:242:5–242:8 | 8741..8744 | for_iteration | crdt_schedule | prefix-0=crdt::tests_local::every_merge_checks_two_counter_components_and_all_set_bits |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:250:5–250:8 | 9081..9084 | for_iteration | crdt_schedule | prefix-0=crdt::tests_local::every_merge_checks_two_counter_components_and_all_set_bits |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:45:9–45:12 | 1124..1127 | for_iteration | check | prefix-0=history::tests_local::each_reopen_rechecks_current_and_all_retained_rows |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/history.rs:75:5–75:8 | 2024..2027 | for_iteration | program | prefix-0=history::tests_local::each_reopen_rechecks_current_and_all_retained_rows |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:30:5–30:8 | 1081..1084 | for_iteration | check_image | prefix-0=namespace::tests_local::every_replacement_checks_both_keys_and_both_versions |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:32:9–32:12 | 1210..1213 | for_iteration | check_image | prefix-0=namespace::tests_local::every_replacement_checks_both_keys_and_both_versions |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:43:5–43:8 | 1564..1567 | for_iteration | replacement_namespace | prefix-0=namespace::tests_local::every_replacement_checks_both_keys_and_both_versions |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/namespace.rs:102:9–102:12 | 4227..4230 | for_iteration | replacement_namespace | prefix-0=namespace::tests_local::every_replacement_checks_both_keys_and_both_versions |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:325:9–325:12 | 10942..10945 | for_iteration | register_causality | prefix-0=registers::tests_local::duplicate_offers_preserve_both_register_policies |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:335:5–335:8 | 11166..11169 | for_iteration | register_causality | prefix-0=registers::tests_local::delayed_offer_queue_is_bounded_and_ignores_empty_delivery |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:348:5–348:8 | 11574..11577 | for_iteration | register_causality | prefix-0=registers::tests_local::duplicate_offers_preserve_both_register_policies |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:352:5–352:8 | 11696..11699 | for_iteration | register_causality | prefix-0=registers::tests_local::delayed_offer_queue_is_bounded_and_ignores_empty_delivery |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:365:5–365:8 | 12073..12076 | for_iteration | register_causality | prefix-0=registers::tests_local::duplicate_offers_preserve_both_register_policies |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/registers.rs:263:5–263:8 | 8467..8470 | for_iteration | register_causality | prefix-0=registers::tests_local::duplicate_offers_preserve_both_register_policies |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:118:5–118:8 | 3261..3264 | for_iteration | check_snapshot | prefix-0=schedule::tests_local::independent_edits_check_both_collections_and_pinned_roots |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:167:5–167:8 | 4770..4773 | for_iteration | txn_schedule | prefix-0=schedule::tests_local::duplicate_begin_abort_and_dropped_collections_are_visible |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/schedule.rs:244:5–244:8 | 7819..7822 | for_iteration | txn_schedule | prefix-0=schedule::tests_local::independent_edits_check_both_collections_and_pinned_roots |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:36:5–36:8 | 1087..1090 | for_iteration | schema_index_migration | prefix-0=typed::tests_local::migration_and_rebuild_recheck_every_row_and_lookup |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:117:17–117:20 | 4593..4596 | for_iteration | schema_index_migration | prefix-0=typed::tests_local::migration_and_rebuild_recheck_every_row_and_lookup |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:123:17–123:20 | 4817..4820 | for_iteration | schema_index_migration | prefix-0=typed::tests_local::migration_and_rebuild_recheck_every_row_and_lookup |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/typed.rs:29:5–29:8 | 854..857 | for_iteration | schema_index_migration | prefix-0=typed::tests_local::migration_and_rebuild_recheck_every_row_and_lookup |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/values.rs:62:5–62:8 | 1938..1941 | for_iteration | value_ops | prefix-0=values::tests_local::edits_check_each_value_and_both_containers |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/values.rs:114:5–114:8 | 4216..4219 | for_iteration | value_ops | prefix-0=values::tests_local::edits_check_each_value_and_both_containers |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:297:9–297:12 | 11359..11362 | for_iteration | main | prefix-0=tests_local::stop_at_duration_before_round_cap |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:79:5–79:8 | 2420..2423 | for_iteration | verify_rows | prefix-0=tests_local::stop_at_duration_before_round_cap |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:80:9–80:12 | 2444..2447 | for_iteration | verify_rows | prefix-0=tests_local::stop_at_duration_before_round_cap |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:104:5–104:8 | 3040..3043 | for_iteration | verify | prefix-4=tests_local::stop_at_duration_before_round_cap |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:30:5–30:8 | 729..732 | for_iteration | payload | prefix-0=tests_local::counter_and_repeated_payload_have_distinct_physical_shapes |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:351:9–351:12 | 11944..11947 | for_iteration | verify_large | prefix-0=tests_local::large_report_includes_all_eight_retained_prefixes |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:365:5–365:8 | 12372..12375 | for_iteration | verify_large | prefix-0=tests_local::large_report_includes_all_eight_retained_prefixes |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:61:5–61:8 | 2167..2170 | for_iteration | verify_nested_known | prefix-0=tests_local::nested_root_is_the_same_with_or_without_catalog_enumeration |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:107:5–107:8 | 3253..3256 | for_iteration | assert_cell | prefix-0=tests_local::metadata_reuse_and_new_cells_preserve_each_retained_root |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:127:5–127:8 | 3922..3925 | for_iteration | verify | prefix-0=tests_local::metadata_reuse_and_new_cells_preserve_each_retained_root |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:132:5–132:8 | 4130..4133 | for_iteration | verify | prefix-0=tests_local::metadata_reuse_and_new_cells_preserve_each_retained_root |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:139:9–139:12 | 4448..4451 | for_iteration | verify | prefix-0=tests_local::metadata_reuse_and_new_cells_preserve_each_retained_root |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:143:5–143:8 | 4569..4572 | for_iteration | verify | prefix-0=tests_local::metadata_reuse_and_new_cells_preserve_each_retained_root |
| E | weekend-serialization-scale::cache-forks | tools/serialization-scale/examples/cache-forks.rs:146:9–146:12 | 4696..4699 | for_iteration | verify | prefix-0=tests_local::metadata_reuse_and_new_cells_preserve_each_retained_root |
| E | weekend-serialization-scale::weekend-serialization-scale | tools/serialization-scale/src/main.rs:32:5–32:8 | 1160..1163 | for_iteration | verify | prefix-1=tests_local::both_width_modes_check_every_epoch_and_copy |
| E | weekend-serialization-scale::weekend-serialization-scale | tools/serialization-scale/src/main.rs:137:5–137:8 | 5113..5116 | for_iteration | main | prefix-0=tests_local::both_width_modes_check_every_epoch_and_copy |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:309:5–309:8 | 10379..10382 | for_iteration | sqlite_run | prefix-0=tests_local::sqlite_versions_retain_untouched_keys_and_the_final_batch |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:321:13–321:16 | 10919..10922 | for_iteration | sqlite_run | prefix-0=tests_local::sqlite_versions_retain_untouched_keys_and_the_final_batch |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:47:5–47:8 | 1240..1243 | for_iteration | connect | prefix-0=tests_local::sqlite_settings_and_reopen_do_not_recreate_missing_files |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:272:5–272:8 | 9081..9084 | for_iteration | sqlite_run | prefix-0=tests_local::sqlite_versions_retain_untouched_keys_and_the_final_batch |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/sqlite.rs:294:9–294:12 | 9952..9955 | for_iteration | sqlite_run | prefix-0=tests_local::sqlite_versions_retain_untouched_keys_and_the_final_batch |
| E | weekend-sqlite-baseline::sqlite-comparator | tools/sqlite-baseline/src/workload.rs:65:13–65:16 | 2217..2220 | for_iteration | expected | prefix-0=tests_local::sqlite_versions_retain_untouched_keys_and_the_final_batch |
| E | xtask::xtask | tools/sqlite-baseline/src/workload.rs:64:9–64:12 | 2173..2176 | for_iteration | expected | prefix-0=sqlite_baseline::tests_local::retained_workload_digest_covers_final_and_inherited_values |
| E | xtask::xtask | tools/sqlite-baseline/src/workload.rs:65:13–65:16 | 2217..2220 | for_iteration | expected | prefix-0=sqlite_baseline::tests_local::retained_workload_digest_covers_final_and_inherited_values |
| E | xtask::xtask | tools/sqlite-baseline/src/workload.rs:75:13–75:16 | 2655..2658 | for_iteration | expected | prefix-0=sqlite_baseline::tests_local::retained_workload_digest_covers_final_and_inherited_values |
| E | xtask::xtask | tools/sqlite-baseline/src/workload.rs:79:9–79:12 | 2793..2796 | for_iteration | expected | prefix-0=sqlite_baseline::tests_local::retained_workload_digest_covers_final_and_inherited_values |
| E | xtask::xtask | tools/sqlite-baseline/src/workload.rs:81:13–81:16 | 2929..2932 | for_iteration | expected | prefix-0=sqlite_baseline::tests_local::retained_workload_digest_covers_final_and_inherited_values |
| E | xtask::xtask | xtask/src/incident_recovery.rs:591:17–591:20 | 21489..21492 | for_iteration | handoff | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/incident_recovery.rs:661:13–661:16 | 24207..24210 | for_iteration | handoff | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/incident_recovery.rs:715:17–715:20 | 26024..26027 | for_iteration | handoff | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/incident_recovery.rs:803:17–803:20 | 29530..29533 | for_iteration | handoff | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/incident_recovery.rs:826:9–826:12 | 30313..30316 | for_iteration | handoff | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/incident_recovery.rs:961:9–961:12 | 35983..35986 | for_iteration | run | prefix-0=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:90:5–90:8 | 2910..2913 | for_iteration | verify_streams | calls-0-2=incident_recovery::verify::tests_local::windows_streams_require_both_files_and_each_recorded_digest |
| E | xtask::xtask | xtask/src/package.rs:431:5–431:8 | 16506..16509 | for_iteration | qualify | prefix-0=package::tests_artifacts::offline_runtime_evidence_binds_each_consumer_before_source_drift_rejects |
| E | xtask::xtask | xtask/src/quota_host.rs:197:5–197:8 | 6556..6559 | for_iteration | compare_tree | next-0=quota_host::tests_local::archive_binding_attests_the_declared_object_and_the_extracted_bytes |
| E | xtask::xtask | xtask/src/r1_plan.rs:183:5–183:8 | 5746..5749 | for_iteration | run | prefix-0=r1_plan::tests_local::full_plan_writes_each_platform_list_and_both_profiles |
| E | xtask::xtask | xtask/src/resource_probe.rs:315:5–315:8 | 10563..10566 | for_iteration | compare_runs | calls-0-2=resource_probe::tests_local::comparison_ignores_only_the_terminal_report |
| E | xtask::xtask | xtask/src/resource_probe.rs:152:5–152:8 | 5214..5217 | for_iteration | cache_text | prefix-0=resource_probe::tests_local::cache_report_emits_every_counter_and_all_four_index_measurements |
| E | xtask::xtask | xtask/src/resource_probe.rs:174:5–174:8 | 5883..5886 | for_iteration | cache_text | prefix-0=resource_probe::tests_local::cache_report_emits_every_counter_and_all_four_index_measurements |
| E | xtask::xtask | xtask/src/resource_probe.rs:232:9–232:12 | 7980..7983 | for_iteration | measurements | prefix-0=resource_probe::tests_local::measurement_records_include_even_the_second_field |
| E | xtask::xtask | xtask/src/serialization_scale.rs:116:5–116:8 | 3035..3038 | for_iteration | validate_events | calls-0-2=serialization_scale::tests_workloads::serialization_observer_rejects_a_skipped_phase_and_attests_the_original_log |
| E | xtask::xtask | xtask/src/serialization_scale.rs:151:5–151:8 | 4241..4244 | for_iteration | paired | calls-0-3=serialization_scale::tests_workloads::paired_images_require_all_fields_and_both_positive_sizes |
| E | xtask::xtask | xtask/src/serialization_scale.rs:165:5–165:8 | 4536..4539 | for_iteration | paired | calls-0-4=serialization_scale::tests_workloads::paired_images_require_all_fields_and_both_positive_sizes |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:38:5–38:8 | 1545..1548 | for_iteration | coordinator_protocol | prefix-0=coordinator::tests_local::command_ids_and_revisions_survive_retries_and_rejections |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/coordinator.rs:110:5–110:8 | 4418..4421 | for_iteration | sequenced_requests | prefix-0=coordinator::tests_local::each_sequence_mode_issues_the_expected_command |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:332:5–332:8 | 11271..11274 | for_iteration | commit_crash | prefix-0=crash::tests_local::both_barriers_and_each_failed_recovery_attempt_are_checked |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:218:5–218:8 | 7079..7082 | for_iteration | interrupt_recovery | prefix-0=crash::tests_local::both_barriers_and_each_failed_recovery_attempt_are_checked |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crdt.rs:83:9–83:12 | 2442..2445 | for_iteration | crdt_frames | prefix-1=crdt::tests_local::frame_coverage_requires_an_echo_and_corresponding_peer |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/derive.rs:19:5–19:8 | 695..698 | for_iteration | derive_tokens | prefix-0=derive::sxt::valid_sources_and_bounds_determine_the_number_of_expansions |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/derive.rs:21:13–21:16 | 828..831 | for_iteration | derive_tokens | prefix-0=derive::sxt::valid_sources_and_bounds_determine_the_number_of_expansions |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/image.rs:89:9–89:12 | 2756..2759 | for_iteration | open_structured_image | prefix-0=image::tests_local::paired_edits_restore_a_checked_image_and_single_edits_do_not |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/lib.rs:63:9–63:12 | 2280..2283 | for_iteration | packed_fixture | prefix-0=tests_local::packed_images_distinguish_capacity_and_history |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/operations.rs:64:9–64:12 | 2084..2087 | for_iteration | logical_import_export | prefix-0=operations::tests_local::cancelling_edits_restore_the_canonical_stream_and_truncation_rejects_it |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/peer.rs:38:5–38:8 | 1432..1435 | for_iteration | peer_transport | prefix-0=peer::tests_local::command_kinds_preserve_every_argument_even_when_rejected |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/snapshot.rs:218:5–218:8 | 6543..6546 | for_iteration | snapshot_install_schedule | prefix-0=snapshot::tests_local::malformed_offers_and_interrupted_uploads_leave_no_retained_database |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/values.rs:57:5–57:8 | 1769..1772 | for_iteration | value_ops | prefix-0=values::tests_local::list_operations_distinguish_in_range_and_both_out_of_bounds_indices |
| E | weekend-db::recovery_scale | examples/recovery_scale.rs:49:9–49:12 | 1818..1821 | for_iteration | main | prefix-1=tests_local::scaling_reopens_each_shape |
| E | weekend-db::recovery_scale | examples/recovery_scale.rs:17:5–17:8 | 560..563 | for_iteration | main | prefix-0=tests_local::scaling_reopens_each_shape |
| E | weekend-db::storage_lifecycle | examples/storage_lifecycle.rs:23:9–23:12 | 1092..1095 | for_iteration | main::verify | prefix-0=tests_local::current_and_retained_payloads |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:463:9–463:12 | 17287..17290 | for_iteration | reconcile | calls-0-2-4-6=review::tests_local::all_operand_pins_and_secondary_references_are_independently_checked |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:528:9–528:12 | 20017..20020 | for_iteration | reconcile | calls-2-3-6=review::tests_local::all_operand_pins_and_secondary_references_are_independently_checked |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:171:5–171:8 | 5937..5940 | for_iteration | main | prefix-0=tests_local::stop_at_duration_before_round_cap |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:172:9–172:12 | 5961..5964 | for_iteration | main | prefix-0=tests_local::stop_at_duration_before_round_cap |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:174:13–174:16 | 6055..6058 | for_iteration | main | prefix-0=tests_local::stop_at_duration_before_round_cap |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:804:5–804:8 | 26464..26467 | for_iteration | faults | prefix-0=tiny_faults::tests_local::faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:174:5–174:8 | 5208..5211 | for_iteration | verify | prefix-0=tests_local::compound_oracle_covers_each_retained_root_and_changed_writer |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:184:9–184:12 | 5710..5713 | for_iteration | verify | prefix-0=tests_local::compound_oracle_covers_each_retained_root_and_changed_writer |
| E | xtask::xtask | xtask/src/artifact_trace.rs:372:5–372:8 | 12512..12515 | for_iteration | local | prefix-0=artifact_trace::tests_artifacts::offline_relocation_binds_overlaid_sources_all_consumers_and_library |
| E | xtask::xtask | xtask/src/artifact_trace.rs:779:9–779:12 | 28454..28457 | for_iteration | run | prefix-0=artifact_trace::tests_artifacts::offline_relocation_binds_overlaid_sources_all_consumers_and_library |
| E | xtask::xtask | xtask/src/artifact_trace.rs:119:5–119:8 | 4198..4201 | for_iteration | dep_files | prefix-1=artifact_trace::tests_artifacts::dependency_inventory_recurses_and_requires_each_file |
| E | xtask::xtask | xtask/src/artifact_trace.rs:163:5–163:8 | 5993..5996 | for_iteration | local | prefix-0=artifact_trace::tests_artifacts::offline_relocation_binds_overlaid_sources_all_consumers_and_library |
| E | xtask::xtask | xtask/src/coordinator_recovery/verify.rs:54:5–54:8 | 2056..2059 | for_iteration | package | next-0=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coordinator_recovery/verify.rs:118:5–118:8 | 4332..4335 | for_iteration | replay | calls-0-1-2=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coordinator_recovery/verify.rs:134:5–134:8 | 4912..4915 | for_iteration | replay | calls-0-1-3=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coordinator_recovery/verify.rs:141:9–141:12 | 5210..5213 | for_iteration | replay | calls-0-1-2-3-4=coordinator_recovery::verify::tests_workloads::both_receipts_bind_source_profiles_and_the_last_recovery_command |
| E | xtask::xtask | xtask/src/coverage_verify.rs:532:13–532:16 | 18659..18662 | for_iteration | object | prefix-0=coverage_verify::tests_artifacts::parent_replay_rechecks_the_execution_profile_and_source |
| E | xtask::xtask | xtask/src/coverage_verify.rs:708:5–708:8 | 25227..25230 | for_iteration | verify | next-0=coverage_verify::tooling::tests_artifacts::condition_replay_requires_the_branch_complete_calibration |
| E | xtask::xtask | xtask/src/coverage_verify.rs:757:5–757:8 | 26738..26741 | for_iteration | verify | prefix-0=coverage_verify::tooling::tests_artifacts::tooling_and_children_stay_outside_production_results |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:212:9–212:12 | 8296..8299 | for_iteration | children | prefix-0=coverage_verify::tooling::tests_artifacts::tooling_and_children_stay_outside_production_results |
| E | xtask::xtask | xtask/src/coverage_verify/tooling.rs:137:9–137:12 | 5524..5527 | for_iteration | receipt | prefix-0=coverage_verify::tooling::tests_artifacts::tooling_and_children_stay_outside_production_results |
| E | xtask::xtask | xtask/src/delivery.rs:124:9–124:12 | 4679..4682 | for_iteration | inventory::visit | prefix-1=delivery::tests_artifacts::inventory_and_verified_package_include_every_payload_at_every_depth |
| E | xtask::xtask | xtask/src/delivery.rs:180:5–180:8 | 6790..6793 | for_iteration | verified | prefix-0=delivery::tests_artifacts::inventory_and_verified_package_include_every_payload_at_every_depth |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:361:5–361:8 | 12149..12152 | for_iteration | verify_unix_trace | next-0=delivery_matrix::tests_artifacts::replay_rejects_inconsistent_consumer_and_case_with_matching_outer_inputs |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:401:9–401:12 | 13557..13560 | for_iteration | verify_windows_trace | calls-0-1-2-3=delivery_matrix::tests_artifacts::replay_rejects_inconsistent_consumer_and_case_with_matching_outer_inputs |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:294:5–294:8 | 10681..10684 | for_iteration | run | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:319:5–319:8 | 11581..11584 | for_iteration | run | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:112:5–112:8 | 3709..3712 | for_iteration | steps | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:140:5–140:8 | 4808..4811 | for_iteration | handoff | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:153:5–153:8 | 5405..5408 | for_iteration | handoff | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:203:5–203:8 | 7282..7285 | for_iteration | observations | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:221:5–221:8 | 8119..8122 | for_iteration | observations | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/incident_recovery/verify.rs:247:5–247:8 | 9139..9142 | for_iteration | observations | next-0=incident_recovery::verify::tests_workloads::incident_replay_binds_all_commands_and_preserved_restart_evidence |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:117:5–117:8 | 3931..3934 | for_iteration | validate | calls-0-1-2=r1_plan::qualify::tests_planning::every_selected_name_and_binding_is_validated |
| E | xtask::xtask | xtask/src/r1_plan/qualify.rs:128:5–128:8 | 4273..4276 | for_iteration | validate | next-0=r1_plan::qualify::tests_planning::every_selected_name_and_binding_is_validated |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:153:5–153:8 | 5121..5124 | for_iteration | check | prefix-0=r1_plan::qualify::dispatch::tests_planning::pages_require_every_planned_worker_and_only_bind_dispatch_jobs |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:179:5–179:8 | 6214..6217 | for_iteration | check | prefix-0=r1_plan::qualify::dispatch::tests_planning::pages_require_every_planned_worker_and_only_bind_dispatch_jobs |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch.rs:181:9–181:12 | 6316..6319 | for_iteration | check | prefix-0=r1_plan::qualify::dispatch::tests_planning::pages_require_every_planned_worker_and_only_bind_dispatch_jobs |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:33:5–33:8 | 1026..1029 | for_iteration | host | prefix-0=r1_plan::qualify::dispatch::unix::tests_planning::first_attempt_stages_two_profiles_without_retry_metadata |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:88:5–88:8 | 2550..2553 | for_iteration | attempts | next-0=r1_plan::qualify::worker::tests_planning::attempts_require_every_ordinal_even_when_directory_count_matches |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker/hosts.rs:149:9–149:12 | 5018..5021 | for_iteration | host | prefix-0=r1_plan::qualify::worker::tests_planning::multi_job_audit_replays_the_second_worker_and_its_device |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:455:9–455:12 | 14357..14360 | for_iteration | offline | prefix-0=snapshot_upgrade::tests_local::offline_finite_follower_requires_reopened_slots_and_stable_retry |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:575:9–575:12 | 19029..19032 | for_iteration | execute | prefix-0=snapshot_upgrade::tests_local::offline_finite_follower_requires_reopened_slots_and_stable_retry |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:338:9–338:12 | 11910..11913 | for_iteration | credentials | prefix-0=snapshot_upgrade::linux::tests_workloads::offline_follower_checks_the_reopened_slot_and_both_oracles |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:435:9–435:12 | 14952..14955 | for_iteration | offline | prefix-0=snapshot_upgrade::linux::tests_workloads::offline_follower_checks_the_reopened_slot_and_both_oracles |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:466:9–466:12 | 16026..16029 | for_iteration | verify | prefix-0=snapshot_upgrade::linux::tests_workloads::offline_follower_checks_the_reopened_slot_and_both_oracles |
| E | xtask::xtask | xtask/src/snapshot_upgrade_linux.rs:479:13–479:16 | 16550..16553 | for_iteration | verify | prefix-0=snapshot_upgrade::linux::tests_workloads::offline_follower_checks_the_reopened_slot_and_both_oracles |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:91:5–91:8 | 2483..2486 | for_iteration | verify_packed_images | calls-0-2=sqlite_baseline::tests_workloads::all_three_packed_headers_must_be_present_and_current |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:108:5–108:8 | 3117..3120 | for_iteration | check_round | calls-0-2=sqlite_baseline::tests_workloads::all_timings_are_required_and_each_sample_series_is_pooled |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:122:5–122:8 | 3550..3553 | for_iteration | check_round | calls-0-2=sqlite_baseline::tests_workloads::all_timings_are_required_and_each_sample_series_is_pooled |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:220:9–220:12 | 7246..7249 | for_iteration | summarize | prefix-0=sqlite_baseline::tests_workloads::all_timings_are_required_and_each_sample_series_is_pooled |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:264:9–264:12 | 9176..9179 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/study_upgrade.rs:387:5–387:8 | 14039..14042 | for_iteration | verify_copy | calls-0-1-3=study_upgrade::tests_local::native_upgrade_binds_the_copied_report_to_both_archives_and_detects_a_changed_binary |
| E | xtask::xtask | xtask/src/support.rs:287:9–287:12 | 9453..9456 | for_iteration | new | next-1=support::tests_artifacts::scratch_retries_preserve_collisions_and_stop_at_the_attempt_cap |
| E | incident-recovery-consumer::incident-recovery-consumer | tools/incident-recovery/src/main.rs:46:5–46:8 | 1551..1554 | for_iteration | server | prefix-3=tests_local::observer_reopens_every_member_of_both_families_and_rejects_damaged_header |
| E | incident-recovery-consumer::incident-recovery-consumer | tools/incident-recovery/src/main.rs:92:5–92:8 | 3055..3058 | for_iteration | journals | prefix-0=tests_local::observer_reopens_every_member_of_both_families_and_rejects_damaged_header |
| E | incident-recovery-consumer::incident-recovery-consumer | tools/incident-recovery/src/main.rs:147:5–147:8 | 4951..4954 | for_iteration | reopen | prefix-0=tests_local::observer_reopens_every_member_of_both_families_and_rejects_damaged_header |
| E | incident-recovery-consumer::incident-recovery-consumer | tools/incident-recovery/src/main.rs:180:5–180:8 | 6117..6120 | for_iteration | reopen | prefix-0=tests_local::observer_reopens_every_member_of_both_families_and_rejects_damaged_header |
| E | incident-recovery-consumer::incident-recovery-consumer | tools/incident-recovery/src/main.rs:222:5–222:8 | 7192..7195 | for_iteration | reopen | prefix-0=tests_local::observer_reopens_every_member_of_both_families_and_rejects_damaged_header |
| E | incident-recovery-consumer::incident-recovery-consumer | tools/incident-recovery/src/main.rs:223:9–223:12 | 7257..7260 | for_iteration | reopen | prefix-0=tests_local::observer_reopens_every_member_of_both_families_and_rejects_damaged_header |
| E | private-rust-consumer::private-rust-consumer | examples/rust_package/src/main.rs:42:5–42:8 | 1270..1273 | for_iteration | sync | prefix-0=tests_local::consumer_round_trip |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/model.rs:43:21–43:24 | 1696..1699 | for_iteration | expand | prefix-0=derive::tests_local::reserved_ids_are_retired_in_the_schema_and_removed_when_patching |
| E | weekend-db-fuzz::weekend_db_fuzz | crates/weekend-db-macros/src/resolution.rs:46:5–46:8 | 1545..1548 | for_iteration | expand | prefix-0=derive::tests_local::both_resolve_annotations_survive_in_the_generated_trait |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/crash.rs:385:9–385:12 | 13310..13313 | for_iteration | commit_crash | calls-0-1-2=crash::tests_local::failed_root_and_witness_barriers_check_exact_persisted_metadata |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:139:5–139:8 | 4448..4451 | for_iteration | exchange | prefix-0=tests_local::convergence_scenario |
| E | weekend-db::crdt_policy_migration | examples/crdt_policy_migration.rs:159:5–159:8 | 5183..5186 | for_iteration | converge | prefix-0=tests_handoff::unfinished_settlements_exhaust_three_rounds_before_a_retry_converges |
| E | weekend-db::recovery_scale | examples/recovery_scale.rs:30:9–30:12 | 1088..1091 | for_iteration | main | prefix-0=tests_local::scaling_reopens_each_shape |
| E | weekend-db::study_progress | examples/study_progress.rs:22:5–22:8 | 741..744 | for_iteration | sync | prefix-0=tests_local::convergence_scenario |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:450:5–450:8 | 15484..15487 | for_iteration | simulate | prefix-0=breadth::tests_local::every_publication_cut_rechecks_the_head_bookmark_and_witness |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:197:9–197:12 | 6219..6222 | for_iteration | verify | prefix-0=space::tests_local::full_check_rejects_a_large_edit_then_advances_one_row |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:34:5–34:8 | 1109..1112 | for_iteration | check_nested | prefix-0=tests_local::nested_pressure_rejects_the_draft_and_compacts_the_other_copy |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:422:5–422:8 | 14498..14501 | for_iteration | large_case | prefix-0=tests_local::sparse_tail_rejects_the_tenth_key_and_preserves_all_eight_bookmarks |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:110:17–110:20 | 3771..3774 | for_iteration | digest | prefix-0=tests_local::bounded_stack_report_keeps_the_first_leaf |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:149:5–149:8 | 5300..5303 | for_iteration | main | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | xtask::xtask | xtask/src/maintenance_space.rs:1243:17–1243:20 | 46088..46091 | for_iteration | qualify | prefix-0=maintenance_space::native::tests_workloads::owner_quota_rows_bind_all_three_partial_copies_and_retire_ballast_measurements |
| E | xtask::xtask | xtask/src/serialization_scale.rs:285:13–285:16 | 9703..9706 | for_iteration | workload | prefix-0=serialization_scale::tests_workloads::paired_driver_replays_all_six_shapes_from_an_archived_revision |
| E | xtask::xtask | xtask/src/toolchain.rs:161:13–161:16 | 5379..5382 | for_iteration | which | prefix-0=toolchain::tests_artifacts::windows_paths_search_all_declared_extensions_and_use_the_profile_directory |
| E | weekend-db-fuzz::weekend_db_fuzz | apps/study-peer/src/native/protocol.rs:102:5–102:8 | 3521..3524 | for_iteration | edit | prefix-0=peer::tests_local::only_two_conflicts_allow_a_third_attempt |
| E | weekend-db::native_faults | examples/native_faults.rs:144:9–144:12 | 5853..5856 | for_iteration | run | prefix-0=sim::tests_local::backup_and_restore_use_distinct_inputs_and_check_each_retry |
| E | weekend-db::native_faults | examples/native_faults.rs:175:9–175:12 | 7438..7441 | for_iteration | run | prefix-0=sim::tests_local::backup_and_restore_use_distinct_inputs_and_check_each_retry |
| E | weekend-db::native_faults | examples/native_faults.rs:186:9–186:12 | 8029..8032 | for_iteration | run | prefix-0=sim::tests_local::backup_and_restore_use_distinct_inputs_and_check_each_retry |
| E | weekend-db::native_quota | tools/quota/fixture.rs:150:9–150:12 | 5356..5359 | for_iteration | hex | prefix-0=p::tests_local::failed_write_and_each_sync_report_their_own_outcome |
| E | weekend-db::native_quota | tools/quota/fixture.rs:159:9–159:12 | 5616..5619 | for_iteration | rows_json | prefix-0=p::tests_local::failed_write_and_each_sync_report_their_own_outcome |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/discovery.rs:95:9–95:12 | 3197..3200 | for_iteration | manifest_scope::walk | prefix-0=discovery::tests_local::archive_members_need_both_root_and_nested_manifests |
| E | weekend-decision-inventory::weekend-decision-inventory | tools/decision-inventory/src/review.rs:512:5–512:8 | 19431..19434 | for_iteration | reconcile | next-0=review::tests_local::a_zero_decision_source_still_requires_an_exact_digest |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth_sustained.rs:146:21–146:24 | 4538..4541 | for_iteration | run_cycle | prefix-0=breadth::sustained::tests_local::writer_lanes_request_one_start_and_publish_each_sequence_in_both_modes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth_sustained.rs:156:25–156:28 | 5091..5094 | for_iteration | run_cycle | prefix-0=breadth::sustained::tests_local::writer_lanes_request_one_start_and_publish_each_sequence_in_both_modes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:357:9–357:12 | 11557..11560 | for_iteration | contended | prefix-0=tests_local::serial_contention_checks_every_rendezvous_request_and_reader_pair |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:362:17–362:20 | 11793..11796 | for_iteration | contended | prefix-0=tests_local::serial_contention_checks_every_rendezvous_request_and_reader_pair |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:375:9–375:12 | 12320..12323 | for_iteration | contended | prefix-0=tests_local::serial_contention_checks_every_rendezvous_request_and_reader_pair |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:381:17–381:20 | 12562..12565 | for_iteration | contended | prefix-0=tests_local::serial_contention_checks_every_rendezvous_request_and_reader_pair |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:384:21–384:24 | 12692..12695 | for_iteration | contended | prefix-0=tests_local::serial_contention_checks_every_rendezvous_request_and_reader_pair |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:429:5–429:8 | 14121..14124 | for_iteration | reject_large_commit | prefix-0=space::tests_local::full_check_rejects_a_large_edit_then_advances_one_row |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:463:5–463:8 | 15136..15139 | for_iteration | native | prefix-0=tests_local::native_copies_preserve_all_writer_rows_and_retained_snapshots |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:474:5–474:8 | 15429..15432 | for_iteration | native | prefix-0=tests_local::native_copies_preserve_all_writer_rows_and_retained_snapshots |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:239:5–239:8 | 8021..8024 | for_iteration | nested_case | prefix-0=tests_local::nested_pressure_rejects_the_draft_and_compacts_the_other_copy |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:104:5–104:8 | 3823..3826 | for_iteration | receipt | prefix-0=coverage_verify::tests_artifacts::child_summaries_do_not_mix_parent_and_tooling_counts |
| E | xtask::xtask | xtask/src/faults.rs:527:9–527:12 | 17301..17304 | for_iteration | delivered | prefix-0=faults::tests_workloads::delivered_host_checks_relocated_receipt_then_retires_both_resources |
| E | xtask::xtask | xtask/src/faults.rs:634:9–634:12 | 21710..21713 | for_iteration | delivered | calls-0-1-2=faults::tests_workloads::delivered_host_checks_relocated_receipt_then_retires_both_resources |
| E | xtask::xtask | xtask/src/faults.rs:1146:9–1146:12 | 41121..41124 | for_iteration | exercise_package | next-0=faults::tests_workloads::apple_worker_distinguishes_no_volume_from_unretired_volume |
| E | xtask::xtask | xtask/src/faults.rs:1149:9–1149:12 | 41247..41250 | for_iteration | exercise_package | next-0=faults::tests_workloads::apple_worker_distinguishes_no_volume_from_unretired_volume |
| E | xtask::xtask | xtask/src/maintenance_space.rs:1413:13–1413:16 | 53004..53007 | for_iteration | run | next-0=maintenance_space::native::tests_workloads::after_seed_the_worker_rechecks_its_original_build_inputs |
| E | xtask::xtask | xtask/src/r1_plan/qualify/worker.rs:270:5–270:8 | 8264..8267 | for_iteration | dispatch | prefix-1=r1_plan::qualify::worker::tests_planning::execution_stops_at_the_first_invalid_store_while_audit_checks_every_store |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:248:9–248:12 | 8187..8190 | for_iteration | prepare_credentials | prefix-0=snapshot_upgrade::tests_local::offline_credential_setup_stages_all_three_directories_before_generation |
| E | xtask::xtask | xtask/src/snapshot_upgrade.rs:252:9–252:12 | 8328..8331 | for_iteration | prepare_credentials | prefix-0=snapshot_upgrade::tests_local::offline_credential_setup_stages_all_three_directories_before_generation |
| E | xtask::xtask | xtask/src/supervise.rs:423:13–423:16 | 12807..12810 | for_iteration | new | prefix-0=supervise::unix::tests_local::offline_signal_registration_and_status |
| E | xtask::xtask | xtask/src/supervise.rs:433:13–433:16 | 13105..13108 | for_iteration | drop | prefix-0=supervise::unix::tests_local::offline_signal_registration_and_status |
| E | xtask::xtask | xtask/src/windows_process.rs:331:5–331:8 | 11868..11871 | for_iteration | owned | calls-0-1-2=windows_process::tests_artifacts::offline_capture_errors_stop_active_polling_before_timeout |
| E | xtask::xtask | xtask/src/windows_trace.rs:104:5–104:8 | 3420..3423 | for_iteration | verified | next-0=windows_trace::tests_artifacts::admission_checks_both_package_paths_before_the_native_boundary |
| E | xtask::xtask | xtask/src/windows_trace.rs:115:5–115:8 | 3747..3750 | for_iteration | verified | next-0=windows_trace::tests_artifacts::admission_checks_both_package_paths_before_the_native_boundary |
| E | weekend-replicate::live_month | apps/weekend-replicate/examples/live_month/native.rs:251:5–251:8 | 8815..8818 | for_iteration | verify_day | next-0=native::tests_local::a_missing_middle_row_invalidates_an_otherwise_correct_day |
| E | weekend-replicate::live_month | apps/weekend-replicate/examples/live_month/native.rs:276:5–276:8 | 9625..9628 | for_iteration | verify_history | prefix-0=native::tests_local::retained_verification_visits_each_generation |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth_sustained.rs:340:5–340:8 | 11671..11674 | for_iteration | run_profile | prefix-0=breadth::sustained::replay::tests_local::offline_profile_carries_explicit_periods_counts_and_writer_columns |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:663:5–663:8 | 21882..21885 | for_iteration | cycles | prefix-0=sim::tests_local::each_isolated_cycle_reopens_and_retires_both_copies |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:707:9–707:12 | 23440..23443 | for_iteration | cycles | prefix-0=sim::tests_local::each_isolated_cycle_reopens_and_retires_both_copies |
| E | weekend-sqlite-baseline::weekend-sqlite-baseline | tools/sqlite-baseline/src/main.rs:57:5–57:8 | 1907..1910 | for_iteration | verify_snapshot | prefix-0=sim::exact_history_and_samples_with_and_without_pacing |
| E | xtask::xtask | xtask/src/artifact_trace.rs:825:9–825:12 | 30388..30391 | for_iteration | run | next-0=artifact_trace::tests_artifacts::a_relocated_trace_rechecks_the_source_package_and_all_compiler_inputs |
| E | xtask::xtask | xtask/src/artifact_trace.rs:148:5–148:8 | 5371..5374 | for_iteration | local | calls-0-1-2-3-4=artifact_trace::tests_artifacts::a_relocated_trace_rechecks_the_source_package_and_all_compiler_inputs |
| E | xtask::xtask | xtask/src/artifact_trace.rs:211:5–211:8 | 7393..7396 | for_iteration | local | next-0=artifact_trace::tests_artifacts::a_relocated_trace_rechecks_the_source_package_and_all_compiler_inputs |
| E | xtask::xtask | xtask/src/benchmark.rs:420:9–420:12 | 15176..15179 | for_iteration | run | prefix-0=benchmark::tests_workloads::archived_samples_bind_each_raw_stream_and_the_summary_to_the_driver |
| E | xtask::xtask | xtask/src/benchmark.rs:229:5–229:8 | 8040..8043 | for_iteration | successful_command | calls-0-1-2-3-4=benchmark::tests_workloads::compact_replay_binds_both_samples_and_the_later_history |
| E | xtask::xtask | xtask/src/check.rs:160:9–160:12 | 5188..5191 | for_iteration | run | prefix-0=check::tests_planning::dry_run_never_invokes_a_command_or_creates_build_outputs |
| E | xtask::xtask | xtask/src/clean.rs:59:5–59:8 | 1834..1837 | for_iteration | plan | next-0=clean::tests_artifacts::all_candidates_must_be_disjoint_from_the_running_executable_and_tracked_files |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:279:13–279:16 | 10639..10642 | for_iteration | run | prefix-0=coordinator_recovery::tests_workloads::replay_moves_both_products_out_of_each_build_and_refuses_incomplete_schedules |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:221:9–221:12 | 7892..7895 | for_iteration | run | calls-0-1-2=coordinator_recovery::tests_workloads::replay_moves_both_products_out_of_each_build_and_refuses_incomplete_schedules |
| E | xtask::xtask | xtask/src/coverage_verify/children.rs:273:9–273:12 | 10869..10872 | for_iteration | children | prefix-1=coverage_verify::tests_artifacts::child_and_tooling_reports_keep_separate_mappings |
| E | xtask::xtask | xtask/src/coverage_verify/macros.rs:311:5–311:8 | 10545..10548 | for_iteration | verify | prefix-0=coverage_verify::macros::tests_artifacts::successful_collection_reports_each_diagnostic_in_registry_order |
| E | xtask::xtask | xtask/src/coverage_verify/macros.rs:352:9–352:12 | 12230..12233 | for_iteration | verify | next-0=coverage_verify::macros::tests_artifacts::a_matching_first_export_does_not_excuse_a_changed_second_export |
| E | xtask::xtask | xtask/src/coverage_verify/macros.rs:197:5–197:8 | 5845..5848 | for_iteration | measure | prefix-0=coverage_verify::macros::tests_artifacts::derive_summary_rejects_another_active_module_and_missing_entry |
| E | xtask::xtask | xtask/src/delivery_matrix.rs:673:5–673:8 | 23774..23777 | for_iteration | verify_lane | calls-0-1-2-3-4=delivery_matrix::tests_artifacts::unix_lane_requires_every_relocation_and_isolated_package |
| E | xtask::xtask | xtask/src/follower_backup.rs:318:5–318:8 | 8442..8445 | for_iteration | qualify | prefix-0=follower_backup::tests_workloads::reseed_requires_an_independent_stream_and_keeps_the_old_receipt_and_bytes |
| E | xtask::xtask | xtask/src/fuzz.rs:338:5–338:8 | 13606..13609 | for_iteration | successful_command | next-0=fuzz::tests_artifacts::a_replayed_campaign_requires_the_second_stream_dirty_log_and_last_target |
| E | xtask::xtask | xtask/src/fuzz.rs:443:5–443:8 | 18226..18229 | for_iteration | verify | next-0=fuzz::tests_artifacts::a_replayed_campaign_requires_the_second_stream_dirty_log_and_last_target |
| E | xtask::xtask | xtask/src/fuzz.rs:460:5–460:8 | 18886..18889 | for_iteration | verify | prefix-0=fuzz::tests_artifacts::a_replayed_campaign_requires_the_second_stream_dirty_log_and_last_target |
| E | xtask::xtask | xtask/src/helper_controls.rs:81:5–81:8 | 2298..2301 | for_iteration | regular | prefix-0=helper_controls::tests_workloads::a_nested_helper_requires_the_exact_file_and_every_path_component |
| E | xtask::xtask | xtask/src/incident_recovery.rs:650:9–650:12 | 23750..23753 | for_iteration | handoff | calls-0-1-2-3=incident_recovery::tests_local::offline_handoff_rechecks_the_other_slot_and_selected_executable |
| E | xtask::xtask | xtask/src/incident_recovery.rs:758:9–758:12 | 27744..27747 | for_iteration | handoff | calls-0-1-2=incident_recovery::tests_local::offline_handoff_rechecks_the_other_slot_and_selected_executable |
| E | xtask::xtask | xtask/src/incident_recovery.rs:842:9–842:12 | 30906..30909 | for_iteration | handoff | calls-0-1-2-3=incident_recovery::tests_local::offline_handoff_rechecks_the_other_slot_and_selected_executable |
| E | xtask::xtask | xtask/src/incident_recovery.rs:982:9–982:12 | 36717..36720 | for_iteration | run | next-0=incident_recovery::tests_local::offline_handoff_rechecks_the_other_slot_and_selected_executable |
| E | xtask::xtask | xtask/src/mutations.rs:454:9–454:12 | 15259..15262 | for_iteration | campaign | prefix-2=mutations::tests_planning::list_only_requires_eligible_cases_and_a_nonempty_shard |
| E | xtask::xtask | xtask/src/mutations.rs:461:5–461:8 | 15523..15526 | for_iteration | campaign | next-0=mutations::tests_planning::campaign_groups_only_equal_baselines_and_cleans_the_selected_manifest |
| E | xtask::xtask | xtask/src/mutations.rs:678:9–678:12 | 24475..24478 | for_iteration | campaign | next-0=mutations::tests_planning::campaign_groups_only_equal_baselines_and_cleans_the_selected_manifest |
| E | xtask::xtask | xtask/src/mutations/preview.rs:121:9–121:12 | 4072..4075 | for_iteration | run | calls-2-3-4=mutations::preview::tests_planning::list_only_preview_rechecks_draft_line_and_registry_source |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:154:5–154:8 | 5510..5513 | for_iteration | replay | next-0=mutations::receipt::tests_artifacts::worker_replay_requires_both_clean_steps_and_the_named_test |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:231:5–231:8 | 7629..7632 | for_iteration | coordinator | calls-0-1-2-3-4-5-6=mutations::windows_receipt::tests_artifacts::coordinator_replays_both_profiles_and_rejects_a_missing_cleanup_or_mismatched_list |
| E | xtask::xtask | xtask/src/mutations_windows.rs:331:5–331:8 | 11404..11407 | for_iteration | run | calls-0-4=mutations::windows::tests_local::offline_windows_batch_checks_every_selection_and_invocation |
| E | xtask::xtask | xtask/src/mutations_windows.rs:536:9–536:12 | 21058..21061 | for_iteration | run | calls-0-2=mutations::windows::tests_local::offline_windows_batch_checks_every_selection_and_invocation |
| E | xtask::xtask | xtask/src/package.rs:472:9–472:12 | 17647..17650 | for_iteration | qualify | next-0=package::tests_local::package_checks_each_relocated_consumer_and_source_identity |
| E | xtask::xtask | xtask/src/probe.rs:255:5–255:8 | 7850..7853 | for_iteration | run | calls-0-1-2=probe::tests_artifacts::archive_bound_matrix_checks_every_odin_and_wgpu_outcome |
| E | xtask::xtask | xtask/src/proof_set.rs:121:5–121:8 | 3584..3587 | for_iteration | verify_files | prefix-0=proof_set::tests_artifacts::a_sealed_set_includes_the_last_archive_in_its_verified_byte_count |
| E | xtask::xtask | xtask/src/proof_set.rs:144:5–144:8 | 4306..4309 | for_iteration | transfer | prefix-0=proof_set::tests_artifacts::a_sealed_set_includes_the_last_archive_in_its_verified_byte_count |
| E | xtask::xtask | xtask/src/quota_host.rs:635:5–635:8 | 20786..20789 | for_iteration | guest_uid | prefix-4=quota_host::tests_local::offline_guest_selection_stops_at_first_free_record_or_lookup_failure |
| E | xtask::xtask | xtask/src/r1_plan/qualify/comparison.rs:57:5–57:8 | 1678..1681 | for_iteration | profiles | next-0=r1_plan::qualify::comparison::tests_planning::archived_profiles_must_have_distinct_names_and_valid_digests_even_for_children |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/retry.rs:104:5–104:8 | 4181..4184 | for_iteration | carried_execution | next-0=r1_plan::qualify::dispatch::retry::tests_planning::a_carried_job_must_retain_the_completion_time |
| E | xtask::xtask | xtask/src/replica_progress/monitor.rs:78:5–78:8 | 2755..2758 | for_iteration | run | prefix-0=replica_progress::transcript::tests_local::monitor_waits_only_between_polls_and_writes_both_receipts |
| E | xtask::xtask | xtask/src/rust_source.rs:306:5–306:8 | 10641..10644 | for_iteration | qualify | next-0=rust_source::tests_artifacts::all_registry_roots_are_allowed_without_admitting_the_checkout |
| E | xtask::xtask | xtask/src/rust_source.rs:22:5–22:8 | 734..737 | for_iteration | files | prefix-0=rust_source::tests_artifacts::all_dependency_files_are_collected_before_matching_their_contents |
| E | xtask::xtask | xtask/src/serialization_scale.rs:283:5–283:8 | 9604..9607 | for_iteration | workload | prefix-0=serialization_scale::tests_workloads::offline_worker_records_configuration_even_when_the_first_build_fails |
| E | xtask::xtask | xtask/src/serialization_scale.rs:284:9–284:12 | 9662..9665 | for_iteration | workload | prefix-0=serialization_scale::tests_workloads::offline_worker_records_configuration_even_when_the_first_build_fails |
| E | xtask::xtask | xtask/src/snapshot_month.rs:488:13–488:16 | 17434..17437 | for_iteration | run | prefix-0=snapshot_month::tests_workloads::offline_month_checks_reopened_receipt_and_exact_selected_image |
| E | xtask::xtask | xtask/src/soak.rs:419:5–419:8 | 14677..14680 | for_iteration | replay | calls-0-1-2=soak::tests_local::offline_archived_driver_requires_matching_pinned_nested_history |
| E | xtask::xtask | xtask/src/soak.rs:435:5–435:8 | 15250..15253 | for_iteration | replay | calls-0-1-2=soak::tests_local::offline_archived_driver_requires_matching_pinned_nested_history |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:293:9–293:12 | 10463..10466 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/sqlite_baseline.rs:405:9–405:12 | 15378..15381 | for_iteration | run | prefix-0=sqlite_baseline::tests_workloads::alternating_rounds_pin_the_runtime_and_pool_raw_timings |
| E | xtask::xtask | xtask/src/toolchain.rs:177:9–177:12 | 5924..5927 | for_iteration | which | next-3=toolchain::tests_artifacts::windows_paths_search_all_declared_extensions_and_use_the_profile_directory |
| E | xtask::xtask | xtask/src/trace_model.rs:41:9–41:12 | 1367..1370 | for_iteration | validate | next-2=trace_model::tests_local::a_late_invalid_mode_rejects_the_trace_before_reopen_or_formatting |
| E | xtask::xtask | xtask/src/trace_model.rs:107:9–107:12 | 3541..3544 | for_iteration | expected | prefix-2=trace_model::tests_local::a_late_invalid_mode_rejects_the_trace_before_reopen_or_formatting |
| E | xtask::xtask | xtask/src/windows_trace.rs:1025:21–1025:24 | 36557..36560 | for_iteration | native | calls-1-2-3-4-5-6-7=windows_trace::tests_artifacts::offline_after_phase_and_rejection_before_phase_are_independent |
| E | weekend-db-fuzz::weekend_db_fuzz | src/storage/replacement.rs:14:5–14:8 | 419..422 | for_iteration | publish | prefix-6=namespace::replacement::tests::namespace_publication_stops_at_each_failed_barrier |
| E | xtask::xtask | xtask/src/abi.rs:112:9–112:12 | 3814..3817 | for_iteration | smoke | next-0=abi::tests_artifacts::smoke_rejects_changed_format_before_accepting_a_provider |
| E | xtask::xtask | xtask/src/artifact_trace.rs:528:5–528:8 | 18382..18385 | for_iteration | docker | prefix-0=artifact_trace::tests_artifacts::detached_copyback_rechecks_the_seed_and_retires_both_private_names |
| E | xtask::xtask | xtask/src/compatibility.rs:378:9–378:12 | 12783..12786 | for_iteration | snapshot_cases | prefix-0=compatibility::tests_workloads::archived_snapshot_pair_requires_replication_and_both_receipts |
| E | xtask::xtask | xtask/src/compatibility.rs:523:9–523:12 | 18441..18444 | for_iteration | run | next-0=compatibility::tests_workloads::archived_snapshot_pair_requires_replication_and_both_receipts |
| E | xtask::xtask | xtask/src/delivered_faults.rs:72:5–72:8 | 2950..2953 | for_iteration | self_check | prefix-0=delivered_faults::tests_workloads::self_check_exercises_every_field_and_both_phase_identities |
| E | xtask::xtask | xtask/src/delivered_faults.rs:97:9–97:12 | 3703..3706 | for_iteration | self_check | prefix-0=delivered_faults::tests_workloads::self_check_exercises_every_field_and_both_phase_identities |
| E | xtask::xtask | xtask/src/delivered_faults.rs:140:5–140:8 | 5111..5114 | for_iteration | phase_controls | prefix-0=delivered_faults::tests_workloads::self_check_exercises_every_field_and_both_phase_identities |
| E | xtask::xtask | xtask/src/helper_controls.rs:228:5–228:8 | 7158..7161 | for_iteration | validate_with_filtered | next-0=helper_controls::tests_workloads::empty_helper_report_cannot_substitute_for_a_completed_test |
| E | xtask::xtask | xtask/src/mutations_windows.rs:326:9–326:12 | 11298..11301 | for_iteration | run | prefix-0=mutations::windows::tests_local::offline_windows_selection_lists_all_and_rejects_unknown_contracts |
| E | xtask::xtask | xtask/src/mutations_windows.rs:40:5–40:8 | 1507..1510 | for_iteration | coordinator_cases | next-0=mutations::windows::tests_local::offline_second_case_must_belong_to_the_same_package |
| E | xtask::xtask | xtask/src/r1_plan/qualify/dispatch/unix/stage.rs:88:5–88:8 | 2859..2862 | for_iteration | select | next-0=r1_plan::qualify::dispatch::unix::tests_planning::first_attempt_stages_two_profiles_without_retry_metadata |
| E | xtask::xtask | xtask/src/study_soak.rs:412:9–412:12 | 12757..12760 | for_iteration | workload | prefix-0=study_soak::tests_artifacts::offline_restart_keeps_acknowledged_revisions_and_the_full_lesson_set |
| E | xtask::xtask | xtask/src/study_upgrade.rs:348:9–348:12 | 12493..12496 | for_iteration | worker | next-0=study_upgrade::tests_local::runtime_retirement_failure_preserves_any_prior_worker_failure |
| E | weekend-replicate::live_month | apps/weekend-replicate/examples/live_month/native.rs:147:5–147:8 | 5039..5042 | for_iteration | send | ordered-0-5bf36bd9ebf17f43dfbb74ff5f0a974c347c8c909b2efcd5c01e11d0b0394348=native::tests_local::retained_days_reopen_after_lost_reply_and_final_catch_up |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:630:5–630:8 | 21991..21994 | for_iteration | concurrent | prefix-0=breadth::tests_local::concurrent_retry_publishes_the_complete_disjoint_range_after_reopening |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:704:5–704:8 | 24621..24624 | for_iteration | run | ordered-0-c7e85bc65a9c42aa12511b29c89f1dc787de5320bf5910a77299e31aa6b92a90=breadth::tests_local::near_limit_copy_phases_preserve_the_retained_value |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:127:5–127:8 | 3506..3509 | for_iteration | seed | ordered-0-ddc9ab3573f73a4a38b9fc7b6bd45627e1bc506f567c334fed60b1e49d437056=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:146:5–146:8 | 4193..4196 | for_iteration | seed | ordered-0-f2b20ca672e9ab4c5b2ffae2afa9a5a7ca1fe0fff2161f80be3d8b938aef04d7=breadth::tests_local::seed_and_two_disjoint_writes_leave_the_early_views_intact |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/breadth.rs:314:5–314:8 | 9564..9567 | for_iteration | retry_torn_append | prefix-0=breadth::tests_local::torn_tail_retries_before_at_and_after_the_last_aligned_fit |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:460:5–460:8 | 15042..15045 | for_iteration | native | ordered-0-c0950e69ec6eff5c52ffd7d9df774ae88a89b12276e99f8f382f30fe8c18e47b=tests_local::native_copies_preserve_all_writer_rows_and_retained_snapshots |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:480:5–480:8 | 15604..15607 | for_iteration | native | ordered-0-1f8bc7ff64bb3add773668ebb18be8292e9d0c0db95e122f6dd3d30916f78281=tests_local::native_copies_preserve_all_writer_rows_and_retained_snapshots |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:530:5–530:8 | 17352..17355 | for_iteration | native | ordered-0-c7e85bc65a9c42aa12511b29c89f1dc787de5320bf5910a77299e31aa6b92a90=tests_local::native_copies_preserve_all_writer_rows_and_retained_snapshots |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:163:5–163:8 | 5579..5582 | for_iteration | nested_case | ordered-0-e041a877296a4364b580244d944e6b72a2e817c1d108ebff38b2a95e3fcb5986=tests_local::nested_pressure_rejects_the_draft_and_compacts_the_other_copy |
| E | weekend-serialization-scale::weekend-serialization-scale | tools/serialization-scale/src/main.rs:76:5–76:8 | 2685..2688 | for_iteration | main | ordered-0-5f7b5a649b57da4dd04b5d2449e72a7763ee5ddb30377a0fe6bf8ed01338a260=tests_local::both_width_modes_check_every_epoch_and_copy |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:143:9–143:12 | 4792..4795 | for_iteration | validate | ordered-0-887dfb621e0c429b893b1d52a6fef733cee36a32756a80aeb95f1e73e29a2ac2=coordinator_recovery::tests_workloads::replay_moves_both_products_out_of_each_build_and_refuses_incomplete_schedules |
| E | xtask::xtask | xtask/src/incident_recovery.rs:572:17–572:20 | 20645..20648 | for_iteration | handoff | ordered-0-c708ff7c0eae06edbfc741cd6906da56698e4c389d87012568edebd561c00f06=incident_recovery::tests_local::offline_combined_drill_keeps_receipts_and_retires_temporary_files |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:204:5–204:8 | 7275..7278 | for_iteration | replay | ordered-0-461eacf323a1497ce60621a1fce304cd1874765d89e619f2177ca7803c2e98e2=mutations::receipt::tests_artifacts::worker_replay_requires_both_clean_steps_and_the_named_test |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:241:5–241:8 | 8447..8450 | for_iteration | replay | ordered-0-791d758f7e94f14ed0aff13c53ded760a93c5d58ab6d4ed62a957a694118d186=r1_plan::qualify::worker::tests_planning::worker_receipt_rechecks_repeated_commands_and_manifests |
| E | xtask::xtask | xtask/src/mutations/receipt.rs:249:5–249:8 | 8760..8763 | for_iteration | replay | ordered-0-c9c1dbf0d98a0f09ea808bda4016deaabfa784e7de2e4b50a45a43f57d75eba8=r1_plan::qualify::worker::tests_planning::worker_receipt_rechecks_repeated_commands_and_manifests |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:398:9–398:12 | 13817..13820 | for_iteration | receipt | ordered-0-c0070ca9d12b85693ca199a135cc6a1769dfdb606ca529ea15851bd65d28cb4c=mutations::windows_receipt::tests_artifacts::coordinator_replays_both_profiles_and_rejects_a_missing_cleanup_or_mismatched_list |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:409:9–409:12 | 14269..14272 | for_iteration | receipt | ordered-0-c354872671c216aedf06c4af09b4bdffde6c2cfb2cc5a49f68d58999b7f5a21e=mutations::windows_receipt::tests_artifacts::coordinator_replays_both_profiles_and_rejects_a_missing_cleanup_or_mismatched_list |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:429:9–429:12 | 15032..15035 | for_iteration | receipt | ordered-0-c12c5cd5b6fcc520fed55042032afba99bdafa2c5bf305f117b6a694faec39e6=mutations::windows_receipt::tests_artifacts::coordinator_replays_both_profiles_and_rejects_a_missing_cleanup_or_mismatched_list |
| E | xtask::xtask | xtask/src/mutations/windows_receipt.rs:441:13–441:16 | 15633..15636 | for_iteration | receipt | ordered-0-43e6fddb6d6ff4dcca6b51404d8f397937fc3b59a93f1366767bec466ac5e5f5=mutations::windows_receipt::tests_artifacts::publication_rechecks_patches_streams_and_binary_digests_across_profiles |
| E | xtask::xtask | xtask/src/mutations_windows.rs:120:5–120:8 | 4634..4637 | for_iteration | windows_cases | next-0=mutations::windows::tests_artifacts::both_rng_cases_require_the_first_source_occurrence |
| E | weekend-db::native_faults | examples/native_faults.rs:26:9–26:12 | 828..831 | for_iteration | fill | caught-0-e758ae3c2b15c26a384ca75f8bd0ef8f6e112b990a2ea861f4fcdc9c79e3656d=sim::tests_local::the_drill_refuses_an_unsaturated_sink_after_exactly_256_blocks |
| E | xtask::xtask | xtask/src/coordinator_recovery.rs:142:5–142:8 | 4761..4764 | for_iteration | validate | ordered-0-887dfb621e0c429b893b1d52a6fef733cee36a32756a80aeb95f1e73e29a2ac2-calls-1-2=coordinator_recovery::tests_workloads::replay_moves_both_products_out_of_each_build_and_refuses_incomplete_schedules |
| E | xtask::xtask | xtask/src/serialization_scale.rs:301:5–301:8 | 10163..10166 | for_iteration | workload | ordered-0-fc5ddd01d077095d5b4b0fe384a6a3496b6ca5cc656f6a5c7a2b9c5cbd342f5e=serialization_scale::tests_workloads::paired_driver_replays_all_six_shapes_from_an_archived_revision |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/foreign.rs:44:9–44:12 | 1507..1510 | for_iteration | ffi_ops | prefix-0=foreign::tests_local::owner_lifecycle_and_exact_operation_trace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/foreign.rs:51:9–51:12 | 1730..1733 | for_iteration | ffi_ops | prefix-0=foreign::tests_local::owner_lifecycle_and_exact_operation_trace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/foreign.rs:149:9–149:12 | 6434..6437 | for_iteration | ffi_ops | prefix-0=foreign::tests_local::owner_lifecycle_and_exact_operation_trace |
| E | weekend-db-fuzz::weekend_db_fuzz | fuzz/src/foreign.rs:152:9–152:12 | 6551..6554 | for_iteration | ffi_ops | prefix-0=foreign::tests_local::owner_lifecycle_and_exact_operation_trace |
| E | weekend-atomic-model::weekend-atomic-model | tools/atomic-model/src/main.rs:85:9–85:12 | 2755..2758 | for_iteration | main | prefix-0=tests_local::shared_release |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:203:29–203:32 | 7113..7116 | for_iteration | main | prefix-0=tests_local::paired_workers_stop_after_complete_reads |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:228:29–228:32 | 8240..8243 | for_iteration | main | prefix-0=tests_local::paired_workers_stop_after_complete_reads |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:232:33–232:36 | 8503..8506 | for_iteration | main | prefix-0=tests_local::paired_workers_stop_after_complete_reads |
| E | weekend-native-soak::weekend-native-soak | tools/soak/src/main.rs:247:13–247:16 | 9102..9105 | for_iteration | main | prefix-0=tests_local::paired_workers_stop_after_complete_reads |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:823:13–823:16 | 27431..27434 | for_iteration | faults | prefix-0=tiny_faults::tests_local::faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:844:13–844:16 | 28306..28309 | for_iteration | faults | prefix-0=tiny_faults::tests_local::faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:884:13–884:16 | 29830..29833 | for_iteration | faults | prefix-0=tiny_faults::tests_local::faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes |
| E | weekend-resource-envelope::weekend-compound-resource | tools/resource-envelope/src/compound.rs:887:13–887:16 | 29918..29921 | for_iteration | faults | prefix-0=tiny_faults::tests_local::faults_recover_one_writer_and_keep_the_bookmark_across_all_eight_outcomes |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:379:5–379:8 | 12849..12852 | for_iteration | large_case | break-0=tests_local::sparse_tail_rejects_the_tenth_key_and_preserves_all_eight_bookmarks |
| E | weekend-resource-envelope::weekend-resource-envelope | tools/resource-envelope/src/main.rs:214:5–214:8 | 7371..7374 | for_iteration | nested_case | break-0=tests_local::nested_pressure_rejects_the_draft_and_compacts_the_other_copy |

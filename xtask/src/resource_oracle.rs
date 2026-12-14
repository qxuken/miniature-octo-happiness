//! Independent application-level byte and state oracle for the compound fixture.
//! There are no product dependencies; replay the deterministic payload directly.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::sync::OnceLock;
pub const MIB: u64 = 1024 * 1024;
pub const CORE: u64 = 96 * MIB;
const NATIVE: [&str; 11] = [
    "fixture",
    "drafts_ready",
    "core_limit_rejected",
    "drafts_released",
    "contended_commits",
    "image_limit_rejected",
    "reopen",
    "backup_budget_rejected",
    "backup",
    "restore",
    "compact",
];
const FAULTS: [&str; 8] = [
    "allocation",
    "append_drop",
    "append_persist",
    "root_drop",
    "root_persist",
    "witness_drop",
    "witness_persist",
    "acknowledged",
];
pub fn number(row: &Value, key: &str) -> Result<u64> {
    row[key]
        .as_u64()
        .with_context(|| format!("non-integer or missing {key}"))
}
pub fn integers(value: &Value, n: usize) -> bool {
    value
        .as_array()
        .is_some_and(|r| r.len() == n && r.iter().all(|x| x.as_u64().is_some()))
}
pub fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(14_695_981_039_346_656_037, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
    })
}
pub fn payload(epoch: u64, length: u64) -> impl Iterator<Item = u8> {
    let prefix = epoch.to_le_bytes();
    (0..length).map(move |i| {
        if i < 8 {
            prefix[i as usize]
        } else {
            ((epoch * 13 + i) % 251) as u8
        }
    })
}
fn fixed_digests() -> [u64; 3] {
    static BASE: OnceLock<[u64; 3]> = OnceLock::new();
    *BASE.get_or_init(|| {
        [
            fnv((100..148).flat_map(|epoch| payload(epoch, 896 * 1024))),
            fnv([64]
                .into_iter()
                .chain(1..=64)
                .flat_map(|epoch| payload(epoch, 8192))),
            fnv([0; 64 * 8 * 8]),
        ]
    })
}
pub fn digests(seq: u64, changed: bool) -> [u64; 4] {
    let generate = || {
        let [bulk, deep, retained] = fixed_digests();
        let writers = fnv((0..8).flat_map(|w| {
            let actual = seq + u64::from(changed && w == 0);
            actual
                .to_le_bytes()
                .into_iter()
                .chain(payload(1000 + w * 10 + actual, 65536))
        }));
        [bulk, deep, writers, retained]
    };
    // Only the fixed short-workload states are used throughout the fault suites.
    if !matches!(seq, 0 | 4) {
        assert!(seq <= 100);
        return generate();
    }
    static STATES: [OnceLock<[u64; 4]>; 4] = [const { OnceLock::new() }; 4];
    let index = usize::from(seq == 4) * 2 + usize::from(changed);
    *STATES[index].get_or_init(generate)
}
pub fn completion(profile: &str, source: &str) -> Value {
    json!({"complete":true,"profile":profile,"source_id":source,"features":4,"abi":1,"format":2})
}
/// Validate one state and return the checked image length for cross-phase comparisons.
fn state_at(
    row: &Value,
    phase: &str,
    revision: u64,
    seq: u64,
    changed: bool,
    min_file: u64,
    expected_digests: [u64; 4],
) -> Result<u64> {
    ensure!(
        row["phase"] == phase && row["revision"] == revision,
        "wrong phase/revision: {phase}"
    );
    ensure!(
        row["seq"] == seq && row["changed"] == changed && row["roots"] == 64,
        "wrong root/current state: {phase}"
    );
    ensure!(
        row["digests"] == json!(expected_digests),
        "independent root byte oracle: {phase}"
    );
    let live = number(row, "live_bytes")?;
    let peak = number(row, "peak_bytes")?;
    let cap = number(row, "cap_bytes")?;
    let bytes = number(row, "file_bytes")?;
    number(row, "elapsed_ns")?;
    ensure!(
        live > 0 && live <= peak && peak <= cap && cap == CORE && number(row, "rss_kib")? > 0,
        "invalid core/RSS: {phase}"
    );
    ensure!(
        bytes > min_file && bytes <= 64 * MIB,
        "not a reachable near-cap image: {phase}"
    );
    Ok(bytes)
}
pub fn state(
    row: &Value,
    phase: &str,
    revision: u64,
    changed: bool,
    file_bytes: Option<u64>,
) -> Result<()> {
    let bytes = state_at(
        row,
        phase,
        revision,
        4,
        changed,
        60 * MIB,
        digests(4, changed),
    )?;
    ensure!(
        file_bytes.is_none_or(|n| bytes == n),
        "wrong replacement image length"
    );
    Ok(())
}
pub fn compound(rows: &[Value], profile: &str, source: &str) -> Result<()> {
    let phases: &[&str] = match profile {
        "native" => &NATIVE,
        "faults" => &FAULTS,
        "inspect" => &["fresh_process_reopen"],
        _ => anyhow::bail!("unknown compound profile"),
    };
    ensure!(
        rows.len() == phases.len() + 1 && rows.last() == Some(&completion(profile, source)),
        "wrong compound build identity or phase count"
    );
    let mut sizes = [0; NATIVE.len()];
    for (i, (row, phase)) in rows.iter().zip(phases).enumerate() {
        let changed = profile == "faults";
        let seq = if profile == "native" && i < 4 { 0 } else { 4 };
        let survives = changed && i >= 4;
        let revision = if changed {
            213 + u64::from(survives)
        } else if seq == 0 {
            180
        } else {
            212
        };
        sizes[i] = state_at(
            row,
            phase,
            revision,
            seq,
            changed,
            64 * MIB * 9 / 10,
            digests(seq, changed),
        )?;
        let detail = &row["detail"];
        match *phase {
            "drafts_ready" => ensure!(
                detail["drafts"] == 8 && integers(&detail["prepare_ns"], 8),
                "missing overlapping drafts"
            ),
            "core_limit_rejected" => ensure!(
                number(row, "live_bytes")? > CORE * 99 / 100
                    && *detail == json!({"error":"Limit","drafts":8}),
                "missing saturated rejection"
            ),
            "drafts_released" => ensure!(
                detail["baseline_live"] == row["live_bytes"],
                "draft charge not reclaimed"
            ),
            "contended_commits" => contention_samples(detail)?,
            "image_limit_rejected" => ensure!(
                *detail == json!({"error":"Limit","new_payload_bytes":4*MIB}),
                "missing image-limit rejection"
            ),
            "backup_budget_rejected" => ensure!(
                *detail == json!({"copy_budget":CORE,"error":"Limit"}),
                "wrong copy domain boundary"
            ),
            "backup" | "restore" | "compact" => ensure!(
                *detail == json!({"copy_budget":256*MIB}),
                "wrong copy budget"
            ),
            "fixture" | "reopen" | "fresh_process_reopen" => {
                ensure!(*detail == json!({}), "unexpected detail: {phase}")
            }
            _ => (),
        }
        if changed {
            let error = match *phase {
                "allocation" => "OutOfMemory",
                "append_drop" | "append_persist" => "Io",
                "acknowledged" => "Ok",
                _ => "OutcomeUnknown",
            };
            let pressure = number(detail, "pressure_live_bytes")?;
            ensure!(
                detail["error"] == error
                    && detail["reopened_revision"] == 212 + u64::from(survives)
                    && pressure > CORE * 89 / 100
                    && pressure < CORE
                    && detail["pending_drafts"] == 2,
                "wrong durability outcome or pressure: {phase}"
            );
        }
    }
    if profile == "native" {
        for group in [&sizes[..4], &sizes[4..8], &sizes[8..]] {
            ensure!(
                group.iter().all(|&size| size == group[0]),
                "inconsistent pressure, published or copied image lengths"
            );
        }
        ensure!(
            sizes[4] > sizes[0] && sizes[4] > sizes[8],
            "missing commit growth or copy reclamation"
        );
        ensure!(
            rows[0]["live_bytes"] == rows[3]["live_bytes"],
            "baseline charge not restored"
        );
    }
    Ok(())
}

fn contention_samples(detail: &Value) -> Result<()> {
    ensure!(
        detail["writers"] == 8
            && detail["rounds"] == 4
            && integers(&detail["commit_ns"], 32)
            && integers(&detail["reader_ns"], 256),
        "incomplete concurrent samples"
    );
    Ok(())
}

#[cfg(unix)]
const BREADTH_PHASES: [&str; 24] = [
    "near_cap",
    "image_limit",
    "reopen",
    "backup",
    "restore",
    "compact",
    "overlapping_drafts",
    "concurrent_limit",
    "concurrent_retry",
    "concurrent_reopen",
    "acknowledged",
    "slot_drop",
    "witness_drop",
    "append_torn",
    "slot_before_checksum",
    "slot_through_checksum",
    "witness_before_checksum",
    "witness_through_checksum",
    "tail_before_fit",
    "tail_before_recovered",
    "tail_exact_fit",
    "tail_exact_recovered",
    "tail_limit_rejected",
    "tail_compact_retry",
];

#[cfg(unix)]
fn breadth_digest(current_revision: u64) -> u64 {
    breadth_digest_with(current_revision, |key| match key {
        0..1024 if current_revision >= 134 => Some(65 << 32 | key),
        2048..3072 if current_revision == 135 => Some(0x5348_4152_4544),
        _ => None,
    })
}

#[cfg(unix)]
fn breadth_digest_with(current_revision: u64, current: impl Fn(u64) -> Option<u64> + Copy) -> u64 {
    fnv((0..=64).flat_map(|id| {
        let revision: u64 = if id == 0 {
            current_revision
        } else {
            4 + 2 * id
        };
        let epoch = if id == 0 { 64 } else { id };
        revision
            .to_le_bytes()
            .into_iter()
            .chain((0..4095u64).flat_map(move |key| {
                let regular_update = key.checked_sub(1024).filter(|n| (10..=epoch).contains(n));
                let version = if key < 1024 {
                    epoch.min(9)
                } else {
                    regular_update.unwrap_or(0)
                };
                let bits = if id == 0 { current(key) } else { None }.unwrap_or(version << 32 | key);
                bits.to_le_bytes()
            }))
            .chain((0..8192u32).flat_map(|entry| {
                (entry % 4096)
                    .to_be_bytes()
                    .into_iter()
                    .chain(0x5749_4445u64.to_le_bytes())
            }))
    }))
}

#[cfg(unix)]
fn sustained_digest(cycle: u64) -> u64 {
    breadth_digest_with(133 + 48 * cycle, |key| {
        (key < 3072).then(|| 0x5355_0000_0000_0000 | ((key / 1024) << 32) | (16 * cycle))
    })
}

#[cfg(unix)]
pub(crate) fn latency_samples(mut samples: Vec<u64>) -> Value {
    samples.sort_unstable();
    let rank = |percent: usize| samples[(samples.len() * percent).div_ceil(100) - 1];
    json!({
        "count":samples.len(), "zero_ticks":samples.partition_point(|&ns| ns == 0),
        "p50_ns":rank(50), "p95_ns":rank(95),
        "p99_ns":rank(99), "max_ns":rank(100)
    })
}

#[cfg(unix)]
const ARRIVAL_WINDOW_US: u64 = 768_000;
#[cfg(unix)]
pub(crate) const DEFAULT_ARRIVAL_PERIOD_US: u64 = 500;
#[cfg(unix)]
const WRITES_PER_LANE: usize = 16;

#[cfg(unix)]
#[derive(Clone, Copy, Default)]
pub(crate) struct BreadthSchedule {
    pub reader_period_us: Option<u64>,
    pub writer_period_us: Option<u64>,
    pub cycles: Option<u64>,
}

#[cfg(unix)]
impl BreadthSchedule {
    pub fn cycle_count(self) -> usize {
        self.cycles.unwrap_or(8) as usize
    }

    pub(crate) fn validate(self) -> Result<Option<usize>> {
        if let Some(period) = self.writer_period_us {
            ensure!(
                self.reader_period_us.is_some() && (1_000..=48_000).contains(&period),
                "writer period requires fixed reader arrivals and must be between 1000 and 48000 us"
            );
        }
        let requests = self.reader_period_us.map(arrivals_per_lane).transpose()?;
        if let Some(cycles) = self.cycles {
            ensure!(
                self.writer_period_us.is_some() && (8..=32).contains(&cycles),
                "cycles requires scheduled writers and 8 to 32 cycles"
            );
            // Bound all four reader lanes to the existing maximum at 250 us
            // for eight cycles. Keep the supervisor's 8 MiB stream limit.
            ensure!(
                requests.context("cycles requires fixed reader arrivals")? * self.cycle_count()
                    <= 24_576,
                "cycle count exceeds the scheduled reader sample budget"
            );
        }
        Ok(requests)
    }
}

#[cfg(unix)]
pub(crate) fn arrivals_per_lane(period_us: u64) -> Result<usize> {
    ensure!(
        (250..=1_000).contains(&period_us) && ARRIVAL_WINDOW_US.is_multiple_of(period_us),
        "arrival period must divide 768000 us and be between 250 and 1000 us"
    );
    Ok((ARRIVAL_WINDOW_US / period_us) as usize)
}

#[cfg(unix)]
#[derive(Default)]
struct ArrivalTimings {
    period_ns: u64,
    window_ns: u64,
    queue: Vec<u64>,
    dispatch: Vec<u64>,
    service: Vec<u64>,
    response: Vec<u64>,
    drained: usize,
}

#[cfg(unix)]
impl ArrivalTimings {
    fn new(period_us: u64, requests: usize) -> Self {
        let period_ns = period_us * 1_000;
        Self {
            period_ns,
            window_ns: period_ns * requests as u64,
            ..Self::default()
        }
    }

    fn record(
        &mut self,
        index: usize,
        prior_done: u64,
        inner_stage: u64,
        began: u64,
        done: u64,
        wall: u64,
    ) -> Result<()> {
        let due = index as u64 * self.period_ns;
        let ready = due.max(prior_done);
        ensure!(
            ready <= began && began <= done && done <= wall,
            "arrival began before it was due or overlaps its previous request"
        );
        let service = done - began;
        ensure!(
            inner_stage <= service,
            "timed stage exceeds request service time"
        );
        self.queue.push(ready - due);
        self.dispatch.push(began - ready);
        self.service.push(service);
        self.response.push(done - due);
        self.drained += usize::from(done >= self.window_ns);
        Ok(())
    }

    fn summary(self) -> Value {
        json!({
            "queue_wait":latency_samples(self.queue),
            "dispatch_delay":latency_samples(self.dispatch),
            "service":latency_samples(self.service),
            "response":latency_samples(self.response),
            "completed_after_offered_window":self.drained,
        })
    }
}

#[cfg(unix)]
fn sustained_readers(row: &Value, arrivals: bool) -> Result<Vec<Vec<[u64; 7]>>> {
    if arrivals {
        return Ok(serde_json::from_value(row["readers"].clone())?);
    }
    let paced: Vec<Vec<[u64; 5]>> = serde_json::from_value(row["readers"].clone())?;
    Ok(paced
        .into_iter()
        .map(|lane| {
            lane.into_iter()
                .map(|[revision, ns, a, b, c]| [revision, ns, a, b, c, 0, 0])
                .collect()
        })
        .collect())
}

#[cfg(unix)]
fn sustained_writers(row: &Value, scheduled: bool) -> Result<Vec<Vec<[u64; 4]>>> {
    if scheduled {
        return Ok(serde_json::from_value(row["writers"].clone())?);
    }
    let paced: Vec<Vec<[u64; 2]>> = serde_json::from_value(row["writers"].clone())?;
    Ok(paced
        .into_iter()
        .map(|lane| {
            lane.into_iter()
                .map(|[revision, duration]| [revision, 0, 0, duration])
                .collect()
        })
        .collect())
}

#[cfg(unix)]
pub(crate) fn sustained_breadth(
    rows: &[Value],
    source: &str,
    schedule: BreadthSchedule,
) -> Result<(Value, u128)> {
    let arrivals = schedule.reader_period_us.is_some();
    let profile = if arrivals {
        "breadth-arrivals"
    } else {
        "breadth-sustained"
    };
    let requests = schedule.validate()?;
    let cycles = schedule.cycle_count();
    ensure!(
        rows.len() == cycles + 2 && rows.last() == Some(&completion(profile, source)),
        "incomplete sustained breadth cycles or wrong build identity"
    );
    let mut start_bytes = 58_523_648;
    let mut expected_seed = json!({"phase":"sustained_seed","revision":133,"digest":breadth_digest(133),"file_bytes":start_bytes});
    if let Some(count) = schedule.cycles {
        expected_seed["cycles"] = json!(count);
    }
    if let Some(period_us) = schedule.reader_period_us {
        expected_seed["arrival_period_us"] = json!(period_us);
        expected_seed["acquisition_origin"] = json!("request_start");
        expected_seed["arrivals_per_lane"] = json!(requests.unwrap());
    }
    if let Some(period_us) = schedule.writer_period_us {
        expected_seed["writer_period_us"] = json!(period_us);
        expected_seed["writes_per_lane"] = json!(WRITES_PER_LANE);
    }
    ensure!(
        rows[0] == expected_seed,
        "invalid sustained breadth seed or arrival schedule"
    );
    let mut serial_ns = 0u128;
    let mut commits = Vec::new();
    let mut acquisitions = Vec::new();
    let mut transitions = Vec::new();
    let mut compactions = Vec::new();
    let mut reopens = Vec::new();
    let mut intermediate_revisions = 0;
    let mut reader_clock = schedule
        .reader_period_us
        .zip(requests)
        .map(|(period, requests)| ArrivalTimings::new(period, requests));
    let mut writer_clock = schedule
        .writer_period_us
        .map(|period| ArrivalTimings::new(period, WRITES_PER_LANE));
    let mut drafts = Vec::new();
    for (index, row) in rows[1..=cycles].iter().enumerate() {
        let cycle = index as u64 + 1;
        let start = 133 + 48 * (cycle - 1);
        let end = start + 48;
        let written = number(row, "file_bytes")?;
        ensure!(
            row["phase"] == "sustained_cycle"
                && row["cycle"] == cycle
                && row["revision"] == end
                && row["digest"] == sustained_digest(cycle)
                && (60 * MIB..=64 * MIB).contains(&written)
                && written == start_bytes + 48 * 126_976
                && (1..=CORE).contains(&number(row, "core_peak_bytes")?),
            "wrong sustained state or file growth in cycle {cycle}"
        );
        let compact = number(row, "compact_bytes")?;
        ensure!(compact == 58_654_720, "bad sustained compacted size");
        start_bytes = compact;
        let wall = number(row, "workload_ns")?;
        let maintenance = number(row, "maintenance_ns")?;
        let reopen = number(row, "reopen_ns")?;
        ensure!(maintenance > 0 && reopen > 0, "missing maintenance timing");
        // The driver joins every lane before compaction, then reopens
        // before starting the next cycle. Setup and verification add time.
        serial_ns += u128::from(wall) + u128::from(maintenance) + u128::from(reopen);
        compactions.push(maintenance);
        reopens.push(reopen);

        let writers = sustained_writers(row, writer_clock.is_some())?;
        let readers = sustained_readers(row, arrivals)?;
        ensure!(
            writers.len() == 3 && readers.len() == 4,
            "missing worker samples"
        );
        let mut order = Vec::new();
        for (writer, samples) in writers.iter().enumerate() {
            ensure!(
                samples.len() == WRITES_PER_LANE && samples.windows(2).all(|w| w[0][0] < w[1][0]),
                "writer receipts out of order"
            );
            let mut prior_done = 0;
            // Calls on one lane are serial. Other lanes can overlap freely.
            let mut commit_ns = 0u128;
            for (index, &[revision, began, commit, done]) in samples.iter().enumerate() {
                ensure!(
                    began <= commit && commit < done && done <= wall,
                    "invalid writer timing"
                );
                let ns = done - commit;
                if let Some(clock) = &mut writer_clock {
                    clock.record(index, prior_done, ns, began, done, wall)?;
                    drafts.push(commit - began);
                    prior_done = done;
                }
                commit_ns += u128::from(ns);
                ensure!(commit_ns <= u128::from(wall), "writer lane exceeds cycle");
                commits.push(ns);
                order.push((revision, writer, commit, done));
            }
        }
        order.sort_unstable();
        ensure!(
            order.iter().map(|p| p.0).eq(start + 1..=end),
            "wrong committed revision order"
        );
        let mut sequences = [16 * (cycle - 1); 3];
        let mut states = vec![sequences];
        for &(_, writer, _, _) in &order {
            sequences[writer] += 1;
            states.push(sequences);
        }
        // Readers of the same revision can run in any order. Only the
        // earliest acquisition end and latest start constrain publications.
        let mut windows = vec![(u64::MAX, 0); states.len()];
        let mut seen = std::collections::BTreeSet::new();
        for samples in readers {
            if let Some(requests) = requests {
                ensure!(
                    samples.len() == requests,
                    "scheduled requests missing or duplicated"
                );
            } else {
                ensure!(
                    (2..=4096).contains(&samples.len())
                        && samples[0][0] == start
                        && samples.last().unwrap()[0] == end,
                    "reader did not bracket the writer window"
                );
            }
            let mut previous = start;
            let mut prior_done = 0;
            let mut acquisition_ns = 0u128;
            for (i, [revision, ns, a, b, c, began, done]) in samples.into_iter().enumerate() {
                ensure!(
                    (previous..=end).contains(&revision),
                    "reader revision out of order"
                );
                // An uncontended acquisition can start and end in one clock tick.
                acquisition_ns += u128::from(ns);
                ensure!(
                    acquisition_ns <= u128::from(wall),
                    "reader lane exceeds cycle"
                );
                ensure!(
                    states[(revision - start) as usize] == [a, b, c],
                    "reader observed a state inconsistent with the acknowledged order"
                );
                if let Some(clock) = &mut reader_clock {
                    clock.record(i, prior_done, ns, began, done, wall)?;
                    prior_done = done;
                }
                if writer_clock.is_some() {
                    let (first_acquired, last_start) = &mut windows[(revision - start) as usize];
                    // record() checked ns <= done - began. Value scans after
                    // acquisition must not extend the publication deadline.
                    *first_acquired = (*first_acquired).min(began + ns);
                    *last_start = (*last_start).max(began);
                }
                if arrivals || i != 0 {
                    acquisitions.push(ns);
                    if revision != previous {
                        transitions.push(ns);
                    }
                    if (start + 1..end).contains(&revision) {
                        seen.insert(revision);
                    }
                }
                previous = revision;
            }
        }
        if writer_clock.is_some() {
            // Place each publication at the earliest feasible tick. It must
            // follow every read of the prior state and fit its commit interval.
            let mut published = 0;
            for (offset, (first_acquired, last_start)) in windows.into_iter().enumerate() {
                ensure!(
                    published <= first_acquired,
                    "reader timing disagrees with writer publication"
                );
                if let Some(&(_, _, commit, done)) = order.get(offset) {
                    published = published.max(last_start).max(commit);
                    ensure!(
                        published <= done,
                        "writer publication cannot fit the observed history"
                    );
                }
            }
        }
        ensure!(
            !seen.is_empty(),
            "cycle has no intermediate reader observations"
        );
        intermediate_revisions += seen.len();
    }
    let mut summary = json!({
        "commits":latency_samples(commits),
        "snapshot_acquisition":latency_samples(acquisitions),
        "revision_transition_acquisition":latency_samples(transitions),
        "compaction":latency_samples(compactions),
        "reopen":latency_samples(reopens),
        "intermediate_revisions":intermediate_revisions
    });
    if let Some(clock) = reader_clock {
        summary["arrivals"] = clock.summary();
    }
    if let Some(clock) = writer_clock {
        let mut timings = clock.summary();
        timings["draft"] = latency_samples(drafts);
        summary["writer_arrivals"] = timings;
    }
    Ok((summary, serial_ns))
}

#[cfg(unix)]
pub fn compound_breadth(rows: &[Value], source: &str) -> Result<()> {
    ensure!(
        rows.len() == BREADTH_PHASES.len() + 1
            && rows.last() == Some(&completion("breadth", source)),
        "incomplete breadth phases or wrong build identity"
    );
    static EXPECTED: OnceLock<[u64; 3]> = OnceLock::new();
    let [old_digest, first_digest, final_digest] =
        *EXPECTED.get_or_init(|| [133, 134, 135].map(breadth_digest));
    let source_bytes = number(&rows[0], "file_bytes")?;
    let compact = number(&rows[3], "file_bytes")?;
    let appended = number(&rows[7], "file_bytes")?;
    let retried = number(&rows[8], "file_bytes")?;
    ensure!(
        (64 * MIB - 4 * MIB + 1..=64 * MIB).contains(&source_bytes)
            && (1..source_bytes).contains(&compact)
            && (compact + 4 * MIB..64 * MIB).contains(&appended)
            && appended - compact > 64 * MIB - appended
            && (64 * MIB - appended).is_multiple_of(4096)
            && (appended + 1..=64 * MIB).contains(&retried),
        "bad breadth source, compacted or appended image size"
    );
    let last_fit = compact + (64 * MIB - appended);
    for (index, (row, phase)) in rows.iter().zip(BREADTH_PHASES).enumerate() {
        ensure!(row["phase"] == phase, "wrong breadth phase: {phase}");
        if phase == "overlapping_drafts" {
            let draft_live = number(row, "draft_live_bytes")?;
            let reading = number(row, "reader_ns")?;
            ensure!(
                row["digest"] == old_digest
                    && row["drafts"] == 3
                    && row["writes_per_draft"] == 1024
                    && (1..=CORE).contains(&draft_live)
                    && draft_live > number(row, "baseline_live_bytes")?
                    && (1..=reading).contains(&number(row, "acquire_ns")?)
                    && number(row, "first_ns")? >= reading
                    && number(row, "conflict_ns")? >= reading,
                "wrong reader state or missing draft overlap"
            );
            continue;
        }
        let (bytes, witness, revision, digest) = match phase {
            "concurrent_limit" => (appended, None, 134, first_digest),
            "concurrent_retry" | "concurrent_reopen" => (retried, None, 135, final_digest),
            "acknowledged" | "witness_through_checksum" => {
                (appended, Some(true), 134, first_digest)
            }
            "slot_drop" | "slot_before_checksum" => (appended, Some(true), 133, old_digest),
            "witness_drop" | "slot_through_checksum" | "witness_before_checksum" => {
                (appended, Some(false), 134, first_digest)
            }
            "append_torn" => (compact + 4096, Some(true), 133, old_digest),
            "tail_before_fit" => (last_fit - 1, Some(true), 133, old_digest),
            "tail_exact_fit" => (last_fit, Some(true), 133, old_digest),
            "tail_limit_rejected" => (last_fit + 1, Some(true), 133, old_digest),
            "tail_before_recovered" | "tail_exact_recovered" => {
                (64 * MIB, Some(false), 134, first_digest)
            }
            "tail_compact_retry" => (appended, Some(true), 134, first_digest),
            _ => (
                if index < 3 { source_bytes } else { compact },
                None,
                133,
                old_digest,
            ),
        };
        ensure!(
            row["revision"] == revision
                && row["roots"] == 64
                && row["width"] == 4096
                && row["depth"] == 64
                && row["digest"] == digest
                && row["file_bytes"] == bytes
                && row.get("inspected_witness") == Some(&json!(witness))
                && (1..=CORE).contains(&number(row, "core_peak_bytes")?)
                && number(row, "rss_kib")? > 0
                && number(row, "elapsed_ns")? > 0,
            "wrong breadth state or missing measurement: {phase}"
        );
    }
    Ok(())
}

#[cfg(unix)]
pub fn compound_cycles(
    rows: &[Value],
    source: &str,
    isolated: bool,
    seed_bytes: u64,
) -> Result<()> {
    const PHASES: [&str; 7] = [
        "cycle_open",
        "contended_commits",
        "image_limit_rejected",
        "cycle_backup_rejected",
        "cycle_backup",
        "cycle_restore",
        "cycle_compact",
    ];
    let (terminal, events) = rows.split_last().context("missing cycle completion")?;
    ensure!(
        *terminal == completion("cycles", source) && events.len() == 24 * PHASES.len(),
        "incomplete cycle sequence or wrong build identity"
    );
    let mut compacted = seed_bytes;
    let mut before = digests(4, false);
    let (cycles, _) = events.as_chunks::<{ PHASES.len() }>();
    for (index, cycle) in cycles.iter().enumerate() {
        let revision = 212 + 32 * index as u64;
        let seq = 4 + 4 * index as u64;
        let after = digests(seq + 4, false);
        let mut lengths = [0; PHASES.len()];
        for (i, (row, phase)) in cycle.iter().zip(PHASES).enumerate() {
            let advance = u64::from(i != 0);
            let bytes = state_at(
                row,
                phase,
                revision + 32 * advance,
                seq + 4 * advance,
                false,
                60 * MIB,
                if i == 0 { before } else { after },
            )?;
            lengths[i] = bytes;
            let detail = &row["detail"];
            match phase {
                "cycle_open" => ensure!(
                    *detail == json!({"cycle": index + 1}) && compacted == bytes,
                    "cycle did not resume the compacted file"
                ),
                "contended_commits" => {
                    contention_samples(detail)?;
                    ensure!(
                        bytes > 64 * MIB * 96 / 100 && bytes > compacted,
                        "workload did not reach the image cap"
                    );
                }
                "image_limit_rejected" => ensure!(
                    bytes == lengths[1]
                        && *detail == json!({"error":"Limit","new_payload_bytes":4*MIB}),
                    "wrong image-limit rejection"
                ),
                _ => {
                    let mut expected = if phase == "cycle_backup_rejected" {
                        ensure!(bytes == lengths[1], "wrong backup-budget rejection");
                        json!({"copy_budget":CORE,"error":"Limit"})
                    } else {
                        ensure!(bytes < lengths[1], "maintenance did not reclaim space");
                        json!({"copy_budget":256*MIB})
                    };
                    if isolated {
                        let peak = number(detail, "maintenance_peak_rss_bytes")?;
                        ensure!(peak > 0, "missing maintenance peak RSS");
                        expected["maintenance_peak_rss_bytes"] = json!(peak);
                    }
                    ensure!(*detail == expected, "wrong maintenance detail");
                }
            }
        }
        ensure!(
            lengths[4] == lengths[5] && lengths[4] == lengths[6],
            "backup, restore and compaction lengths disagree"
        );
        compacted = lengths[6];
        before = after;
    }
    Ok(())
}

/// The finite single-lane resource driver emits telemetry plus an independent
/// digest of the application payloads. Check its order and each root's contents.
#[cfg(unix)]
pub fn envelope(rows: &[Value]) -> Result<()> {
    const IMAGE: u64 = 64 * MIB;
    const PAYLOAD: u64 = 896 * 1024;
    const PHASE_COUNT: usize = 20;
    #[derive(Clone, Copy)]
    enum Retained {
        Released = 0,
        First = 1,
        Large = 8,
        Pinned = 64,
    }
    ensure!(
        rows.len() == PHASE_COUNT + 1 && rows.last() == Some(&json!({"complete":true,"cases":4})),
        "incomplete resource phase set"
    );
    let natural = &rows[12];
    let count = number(&natural["detail"], "accepted_keys")?;
    ensure!(
        (8..80).contains(&count) && integers(&natural["detail"]["commit_ns"], count as usize),
        "invalid natural image-limit samples"
    );

    // A valid digest of a different phase is not evidence for this one.
    // Each retained snapshot or release advances the database revision.
    let pinned = ("nested", 129, Retained::Pinned);
    let released = ("nested", 193, Retained::Released);
    let boundary = ("nested", 130, Retained::Pinned);
    let large = ("large", 1 + count + 8, Retained::Large);
    let phases: [_; PHASE_COUNT] = [
        ("nested_first_root", ("nested", 3, Retained::First)),
        ("nested_64_roots", pinned),
        ("nested_reopen", pinned),
        ("nested_reopen", pinned),
        ("nested_reopen", pinned),
        ("draft_pressure", pinned),
        ("core_limit_rejected", pinned),
        ("drafts_released_admission_recovers", pinned),
        ("pins_released_admission_recovers", released),
        ("pins_released_reopen_reclaims_cache", released),
        ("synthetic_exact_image_boundary", boundary),
        ("synthetic_compact_reopens_admission", boundary),
        ("reachable_natural_image_limit", large),
        ("reachable_reopen", large),
        ("reachable_reopen", large),
        ("reachable_reopen", large),
        ("reachable_backup", large),
        ("reachable_restore", large),
        ("reachable_compact", large),
        ("bounded_stack_depth64", ("stack", 3, Retained::First)),
    ];
    let mut sizes = [0; PHASE_COUNT];
    let mut live = [0; PHASE_COUNT];
    for (i, (phase, (kind, revision, roots))) in phases.into_iter().enumerate() {
        let row = &rows[i];
        let (current, cap) = if kind == "large" {
            (count, 256 * MIB)
        } else {
            (1, 64 * MIB)
        };
        ensure!(
            row["phase"] == phase
                && row["oracle_kind"] == kind
                && row["revision"] == revision
                && row["retained_count"] == roots as u64
                && row["current_count"] == current,
            "wrong resource phase or snapshot state: {phase}"
        );
        live[i] = number(row, "live_bytes")?;
        let peak = number(row, "peak_bytes")?;
        sizes[i] = number(row, "file_bytes")?;
        ensure!(
            row["cap_bytes"] == cap && live[i] > 0 && live[i] <= peak && peak <= cap,
            "core accounting invalid: {phase}"
        );
        ensure!(
            number(row, "rss_kib")? > 0
                && (1..=IMAGE).contains(&sizes[i])
                && sizes[i].is_multiple_of(4096)
                && row["elapsed_ns"].is_u64(),
            "resource sample invalid: {phase}"
        );
    }
    for field in ["commit_ns", "pin_ns"] {
        ensure!(
            integers(&rows[1]["detail"][field], 64),
            "nested sample count mismatch"
        );
    }
    for base in [1, 12] {
        for sample in 0..3 {
            let i = base + 1 + sample;
            let detail = &rows[i]["detail"];
            ensure!(
                sizes[i] == sizes[base]
                    && detail["sample"] == sample
                    && number(detail, "open_verify_ns")? >= number(&rows[i], "elapsed_ns")?,
                "invalid reopen sample {sample} after {}",
                phases[base].0
            );
        }
    }
    let drafts = number(&rows[5]["detail"], "drafts")?;
    ensure!(
        (1..512).contains(&drafts)
            && rows[6]["detail"]["drafts"] == drafts
            && number(&rows[5]["detail"], "pre_draft_live")? < live[5]
            && number(&rows[6]["detail"], "owned_fillers")? < 2048
            && live[6] * 100 > IMAGE * 95
            && live[7] < live[6] / 2
            && sizes[5..=7].iter().all(|&size| size == sizes[1]),
        "invalid pressure or draft release evidence"
    );
    ensure!(
        live[8] < live[7]
            && live[9] < live[8]
            && sizes[8] == sizes[9]
            && rows[9]["detail"]["before_reopen_live"] == live[8],
        "invalid retained release or cache recovery"
    );
    ensure!(
        sizes[10] == IMAGE
            && rows[10]["detail"]["tail_kind"] == "dense_zero_tail"
            && sizes[11] < IMAGE,
        "synthetic image did not reach and recover from its limit"
    );
    let remaining = IMAGE - sizes[12];
    ensure!(
        remaining < PAYLOAD
            && natural["detail"]["remaining_append_bytes"] == remaining
            && natural["detail"]["reachable_payload_bytes"] == count * PAYLOAD
            && sizes[12..=18].iter().all(|&size| size >= count * PAYLOAD),
        "invalid reachable image accounting"
    );
    ensure!(
        rows[19]["detail"]
            == json!({"requested_stack_bytes":MIB,"valid_depth":64,
            "rejected_wrapper_depth":65,"parser_rejection_limit":63}),
        "invalid stack or parser limits"
    );

    // Recompute the four payload histories only after validating cheap fields.
    let first = fnv([1, 1].into_iter().flat_map(|epoch| payload(epoch, 8192)));
    let all = fnv([64]
        .into_iter()
        .chain(1..=64)
        .flat_map(|epoch| payload(epoch, 8192)));
    let current = fnv(payload(64, 8192));
    let reachable = fnv((1..=count)
        .chain((1..=8).flat_map(|root| 1..=root))
        .flat_map(|epoch| payload(epoch, PAYLOAD)));
    for (row, (phase, (_, _, roots))) in rows.iter().zip(phases) {
        let expected = match roots {
            Retained::Released => current,
            Retained::First => first,
            Retained::Large => reachable,
            Retained::Pinned => all,
        };
        ensure!(
            row["oracle_digest"] == expected,
            "independent byte oracle mismatch: {phase}"
        );
    }
    Ok(())
}

/// Check adapter diagnostics and recovered data against the public operation
/// order. Each failure is followed by a separate reopen and retry checker.
#[cfg(unix)]
pub fn namespace_failures(rows: &[Value], source: &str, macos: bool) -> Result<()> {
    const PROFILE: &str = "namespace-failures";
    let quota = if macos { 69 } else { 122 };
    let schedule = [
        (1, 28, "Exchange", "DiskFull", false, true, false),
        (2, quota, "Sync", "Quota", true, true, false),
        (3, 5, "Sync", "Other", true, true, false),
        (4, 28, "Remove", "DiskFull", true, true, false),
        (5, quota, "Sync", "Quota", true, false, false),
        (6, 5, "Sync", "Other", true, false, false),
        (1, 5, "Exchange", "Other", true, true, false),
        (1, 13, "Exchange", "Permission", false, true, true),
        (4, 13, "Remove", "Permission", true, true, true),
    ];
    ensure!(
        rows.len() == 2 + 3 * schedule.len() + 2
            && rows.last() == Some(&completion(PROFILE, source))
            && rows[1] == json!({"disabled_injection_rejected":true,"calibrated_calls":6}),
        "incomplete namespace reports or missing injector control"
    );
    let fresh = json!({"fresh_process":true});
    state(&rows[0], "namespace_control", 212, false, Some(63_074_304))?;
    ensure!(
        rows[0]["detail"] == fresh,
        "missing fresh namespace control"
    );
    for (
        (index, (calls, raw, operation, category, exchanged, orphan, kernel)),
        [fail, reopen, retry],
    ) in schedule
        .into_iter()
        .enumerate()
        .zip(rows[2..].as_chunks::<3>().0)
    {
        let mode = index + 1;
        ensure!(
            *fail
                == json!({"mode":mode,"calls":calls,
                "raw":raw,"operation":operation,"category":category,
                "error":"OutcomeUnknown","exchanged":exchanged,"orphan":orphan,"kernel_denial":kernel}),
            "namespace diagnostic mismatch in case {mode}"
        );
        state(
            reopen,
            &format!("namespace_reopen_{mode}"),
            212,
            false,
            Some(if exchanged { 63_074_304 } else { 66_154_496 }),
        )?;
        state(
            retry,
            &format!("namespace_retry_{mode}"),
            212,
            false,
            Some(63_074_304),
        )?;
        ensure!(
            reopen["detail"] == fresh && retry["detail"] == fresh,
            "missing fresh namespace reopen or retry"
        );
    }
    ensure!(
        rows[rows.len() - 2]
            == json!({"cleanup":true,"cases":schedule.len(),"source_unchanged":true}),
        "namespace case cleanup incomplete"
    );
    Ok(())
}

/// Independent schedule/outcome oracle for the injected second failures and
/// the killed native maintenance worker on both sides of selected boundaries.
#[cfg(unix)]
pub fn resilience(rows: &[Value], profile: &str, source: &str) -> Result<()> {
    ensure!(
        rows.len() > 1 && rows.last() == Some(&completion(profile, source)),
        "wrong resilience completion identity"
    );
    let count;
    if matches!(profile, "maintenance-copy" | "maintenance-publish") {
        let publish = profile == "maintenance-publish";
        count = if publish { 16 } else { 36 };
        ensure!(
            rows.len() == 1 + count * 3 + 2,
            "incomplete maintenance cases"
        );
        let fresh = json!({"fresh_process":true});
        state(&rows[0], "control", 212, false, Some(63_074_304))?;
        ensure!(rows[0]["detail"] == fresh, "missing fresh control");
        #[derive(Clone, Copy)]
        enum Occurrence {
            First,
            Middle,
            Last,
        }
        use Occurrence::*;
        let mut schedule = Vec::new();
        if publish {
            schedule.extend((9..17).map(|step| (step, First)));
        } else {
            schedule.extend((0..9).map(|step| (step, First)));
            schedule.extend([(3, Last), (7, Middle), (7, Last)]);
            schedule.extend(
                [1, 5, 6]
                    .into_iter()
                    .flat_map(|step| [(step, Middle), (step, Last)]),
            );
        }
        let mut counts = std::collections::BTreeMap::new();
        let beginnings = schedule
            .into_iter()
            .flat_map(|(step, select)| [false, true].map(|after| (step, select, after)));
        for ((step, selection, after), [boundary, killed, retried]) in
            beginnings.zip(rows[1..].as_chunks::<3>().0)
        {
            let observed = number(boundary, "count")?;
            ensure!(
                boundary["step"] == step && observed > 0,
                "wrong boundary/count"
            );
            if matches!(step, 3 | 7) {
                ensure!(
                    observed == if step == 3 { 2 } else { 3 },
                    "missing durability barrier"
                );
            }
            ensure!(
                *counts.entry(step).or_insert(observed) == observed,
                "inconsistent calibration count"
            );
            // Metadata copying and each publication action execute once.
            // Repeating a barrier could leave a second cut untested.
            if step >= 8 {
                ensure!(observed == 1, "repeated metadata or publication action");
            }
            let chosen = match selection {
                First => 0,
                Middle => observed / 2,
                Last => observed - 1,
            };
            ensure!(
                boundary["occurrence"] == chosen
                    && (matches!(selection, First)
                        || observed > if matches!(step, 3 | 7) { 1 } else { 2 }),
                "wrong sampled large-I/O occurrence"
            );
            let name = format!(
                "s{step}_n{chosen}_{}",
                if after { "after" } else { "before" }
            );
            let exchanged = step > 11 || (step == 11 && after);
            ensure!(
                boundary["after"] == after
                    && boundary["boundary"] == name
                    && boundary["signal"] == 9
                    && boundary["exchanged"] == exchanged,
                "missing kill/exchange evidence"
            );
            // The private case has one extra name from target creation
            // through exchange until removal of the old file (step 14).
            let scratch = (4..14).contains(&step) || (step == 14 && !after);
            ensure!(
                number(boundary, "orphans")? == u64::from(scratch),
                "wrong scratch file count at {name}"
            );
            state(
                killed,
                &format!("killed_{name}"),
                212,
                false,
                Some(if exchanged { 63_074_304 } else { 66_154_496 }),
            )?;
            state(
                retried,
                &format!("retried_{name}"),
                212,
                false,
                Some(63_074_304),
            )?;
            ensure!(
                killed["detail"] == fresh && retried["detail"] == fresh,
                "not checked by fresh processes"
            );
        }
    } else {
        let initial = profile
            .strip_prefix("recovery-")
            .context("unknown resilience profile")?
            .parse::<u64>()?;
        ensure!(
            initial <= 5 && profile == format!("recovery-{initial}"),
            "unknown recovery profile"
        );
        count = 18;
        ensure!(rows.len() == count * 2 + 2, "incomplete recovery cases");
        let schedule = (0..9u64).flat_map(|second| [false, true].map(|persist| (second, persist)));
        for ((second, persist), [recovered, retried]) in schedule.zip(rows.as_chunks::<2>().0) {
            let survives = initial >= 3 || (initial == 2 && (persist || (3..=7).contains(&second)));
            let revision = 212 + u64::from(survives);
            let name = format!(
                "i{initial}_f{second}_{}",
                if persist { "persist" } else { "drop" }
            );
            state(
                recovered,
                &format!("recovered_{name}"),
                revision,
                survives,
                None,
            )?;
            state(
                retried,
                &format!("retried_{name}"),
                revision + 1,
                true,
                None,
            )?;
            let floor = if initial == 5 { 213 } else { 212 };
            let detail = json!({"initial":initial,"second":second,"persist":persist,"recovery_error":if second==8{"Limit"}else{"Io"},"repeat_error":"Io","acknowledged_floor":floor});
            ensure!(
                recovered["detail"] == detail && revision >= floor,
                "wrong failure/floor"
            );
            ensure!(
                retried["detail"] == json!({"fresh_process":true}),
                "not independently reopened"
            );
        }
    }
    ensure!(
        rows[rows.len() - 2] == json!({"cleanup":true,"cases":count,"source_unchanged":true}),
        "unretired cases or modified source"
    );
    Ok(())
}

#[cfg(all(test, unix))]
pub(crate) mod tests {
    use super::*;
    fn fixtures() -> Value {
        serde_json::from_str(include_str!("../tests/resource-oracles.json")).unwrap()
    }
    #[test]
    fn digest_replays_preserve_the_frozen_independent_oracle() {
        assert_eq!(
            fixed_digests(),
            [
                2395918955545059960,
                10593364300825519773,
                13346994205906133797
            ]
        );
        assert_eq!(digests(0, false)[2], 6765992199539664772);
        // Check both sides of the short-state cache, including the case
        // where only the first writer advances after a retry.
        assert_eq!(digests(4, false)[2], 13642646465732332693);
        assert_eq!(digests(4, true)[2], 2096980158401681248);
        assert_eq!(digests(8, false)[2], 13589872851058492109);
        assert_eq!(digests(8, true)[2], 4417123304909042720);
        assert_eq!(fnv(b"hello".iter().copied()), 0xa430d84680aabd0b);
        assert_eq!(
            fnv([1, 1].into_iter().flat_map(|epoch| payload(epoch, 8192))),
            11582251074155391637
        );
    }

    #[test]
    fn frozen_envelope_rows_reject_semantic_corruption() {
        let rows: Vec<Value> =
            serde_json::from_str(include_str!("../tests/resource-envelope-rows.json")).unwrap();
        envelope(&rows).unwrap();
        for (field, value) in [
            ("oracle_digest", 0),
            ("current_count", 2),
            ("live_bytes", 1_u64 << 40),
            ("retained_count", 63),
        ] {
            let mut corrupt = rows.clone();
            corrupt[1][field] = json!(value);
            assert!(envelope(&corrupt).is_err(), "{field}");
        }
        assert!(envelope(&rows[..rows.len() - 1]).is_err());
    }

    #[test]
    fn envelope_rejects_valid_payloads_from_the_wrong_phase() {
        let rows: Vec<Value> =
            serde_json::from_str(include_str!("../tests/resource-envelope-rows.json")).unwrap();
        for (target, donor) in [(1, 8), (8, 1), (2, 19), (17, 1), (19, 0)] {
            let mut changed = rows.clone();
            for key in [
                "oracle_kind",
                "current_count",
                "retained_count",
                "oracle_digest",
            ] {
                changed[target][key] = rows[donor][key].clone();
            }
            assert!(
                envelope(&changed).is_err(),
                "phase {target} accepted evidence from {donor}"
            );
        }
    }

    #[test]
    fn envelope_binds_recovery_to_revision_budget_and_image_history() {
        let rows: Vec<Value> =
            serde_json::from_str(include_str!("../tests/resource-envelope-rows.json")).unwrap();
        for (index, key, value) in [
            (6, "revision", 130),
            (7, "retained_count", 0),
            (8, "revision", 129),
            (11, "revision", 129),
            (17, "revision", 80),
            (18, "cap_bytes", 512 * MIB),
            (3, "file_bytes", 4096),
            (6, "file_bytes", 4096),
            (10, "file_bytes", 64 * MIB - 4096),
            (11, "file_bytes", 64 * MIB),
            (17, "file_bytes", 4096),
            (19, "cap_bytes", 256 * MIB),
        ] {
            let mut changed = rows.clone();
            changed[index][key] = json!(value);
            assert!(envelope(&changed).is_err(), "phase {index} accepted {key}");
        }
        for (index, key, value) in [
            (3, "sample", 0),
            (6, "drafts", 0),
            (9, "before_reopen_live", 0),
            (12, "reachable_payload_bytes", 0),
            (12, "remaining_append_bytes", 0),
            (14, "open_verify_ns", 0),
            (19, "parser_rejection_limit", 64),
        ] {
            let mut changed = rows.clone();
            changed[index]["detail"][key] = json!(value);
            assert!(envelope(&changed).is_err(), "phase {index} accepted {key}");
        }
    }

    #[test]
    fn envelope_requires_every_sample_and_all_four_digest_histories() {
        let rows: Vec<Value> =
            serde_json::from_str(include_str!("../tests/resource-envelope-rows.json")).unwrap();
        for (index, field) in [
            (12, "accepted_keys"),
            (5, "drafts"),
            (1, "commit_ns"),
            (1, "pin_ns"),
            (4, "sample"),
            (15, "sample"),
        ] {
            let mut bad = rows.clone();
            bad[index]["detail"][field] = Value::Null;
            assert!(
                envelope(&bad).is_err(),
                "phase {index} accepted missing {field}"
            );
        }
        for field in ["live_bytes", "peak_bytes", "file_bytes", "elapsed_ns"] {
            let mut bad = rows.clone();
            bad[19][field] = Value::Null;
            assert!(
                envelope(&bad).is_err(),
                "stack phase accepted missing {field}"
            );
        }
        for index in [8, 11, 17, 19] {
            let mut bad = rows.clone();
            bad[index]["oracle_digest"] = json!(0);
            assert_eq!(
                envelope(&bad).unwrap_err().to_string(),
                format!(
                    "independent byte oracle mismatch: {}",
                    rows[index]["phase"].as_str().unwrap()
                )
            );
        }
    }

    #[test]
    fn breadth_oracle_requires_exact_roots_and_recovery_outcomes() {
        const OLD: u64 = 7_918_828_611_224_877_843;
        const FIRST: u64 = 12_349_113_872_356_617_204;
        const RETRIED: u64 = 11_331_111_483_656_711_877;
        let mut rows: Vec<_> = BREADTH_PHASES
            .iter()
            .enumerate()
            .map(|(i, phase)| {
                let (revision, digest, witness, bytes) = match i {
                    0..3 => (133, OLD, None, 63_574_016),
                    3..6 => (133, OLD, None, 58_523_648),
                    6 => {
                        return json!({
                            "phase":phase,"digest":OLD,"drafts":3,"writes_per_draft":1024,
                            "baseline_live_bytes":79_174_728,"draft_live_bytes":79_862_856,
                        "acquire_ns":1,"reader_ns":12,"first_ns":36,"conflict_ns":21,
                        });
                    }
                    7 => (134, FIRST, None, 62_840_832),
                    8 | 9 => (135, RETRIED, None, 62_967_808),
                    10 | 17 | 23 => (134, FIRST, Some(true), 62_840_832),
                    11 | 14 => (133, OLD, Some(true), 62_840_832),
                    13 => (133, OLD, Some(true), 58_527_744),
                    18 => (133, OLD, Some(true), 62_791_679),
                    20 => (133, OLD, Some(true), 62_791_680),
                    22 => (133, OLD, Some(true), 62_791_681),
                    19 | 21 => (134, FIRST, Some(false), 64 * MIB),
                    _ => (134, FIRST, Some(false), 62_840_832),
                };
                json!({
                    "phase":phase,"revision":revision,"roots":64,
                    "width":4096,"depth":64,"digest":digest,"file_bytes":bytes,
                    "elapsed_ns":1,"core_peak_bytes":1,"rss_kib":1,
                    "inspected_witness":witness
                })
            })
            .collect();
        rows.push(completion("breadth", "fixture"));
        compound_breadth(&rows, "fixture").unwrap();
        for (i, field) in [
            (0, "file_bytes"),
            (3, "file_bytes"),
            (7, "file_bytes"),
            (8, "file_bytes"),
            (6, "draft_live_bytes"),
            (6, "reader_ns"),
        ] {
            let mut bad = rows.clone();
            bad[i][field] = Value::Null;
            assert_eq!(
                compound_breadth(&bad, "fixture").unwrap_err().to_string(),
                format!("non-integer or missing {field}")
            );
        }
        assert!(compound_breadth(&rows[1..], "fixture").is_err());
        assert!(compound_breadth(&rows, "different-build").is_err());
        for (index, field, replacement) in [
            (1, "file_bytes", json!(63_574_017)),
            (3, "roots", json!(63)),
            (4, "depth", json!(63)),
            (5, "digest", json!(0)),
            (6, "drafts", json!(2)),
            (6, "acquire_ns", json!(13)),
            (6, "conflict_ns", json!(11)),
            (6, "baseline_live_bytes", json!(u64::MAX)),
            (9, "revision", json!(134)),
            (13, "file_bytes", json!(58_523_648)),
            (14, "revision", json!(134)),
            (16, "inspected_witness", json!(true)),
            (18, "file_bytes", json!(62_791_680)),
            (19, "file_bytes", json!(64 * MIB - 1)),
            (21, "inspected_witness", json!(true)),
            (22, "revision", json!(134)),
            (23, "digest", json!(OLD)),
        ] {
            let mut bad = rows.clone();
            bad[index][field] = replacement;
            assert!(compound_breadth(&bad, "fixture").is_err(), "{field}");
        }
    }

    pub(crate) fn sustained_fixture() -> Vec<Value> {
        let mut rows = vec![json!({"phase":"sustained_seed","revision":133,
                "digest":7_918_828_611_224_877_843u64,"file_bytes":58_523_648})];
        for cycle in 1..=8u64 {
            let start = 133 + (cycle - 1) * 48;
            let before = 16 * (cycle - 1);
            let after = before + 16;
            let writers: Vec<_> = (0..3)
                .map(|writer| {
                    (1..=16)
                        .map(|i| [start + writer * 16 + i, 11])
                        .collect::<Vec<_>>()
                })
                .collect();
            let reader = [
                [start, 13, before, before, before],
                [start + 1, 0, before + 1, before, before],
                [start + 1, 9, before + 1, before, before],
                [start + 48, 8, after, after, after],
            ];
            rows.push(json!({
                "phase":"sustained_cycle","cycle":cycle,"revision":start+48,"digest":sustained_digest(cycle),
                "file_bytes":if cycle==1 {64_618_496} else {64_749_568},
                "compact_bytes":58_654_720,"core_peak_bytes":CORE,
                "workload_ns":176,"maintenance_ns":19,"reopen_ns":16,"writers":writers,"readers":([reader;4]),
            }));
        }
        rows.push(completion("breadth-sustained", "sample"));
        rows
    }

    #[test]
    fn sequential_lane_samples_must_fit_the_cycle() {
        let check = |rows: &[Value]| sustained_breadth(rows, "sample", BreadthSchedule::default());
        let mut rows = sustained_fixture();
        // Each writer spends exactly 176 ns across 16 commits. Independent
        // lanes may overlap, including the four readers.
        rows[8]["readers"][3][3][1] = json!(154);
        check(&rows).unwrap();
        for (field, lane, sample) in [("writers", 2, 15), ("readers", 3, 3)] {
            let mut bad = rows.clone();
            let duration = &mut bad[8][field][lane][sample][1];
            *duration = json!(duration.as_u64().unwrap() + 1);
            assert!(check(&bad).is_err(), "{field} exceeds wall by one tick");
            bad[8]["workload_ns"] = json!(u64::MAX);
            bad[8][field][lane][sample][1] = json!(u64::MAX);
            assert!(check(&bad).is_err(), "{field} accumulated time wrapped");
        }
    }

    #[test]
    fn sustained_breadth_replays_reader_states_from_writer_receipts() {
        let rows = sustained_fixture();
        let paced = BreadthSchedule::default();
        let (summary, _) = sustained_breadth(&rows, "sample", paced).unwrap();
        assert_eq!(summary["commits"]["count"], 384);
        assert_eq!(summary["intermediate_revisions"], 8);
        assert!(summary.get("arrivals").is_none());
        assert!(summary.get("writer_arrivals").is_none());
        assert_eq!(summary["snapshot_acquisition"]["count"], 96);
        assert_eq!(summary["snapshot_acquisition"]["zero_ticks"], 32);
        assert_eq!(summary["snapshot_acquisition"]["p99_ns"], 9);
        assert_eq!(summary["revision_transition_acquisition"]["count"], 64);
        assert_eq!(summary["revision_transition_acquisition"]["p99_ns"], 8);
        assert!(sustained_breadth(&rows[..9], "sample", paced).is_err());

        let mut bad = rows.clone();
        bad[1]["readers"][0][1][2] = json!(0);
        assert!(sustained_breadth(&bad, "sample", paced).is_err());
        bad = rows.clone();
        bad[8]["writers"][0][0][0] = bad[8]["writers"][1][0][0].clone();
        assert!(sustained_breadth(&bad, "sample", paced).is_err());
        bad = rows.clone();
        for reader in bad[1]["readers"].as_array_mut().unwrap() {
            reader.as_array_mut().unwrap().drain(1..3);
        }
        assert!(sustained_breadth(&bad, "sample", paced).is_err());

        let mut incomplete = rows;
        for lane in incomplete[1]["readers"].as_array_mut().unwrap() {
            for sample in lane.as_array_mut().unwrap() {
                sample.as_array_mut().unwrap().extend([json!(0), json!(0)]);
            }
        }
        incomplete[9] = completion("breadth-arrivals", "sample");
        incomplete[0]["arrival_period_us"] = json!(500);
        incomplete[0]["acquisition_origin"] = json!("request_start");
        incomplete[0]["arrivals_per_lane"] = json!(1536);
        let default_rate = BreadthSchedule {
            reader_period_us: Some(500),
            ..paced
        };
        let fast = BreadthSchedule {
            reader_period_us: Some(250),
            ..paced
        };
        let error = sustained_breadth(&incomplete, "sample", default_rate).unwrap_err();
        assert_eq!(
            error.to_string(),
            "scheduled requests missing or duplicated"
        );
        let wrong_rate = sustained_breadth(&incomplete, "sample", fast).unwrap_err();
        assert_eq!(
            wrong_rate.to_string(),
            "invalid sustained breadth seed or arrival schedule"
        );
        incomplete[0]["arrival_period_us"] = json!(250);
        let wrong_count = sustained_breadth(&incomplete, "sample", fast).unwrap_err();
        assert_eq!(
            wrong_count.to_string(),
            "invalid sustained breadth seed or arrival schedule"
        );
    }

    #[test]
    fn extended_schedule_binds_cycles_and_bounds_total_samples() {
        let schedule = |period, cycles| BreadthSchedule {
            reader_period_us: Some(period),
            writer_period_us: Some(8_000),
            cycles: Some(cycles),
        };
        for (period, max) in [(250, 8), (500, 16), (1_000, 32)] {
            assert!(schedule(period, max).validate().is_ok());
            assert!(schedule(period, max + 1).validate().is_err());
        }
        for cycles in [0, 7, u64::MAX] {
            assert!(schedule(1_000, cycles).validate().is_err());
        }
        let mut missing = schedule(1_000, 8);
        missing.writer_period_us = None;
        assert!(missing.validate().is_err());
        let (mut rows, default) = scheduled_fixture();
        let explicit = schedule(1_000, 8);
        assert!(sustained_breadth(&rows, "sample", explicit).is_err());
        rows[0]["cycles"] = json!(8);
        sustained_breadth(&rows, "sample", explicit).unwrap();
        assert!(sustained_breadth(&rows, "sample", default).is_err());
        rows[0]["cycles"] = json!(32);
        assert!(sustained_breadth(&rows, "sample", schedule(1_000, 32)).is_err());
    }

    fn scheduled_fixture() -> (Vec<Value>, BreadthSchedule) {
        let schedule = BreadthSchedule {
            reader_period_us: Some(1_000),
            writer_period_us: Some(8_000),
            cycles: None,
        };
        let mut rows = sustained_fixture();
        rows[0]["arrival_period_us"] = json!(1_000);
        rows[0]["acquisition_origin"] = json!("request_start");
        rows[0]["arrivals_per_lane"] = json!(768);
        rows[0]["writer_period_us"] = json!(8_000);
        rows[0]["writes_per_lane"] = json!(16);
        rows[9] = completion("breadth-arrivals", "sample");
        for (index, row) in rows[1..9].iter_mut().enumerate() {
            let index = index as u64;
            let start = 133 + index * 48;
            let writers: Vec<Vec<[u64; 4]>> = (0..3)
                .map(|actor| {
                    (0..16)
                        .map(|seq| {
                            let began = seq * 17_000_000;
                            [
                                start + 3 * seq + actor + 1,
                                began,
                                began + 2,
                                began + 17_000_000,
                            ]
                        })
                        .collect()
                })
                .collect();
            let reader: Vec<[u64; 7]> = (0..768)
                .map(|seq| {
                    let began = seq * 1_000_000;
                    let completed = (began / 17_000_000).min(16);
                    let value = 16 * index + completed;
                    [
                        start + completed * 3,
                        50,
                        value,
                        value,
                        value,
                        began,
                        began + 100,
                    ]
                })
                .collect();
            row["workload_ns"] = json!(768_000_000);
            row["writers"] = json!(writers);
            row["readers"] = json!([reader.clone(), reader.clone(), reader.clone(), reader]);
        }
        (rows, schedule)
    }

    #[test]
    fn value_scan_cannot_extend_the_snapshot_acquisition_window() {
        let (mut rows, schedule) = scheduled_fixture();
        // The first lane finishes its scan last but acquires revision 136
        // first. Its 50 ns acquisition bounds publication for all four lanes.
        for lane in 0..4 {
            rows[1]["readers"][lane][16] = json!([136, 100, 1, 1, 1, 16_000_000, 16_000_100]);
        }
        rows[1]["readers"][0][16] = json!([136, 50, 1, 1, 1, 16_000_000, 16_900_000]);
        rows[1]["writers"][0][0][2] = json!(16_000_050);
        sustained_breadth(&rows, "sample", schedule).unwrap();
        rows[1]["writers"][0][0][2] = json!(16_000_051);
        assert!(
            sustained_breadth(&rows, "sample", schedule)
                .unwrap_err()
                .to_string()
                .contains("reader timing disagrees")
        );
    }

    #[test]
    fn scheduled_history_requires_one_publication_order_across_lanes() {
        let (rows, schedule) = scheduled_fixture();
        let reject = |history: &[Value]| {
            let err = sustained_breadth(history, "sample", schedule).unwrap_err();
            assert!(err.to_string().contains("writer publication"), "{err}");
        };

        // A reader can acquire exactly when the first of three commits starts.
        // Moving that start one tick later makes the entire prefix impossible.
        let mut early = rows.clone();
        for lane in 0..4 {
            early[1]["readers"][lane][16] = json!([136, 0, 1, 1, 1, 16_000_000, 16_000_100]);
        }
        early[1]["writers"][0][0][2] = json!(16_000_000);
        sustained_breadth(&early, "sample", schedule).unwrap();
        early[1]["writers"][0][0][2] = json!(16_000_001);
        reject(&early);

        // A different lane still sees 133 after this lane finished reading 136.
        let mut stale = rows.clone();
        for i in [15, 16] {
            let began = i * 1_000_000;
            stale[1]["readers"][0][i] = json!([136, 50, 1, 1, 1, began, began + 100]);
        }
        reject(&stale);

        // Revision 135 finishes before 134 can publish, even though no reader
        // sampled either intermediate state.
        let mut reversed = rows;
        reversed[1]["writers"][0][0][2] = json!(16_999_999);
        reversed[1]["writers"][1][0][3] = json!(16_999_998);
        reject(&reversed);
    }

    #[test]
    fn scheduled_writers_charge_the_queue_and_bind_reader_times_to_commits() {
        let (rows, schedule) = scheduled_fixture();
        let (summary, _) = sustained_breadth(&rows, "sample", schedule).unwrap();
        assert_eq!(summary["arrivals"]["response"]["count"], 24_576);
        assert_eq!(summary["snapshot_acquisition"]["count"], 24_576);
        assert_eq!(summary["revision_transition_acquisition"]["count"], 512);
        assert_eq!(summary["intermediate_revisions"], 120);
        assert_eq!(summary["writer_arrivals"]["service"]["count"], 384);
        assert_eq!(
            summary["writer_arrivals"]["queue_wait"]["p99_ns"],
            135_000_000
        );
        assert_eq!(summary["writer_arrivals"]["draft"]["p99_ns"], 2);
        assert_eq!(summary["commits"]["p99_ns"], 16_999_998);
        assert_eq!(
            summary["writer_arrivals"]["completed_after_offered_window"],
            216
        );

        let mut bad = rows.clone();
        bad[0].as_object_mut().unwrap().remove("acquisition_origin");
        assert!(sustained_breadth(&bad, "sample", schedule).is_err());
        bad = rows.clone();
        bad[0]["writer_period_us"] = json!(9_000);
        assert!(sustained_breadth(&bad, "sample", schedule).is_err());
        bad = rows.clone();
        bad[1]["writers"][0][1][1] = json!(16_999_999);
        assert!(
            sustained_breadth(&bad, "sample", schedule)
                .unwrap_err()
                .to_string()
                .contains("overlaps")
        );
        bad = rows.clone();
        // Keep the lane monotone so only the premature observation fails.
        bad[1]["writers"][2][1][2] = json!(33_000_101);
        bad[1]["readers"][0][33] = json!([139, 50, 2, 2, 2, 33_000_000, 33_000_100]);
        assert!(
            sustained_breadth(&bad, "sample", schedule)
                .unwrap_err()
                .to_string()
                .contains("writer publication")
        );
        bad = rows;
        bad[1]["readers"][0][18] = json!([133, 50, 0, 0, 0, 18_000_000, 18_000_100]);
        bad[1]["readers"][0][17] = json!([133, 50, 0, 0, 0, 17_000_000, 17_000_100]);
        assert!(
            sustained_breadth(&bad, "sample", schedule)
                .unwrap_err()
                .to_string()
                .contains("writer publication")
        );
    }

    #[test]
    fn arrival_periods_change_counts_and_keep_the_offered_window() {
        for (period_us, count) in [(250, 3072), (500, 1536), (1_000, 768)] {
            assert_eq!(arrivals_per_lane(period_us).unwrap(), count);
            let period_ns = period_us * 1_000;
            let mut timings = ArrivalTimings::new(period_us, count);
            let prior = period_ns + 7;
            timings.record(0, 0, 1, 0, prior, 768_000_000).unwrap();
            timings
                .record(1, prior, 1, prior + 3, prior + 20, 768_000_000)
                .unwrap();
            assert_eq!(timings.queue, [0, 7]);
            assert_eq!(timings.dispatch, [0, 3]);
            assert_eq!(timings.response, [prior, 27]);
            timings
                .record(
                    count - 1,
                    prior + 20,
                    1,
                    768_000_000 - period_ns,
                    768_000_000,
                    768_000_000,
                )
                .unwrap();
            assert_eq!(timings.drained, 1);
        }
        for invalid in [0, 249, 251, 1_001, u64::MAX] {
            assert!(arrivals_per_lane(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn fixed_arrival_clock_charges_queueing_and_dispatch_to_original_deadline() {
        let period_ns = DEFAULT_ARRIVAL_PERIOD_US * 1_000;
        let mut timings = ArrivalTimings::new(DEFAULT_ARRIVAL_PERIOD_US, 1536);
        timings.record(0, 0, 0, 5, 1_000_000, 1_000_100).unwrap();
        timings
            .record(1, 1_000_000, 2, 1_000_010, 1_000_030, 1_000_100)
            .unwrap();
        assert_eq!(timings.queue, [0, 500_000]);
        assert_eq!(timings.dispatch, [5, 10]);
        assert_eq!(timings.service, [999_995, 20]);
        assert_eq!(timings.response, [1_000_000, 500_030]);
        assert!(
            timings
                .record(2, 1_000_030, 1, 1_000_029, 1_000_040, 2_000_000)
                .is_err()
        );
        assert!(
            timings
                .record(3, 1_000_030, 1, 1_000_040, 1_000_050, 2_000_000)
                .is_err()
        );
        assert!(
            timings
                .record(2, 1_000_030, 20, 1_000_040, 1_000_050, 2_000_000)
                .is_err()
        );
        assert!(
            timings
                .record(2, 1_000_030, 1, 1_000_040, 1_000_050, 1_000_049)
                .is_err()
        );
        assert!(
            timings
                .record(2, 1_000_030, 1, 1_000_050, 1_000_040, 2_000_000)
                .is_err()
        );
        assert_eq!(timings.response.len(), 2);
        let offered = ARRIVAL_WINDOW_US * 1_000;
        timings
            .record(
                arrivals_per_lane(DEFAULT_ARRIVAL_PERIOD_US).unwrap() - 1,
                0,
                1,
                offered - period_ns,
                offered,
                offered,
            )
            .unwrap();
        assert_eq!(timings.summary()["completed_after_offered_window"], 1);
    }

    #[test]
    fn compound_cycle_oracle_rejects_missing_work_and_stale_files() {
        let mut rows = Vec::new();
        let phases = [
            ("cycle_open", 61 * MIB, json!({})),
            (
                "contended_commits",
                63 * MIB,
                json!({
                    "writers":8,"rounds":4,"commit_ns":vec![1;32],"reader_ns":vec![1;256]
                }),
            ),
            (
                "image_limit_rejected",
                63 * MIB,
                json!({"error":"Limit","new_payload_bytes":4*MIB}),
            ),
            (
                "cycle_backup_rejected",
                63 * MIB,
                json!({"error":"Limit","copy_budget":CORE}),
            ),
            ("cycle_backup", 61 * MIB, json!({"copy_budget":256*MIB})),
            ("cycle_restore", 61 * MIB, json!({"copy_budget":256*MIB})),
            ("cycle_compact", 61 * MIB, json!({"copy_budget":256*MIB})),
        ];
        for cycle in 1..=24_u64 {
            let before = digests(4 * cycle, false);
            let after = digests(4 * (cycle + 1), false);
            for (index, (phase, bytes, detail)) in phases.iter().enumerate() {
                let completed = cycle - u64::from(index == 0);
                let seq = 4 + 4 * completed;
                let detail = if index == 0 {
                    json!({"cycle":cycle})
                } else {
                    detail.clone()
                };
                rows.push(json!({
                    "phase":phase,"revision":212+32*completed,"seq":seq,"changed":false,
                    "roots":64,"digests":if index == 0 { before } else { after },"live_bytes":1,"peak_bytes":1,
                    "cap_bytes":CORE,"rss_kib":1,"file_bytes":bytes,"elapsed_ns":1,
                    "detail":detail,
                }));
            }
        }
        rows.push(completion("cycles", "fixture"));
        compound_cycles(&rows, "fixture", false, 61 * MIB).unwrap();
        assert!(compound_cycles(&[], "fixture", false, 61 * MIB).is_err());
        assert!(compound_cycles(&rows, "fixture", false, 62 * MIB).is_err());
        assert!(compound_cycles(&rows[1..], "fixture", false, 61 * MIB).is_err());
        assert!(compound_cycles(&rows, "fixture", true, 61 * MIB).is_err());
        for (index, field, value) in [
            (
                1,
                "detail",
                json!({"writers":8,"rounds":4,"commit_ns":vec![1;31],"reader_ns":vec![1;256]}),
            ),
            (2, "file_bytes", json!(62 * MIB)),
            (3, "revision", json!(212)),
            (4, "digests", json!(digests(4, false))),
            (5, "file_bytes", json!(62 * MIB)),
            (7, "file_bytes", json!(62 * MIB)),
            (167, "file_bytes", json!(62 * MIB)),
            (167, "roots", json!(63)),
            (3, "file_bytes", json!(62 * MIB)),
            (0, "detail", json!({"cycle":2})),
            (1, "file_bytes", json!(61 * MIB)),
            (6, "detail", json!({"copy_budget":CORE})),
        ] {
            let mut bad = rows.clone();
            bad[index][field] = value;
            assert!(
                compound_cycles(&bad, "fixture", false, 61 * MIB).is_err(),
                "{index}/{field}"
            );
        }
        for row in rows.iter_mut().take(24 * 7).filter(|row| {
            let phase = row["phase"].as_str().unwrap();
            phase.starts_with("cycle_") && phase != "cycle_open"
        }) {
            row["detail"]["maintenance_peak_rss_bytes"] = json!(1);
        }
        compound_cycles(&rows, "fixture", true, 61 * MIB).unwrap();
        assert!(compound_cycles(&rows, "fixture", false, 61 * MIB).is_err());
        rows[3]["detail"]["maintenance_peak_rss_bytes"] = Value::Null;
        assert!(compound_cycles(&rows, "fixture", true, 61 * MIB).is_err());
        rows[3]["detail"]["maintenance_peak_rss_bytes"] = json!(0);
        assert!(compound_cycles(&rows, "fixture", true, 61 * MIB).is_err());
    }

    #[test]
    fn compound_requires_each_counter_and_the_reported_image_history() {
        let fixture = fixtures();
        let source = fixture["source"].as_str().unwrap();
        let native = fixture["compound"]["native"].as_array().unwrap();
        let faults = fixture["compound"]["faults"].as_array().unwrap();
        assert_eq!(
            compound(native, "unknown", source).unwrap_err().to_string(),
            "unknown compound profile"
        );
        for field in [
            "live_bytes",
            "peak_bytes",
            "cap_bytes",
            "file_bytes",
            "elapsed_ns",
        ] {
            let mut bad = native.clone();
            bad[10][field] = Value::Null;
            assert_eq!(
                compound(&bad, "native", source).unwrap_err().to_string(),
                format!("non-integer or missing {field}")
            );
        }
        for index in 1..11 {
            let mut bad = native.clone();
            bad[index]["file_bytes"] = json!(62 * MIB);
            assert!(compound(&bad, "native", source).is_err(), "image {index}");
        }
        for (start, end, donor) in [(0, 4, 4), (8, 11, 4)] {
            let mut bad = native.clone();
            for row in &mut bad[start..end] {
                row["file_bytes"] = native[donor]["file_bytes"].clone();
            }
            assert!(compound(&bad, "native", source).is_err());
        }
        let mut bad = native.clone();
        bad[4]["detail"]["reader_ns"][255] = json!(false);
        assert!(compound(&bad, "native", source).is_err());
        for i in 0..11 {
            let mut bad = native.clone();
            bad[i]["detail"] = Value::Null;
            assert!(compound(&bad, "native", source).is_err(), "detail {i}");
        }
        let mut bad = faults.clone();
        bad[7]["detail"]["pressure_live_bytes"] = Value::Null;
        assert_eq!(
            compound(&bad, "faults", source).unwrap_err().to_string(),
            "non-integer or missing pressure_live_bytes"
        );
        for (i, row) in faults[..8].iter().enumerate() {
            let mut bad = faults.clone();
            bad[i]["detail"]["error"] = json!("wrong");
            assert!(
                compound(&bad, "faults", source).is_err(),
                "{}",
                row["phase"]
            );
        }
        let mut first = native[4].clone();
        first["roots"] = json!(63);
        assert!(state(&first, "contended_commits", 212, false, None).is_err());
    }

    #[test]
    fn complete_compound_profiles_reject_wrong_counts_bytes_caps_and_outcomes() {
        let fixture = fixtures();
        let source = fixture["source"].as_str().unwrap();
        for profile in ["native", "inspect", "faults"] {
            let rows = fixture["compound"][profile].as_array().unwrap();
            compound(rows, profile, source).unwrap();
            for partial in [&rows[..rows.len() - 1], &rows[1..]] {
                assert!(compound(partial, profile, source).is_err());
            }
            let mut extra = rows.clone();
            extra.push(rows.last().unwrap().clone());
            assert!(compound(&extra, profile, source).is_err());
            let last = rows.len() - 1;
            for (index, key, value) in [
                (0, "digests", json!([0, 0, 0, 0])),
                (0, "revision", json!(0)),
                (0, "roots", json!(63)),
                (0, "peak_bytes", json!(CORE + 1)),
                (0, "file_bytes", json!(1)),
                (0, "elapsed_ns", json!(true)),
                (last, "source_id", json!("wrong")),
                (last, "complete", json!(1)),
                (last, "abi", json!(true)),
            ] {
                let mut bad = rows.clone();
                bad[index][key] = value;
                assert!(compound(&bad, profile, source).is_err(), "{profile}/{key}");
            }
            let details = match profile {
                "native" => vec![
                    (1, "prepare_ns", json!(vec![1; 7])),
                    (4, "commit_ns", json!(vec![1; 31])),
                    (4, "reader_ns", json!(vec![1; 255])),
                    (3, "baseline_live", json!(1)),
                ],
                "faults" => vec![
                    (0, "reopened_revision", json!(0)),
                    (0, "pressure_live_bytes", json!(1)),
                    (0, "pending_drafts", json!(1)),
                    (0, "error", json!("Ok")),
                ],
                _ => vec![],
            };
            for (index, key, value) in details {
                let mut bad = rows.clone();
                bad[index]["detail"][key] = value;
                assert!(compound(&bad, profile, source).is_err(), "{profile}/{key}");
            }
            if profile == "native" {
                for (key, value) in [("live_bytes", CORE / 2), ("file_bytes", 63 * MIB + 4096)] {
                    let mut bad = rows.clone();
                    bad[2][key] = json!(value);
                    assert!(compound(&bad, profile, source).is_err());
                }
            }
        }
    }
    pub(crate) fn namespace_rows() -> Vec<Value> {
        let fixture = fixtures();
        let source = fixture["source"].as_str().unwrap();
        let status = &fixture["resilience"]["maintenance-publish"][0];
        let state = |phase: String, bytes: u64| {
            let mut state = status.clone();
            state["phase"] = json!(phase);
            state["file_bytes"] = json!(bytes);
            state
        };
        let mut rows = vec![
            state("namespace_control".into(), 63_074_304),
            json!({"disabled_injection_rejected":true,"calibrated_calls":6}),
        ];
        for (i, (calls, raw, operation, category, orphan)) in [
            (1, 28, "Exchange", "DiskFull", true),
            (2, 69, "Sync", "Quota", true),
            (3, 5, "Sync", "Other", true),
            (4, 28, "Remove", "DiskFull", true),
            (5, 69, "Sync", "Quota", false),
            (6, 5, "Sync", "Other", false),
            (1, 5, "Exchange", "Other", true),
            (1, 13, "Exchange", "Permission", true),
            (4, 13, "Remove", "Permission", true),
        ]
        .into_iter()
        .enumerate()
        {
            let mode = i + 1;
            let exchanged = !matches!(mode, 1 | 8);
            rows.push(json!({"mode":mode,"calls":calls,
                "raw":raw,"operation":operation,"category":category,
                "error":"OutcomeUnknown","exchanged":exchanged,"orphan":orphan,"kernel_denial":mode >= 8}));
            rows.push(state(
                format!("namespace_reopen_{mode}"),
                if exchanged { 63_074_304 } else { 66_154_496 },
            ));
            rows.push(state(format!("namespace_retry_{mode}"), 63_074_304));
        }
        rows.push(json!({"cleanup":true,"cases":9,"source_unchanged":true}));
        rows.push(completion("namespace-failures", source));
        rows
    }

    #[test]
    fn namespace_oracle_requires_the_native_error_and_both_fresh_checks() {
        let fixture = fixtures();
        let source = fixture["source"].as_str().unwrap();
        let rows = namespace_rows();
        namespace_failures(&rows, source, true).unwrap();
        assert!(namespace_failures(&rows, source, false).is_err());
        let mut linux = rows.clone();
        for index in [5, 14] {
            linux[index]["raw"] = json!(122);
        }
        namespace_failures(&linux, source, false).unwrap();
        assert!(namespace_failures(&linux, source, true).is_err());
        for (row, field, value) in [
            (0, "revision", json!(211)),
            (27, "roots", json!(63)),
            (28, "revision", json!(211)),
            (1, "disabled_injection_rejected", json!(false)),
            (2, "error", json!("Io")),
            (2, "exchanged", json!(true)),
            (3, "file_bytes", json!(63_074_304)),
            (4, "detail", json!({"fresh_process":false})),
            (14, "orphan", json!(true)),
            (20, "calls", json!(7)),
            (23, "kernel_denial", json!(false)),
            (24, "file_bytes", json!(63_074_304)),
            (26, "calls", json!(1)),
            (29, "source_unchanged", json!(false)),
        ] {
            let mut broken = rows.clone();
            broken[row][field] = value;
            assert!(
                namespace_failures(&broken, source, true).is_err(),
                "{field}"
            );
        }
    }

    #[test]
    fn maintenance_requires_one_publication_and_exact_scratch_lifetime() {
        let fixture = fixtures();
        let source = fixture["source"].as_str().unwrap();
        for profile in ["maintenance-copy", "maintenance-publish"] {
            let rows = fixture["resilience"][profile].as_array().unwrap();
            resilience(rows, profile, source).unwrap();
            for i in (1..rows.len() - 2).step_by(3) {
                let mut bad = rows.clone();
                bad[i]["orphans"] = json!(1 - rows[i]["orphans"].as_u64().unwrap());
                assert!(
                    resilience(&bad, profile, source).is_err(),
                    "{}",
                    rows[i]["boundary"]
                );
            }
            // A repeated single-shot operation can have consistent counts on
            // both edges. Checking only for agreement would miss it.
            for step in if profile == "maintenance-copy" {
                8..9
            } else {
                9..17
            } {
                let mut bad = rows.clone();
                for row in bad.iter_mut().filter(|r| r["step"] == step) {
                    row["count"] = json!(2);
                }
                assert!(resilience(&bad, profile, source).is_err(), "step {step}");
            }
        }
    }

    #[test]
    fn resilience_rejects_invalid_controls_and_final_retries() {
        let fixture = fixtures();
        let source = fixture["source"].as_str().unwrap();
        let cases = &fixture["resilience"];
        for label in ["maintenance-copy", "maintenance-publish", "recovery-2"] {
            let rows = cases[label].as_array().unwrap();
            let n = rows.len();
            for i in [0, n - 4, n - 3] {
                let mut bad = rows.clone();
                bad[i]["digests"][3] = json!(0);
                assert!(resilience(&bad, label, source).is_err(), "{label}/{i}");
            }
            if label.starts_with("maintenance-") {
                for field in ["count", "orphans"] {
                    let mut bad = rows.clone();
                    bad[n - 5][field] = Value::Null;
                    assert!(resilience(&bad, label, source).is_err(), "{label}/{field}");
                }
            }
        }
        for (profile, error) in [
            ("2", "unknown resilience profile"),
            ("recovery-x", "invalid digit"),
            ("recovery-02", "unknown recovery profile"),
            ("recovery-6", "unknown recovery profile"),
        ] {
            let mut rows = cases["recovery-2"].as_array().unwrap().clone();
            *rows.last_mut().unwrap() = completion(profile, source);
            let result = resilience(&rows, profile, source).unwrap_err();
            assert!(result.to_string().contains(error), "{profile}: {result}");
        }
    }

    #[test]
    fn complete_resilience_matrix_rejects_omitted_cases_wrong_roots_and_wrong_cut_edges() {
        let fixture = fixtures();
        let source = fixture["source"].as_str().unwrap();
        for (label, rows) in fixture["resilience"].as_object().unwrap() {
            let rows = rows.as_array().unwrap();
            resilience(rows, label, source).unwrap();
            let count = rows.len();
            for partial in [&[][..], &rows[..count - 1], &rows[1..]] {
                assert!(resilience(partial, label, source).is_err());
            }
            let mut bad = rows.clone();
            bad.reverse();
            assert!(resilience(&bad, label, source).is_err());
            let mut extra = rows.clone();
            extra.push(rows.last().unwrap().clone());
            assert!(resilience(&extra, label, source).is_err());
            let maintenance = label.starts_with("maintenance-");
            let index = if maintenance { 2 } else { 0 };
            for (i, key, value) in [
                (count - 1, "source_id", json!("wrong")),
                (count - 1, "features", json!(4.0)),
                (count - 1, "complete", json!(1)),
                (count - 2, "source_unchanged", json!(false)),
                (count - 2, "cases", json!(18.0)),
                (index, "revision", json!(1)),
                (index, "roots", json!(63)),
                (index, "roots", json!(64.0)),
                (index, "seq", json!(4.0)),
                (index, "digests", json!([0, 0, 0, 0])),
                (index, "peak_bytes", json!(CORE + 1)),
            ] {
                let mut bad = rows.clone();
                bad[i][key] = value;
                assert!(resilience(&bad, label, source).is_err(), "{label}/{key}");
            }
            if maintenance {
                for (key, value) in [
                    ("signal", json!(15)),
                    ("exchanged", json!(!rows[1]["exchanged"].as_bool().unwrap())),
                    ("occurrence", json!(100)),
                    ("orphans", json!(2)),
                    ("after", json!(0)),
                ] {
                    let mut bad = rows.clone();
                    bad[1][key] = value;
                    assert!(resilience(&bad, label, source).is_err(), "{label}/{key}");
                }
                let mut bad = rows.clone();
                bad[4]["count"] = json!(11);
                assert!(resilience(&bad, label, source).is_err());
                let mut bad = rows.clone();
                bad[2]["detail"]["fresh_process"] = json!(1);
                assert!(resilience(&bad, label, source).is_err());
            } else {
                for (key, value) in [
                    ("recovery_error", json!("Busy")),
                    ("acknowledged_floor", json!(999)),
                    ("initial", json!(-1)),
                    ("persist", json!(0)),
                ] {
                    let mut bad = rows.clone();
                    bad[0]["detail"][key] = value;
                    assert!(resilience(&bad, label, source).is_err(), "{label}/{key}");
                }
            }
        }
        let pending = fixture["resilience"]["recovery-2"].as_array().unwrap();
        let revisions = pending[..36]
            .iter()
            .step_by(2)
            .map(|r| r["revision"].as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            revisions,
            [
                212, 213, 212, 213, 212, 213, 213, 213, 213, 213, 213, 213, 213, 213, 213, 213,
                212, 213
            ]
        );
        assert!(
            fixture["resilience"]["recovery-5"].as_array().unwrap()[..36]
                .iter()
                .step_by(2)
                .all(|r| r["revision"] == 213)
        );
        assert_eq!(
            fixture["resilience"]["maintenance-publish"][13]["exchanged"],
            false
        );
        assert_eq!(
            fixture["resilience"]["maintenance-publish"][16]["exchanged"],
            true
        );
    }

    #[test]
    fn schedule_errors_precede_trace_decoding() {
        let mut schedule = BreadthSchedule::default();
        assert_eq!(schedule.validate().unwrap(), None);
        schedule.writer_period_us = Some(8_000);
        assert!(schedule.validate().is_err());
        schedule.reader_period_us = Some(251);
        assert!(schedule.validate().is_err());
        schedule.reader_period_us = Some(1_000);
        assert_eq!(schedule.validate().unwrap(), Some(768));
        schedule.cycles = Some(7);
        assert!(
            sustained_breadth(&[], "sample", schedule)
                .unwrap_err()
                .to_string()
                .contains("8 to 32 cycles")
        );
        schedule.cycles = Some(32);
        assert_eq!(schedule.validate().unwrap(), Some(768));
    }

    #[test]
    fn arrival_and_paced_samples_cannot_be_interchanged() {
        let paced = json!({"writers":[[[134,9]]],"readers":[[[134,2,1,0,0]]]});
        let fixed = json!({"writers":[[[134,1,2,11]]],"readers":[[[134,2,1,0,0,3,12]]]});
        assert_eq!(
            sustained_writers(&paced, false).unwrap(),
            [vec![[134, 0, 0, 9]]]
        );
        assert_eq!(
            sustained_writers(&fixed, true).unwrap(),
            [vec![[134, 1, 2, 11]]]
        );
        assert_eq!(
            sustained_readers(&paced, false).unwrap(),
            [vec![[134, 2, 1, 0, 0, 0, 0]]]
        );
        assert_eq!(
            sustained_readers(&fixed, true).unwrap(),
            [vec![[134, 2, 1, 0, 0, 3, 12]]]
        );
        for (row, scheduled) in [(&fixed, false), (&paced, true)] {
            assert!(sustained_writers(row, scheduled).is_err());
            assert!(sustained_readers(row, scheduled).is_err());
        }
    }

    #[test]
    fn cycle_receipt_errors_are_reported_at_the_missing_field() {
        let mut rows = sustained_fixture();
        let check = |rows: &[Value]| sustained_breadth(rows, "sample", BreadthSchedule::default());
        check(&rows).unwrap();
        for field in [
            "file_bytes",
            "compact_bytes",
            "workload_ns",
            "maintenance_ns",
            "reopen_ns",
        ] {
            let saved = rows[1][field].take();
            assert_eq!(
                check(&rows).unwrap_err().to_string(),
                format!("non-integer or missing {field}")
            );
            rows[1][field] = saved;
        }
        for field in ["writers", "readers"] {
            let saved = rows[1][field].take();
            assert!(check(&rows).unwrap_err().is::<serde_json::Error>());
            rows[1][field] = saved;
        }
    }

    #[test]
    fn final_revision_still_has_an_acquisition_deadline() {
        let (mut rows, schedule) = scheduled_fixture();
        // The last publication has a reader deadline even though there
        // is no subsequent writer to constrain it.
        rows[1]["readers"][0][271] = json!([181, 50, 16, 16, 16, 271_000_000, 271_000_100]);
        rows[1]["writers"][2][15][2] = json!(271_000_050);
        sustained_breadth(&rows, "sample", schedule).unwrap();
        rows[1]["writers"][2][15][2] = json!(271_000_051);
        assert!(
            sustained_breadth(&rows, "sample", schedule)
                .unwrap_err()
                .to_string()
                .contains("reader timing disagrees")
        );
    }

    #[test]
    fn fixed_reader_clock_checks_service_even_without_scheduled_writers() {
        let (mut rows, mut schedule) = scheduled_fixture();
        schedule.writer_period_us = None;
        let seed = rows[0].as_object_mut().unwrap();
        seed.remove("writer_period_us");
        seed.remove("writes_per_lane");
        for row in &mut rows[1..9] {
            for lane in row["writers"].as_array_mut().unwrap() {
                for sample in lane.as_array_mut().unwrap() {
                    *sample = json!([sample[0], 10]);
                }
            }
        }
        let (summary, _) = sustained_breadth(&rows, "sample", schedule).unwrap();
        assert!(summary.get("writer_arrivals").is_none());
        assert_eq!(summary["arrivals"]["service"]["count"], 24_576);
        rows[1]["readers"][0][0][1] = json!(101);
        assert_eq!(
            sustained_breadth(&rows, "sample", schedule)
                .unwrap_err()
                .to_string(),
            "timed stage exceeds request service time"
        );
    }
}

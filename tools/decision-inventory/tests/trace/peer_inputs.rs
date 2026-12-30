//! Private, bounded inputs for the example and peer controllers. Leave every
//! inventoried operand, branch and return boundary at its original offset.
pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
    if let Some(source) = model_input(file, src) {
        return Some(source);
    }
    if let Some(source) = super::resource_inputs::monitored(file, src) {
        return Some(source);
    }
    if !cfg!(unix)
        || !matches!(
            file,
            "tools/serialization-scale/src/main.rs"
                | "tools/serialization-scale/examples/cache-forks.rs"
                | "tools/soak/src/main.rs"
                | "tools/resource-envelope/src/main.rs"
                | "tools/resource-envelope/src/breadth_sustained.rs"
                | "tools/resource-envelope/src/compound.rs"
                | "tools/incident-recovery/src/main.rs"
                | "tools/sqlite-baseline/src/arrivals.rs"
                | "xtask/src/study_soak.rs"
                | "apps/weekend-replicate/examples/live_month/native.rs"
        )
    {
        return None;
    }
    let mut out = src.to_owned();
    let mut change = |from: &str, to: &str, n: usize| {
        assert_eq!(out.matches(from).count(), n, "{file} {from}");
        assert!(to.len() <= from.len());
        out = out.replace(from, &format!("{to:width$}", width = from.len()));
    };
    match file {
        "tools/incident-recovery/src/main.rs" => {
            change("std::env::args_os()", "fixture_args()", 1);
        }
        "tools/sqlite-baseline/src/arrivals.rs" => {
            change("self.start.elapsed()", "timer::elapsed(self)", 2);
            change("thread::sleep(delay)", "timer::sleep(delay)", 1);
        }
        "tools/serialization-scale/src/main.rs" => {
            change("std::env::args()", "fixture_args()", 1);
            change("view.scan(", "view.rows(", 1);
            change("db.bytes(", "db.value(", 2);
            change("tx.commit()", "tx.submit()", 1);
            change("measured(\"reopen\",", "resume! (\"reopen\",", 1);
        }
        "tools/serialization-scale/examples/cache-forks.rs" => {
            // Preserve the native seed threshold. This replay only runs the
            // small seed producer and the original measurement and verifier.
            change("BULK: u64 = 65;", "BULK: u64 = 9;", 1);
            change(
                "BULK_BYTES: usize = 888 * 1024;",
                "BULK_BYTES: usize = 128;",
                1,
            );
            change("WIDTH: u64 = 12;", "WIDTH: u64 = 3;", 1);
            change("EPOCHS: u64 = 64;", "EPOCHS: u64 = 3;", 1);
            change("env::args_os()", "argv()", 1);
            change(".get(db.collection_id(2)", ".see(db.collection_id(2)", 1);
            change(
                ".get(db.collection_id(1), &key_bytes)",
                ".see(db.collection_id(1), &key_bytes)",
                1,
            );
            change("value.list_get(index)", "value.get_item(index)", 1);
            change(
                "seed(Path::new(path), shared)",
                "tiny(Path::new(path), shared)",
                1,
            );
            change(r#"cfg!(feature = "probe")"#, "has_probe()", 2);
        }
        "tools/soak/src/main.rs" => {
            change("std::env::args()", "soak::args()", 1);
            change("before.read_exact(", "before.measure(", 1);
            change("value.as_u64().unwrap()", "soak::counter(value)", 1);
            change(
                "tx.commit().unwrap();\n    drop(tx);",
                "end(&mut tx,c,pairs);\n    drop(tx);",
                1,
            );
            change(
                "                                tx.commit().unwrap();",
                "                                put(tx, w, writes);",
                1,
            );
            change("s.get(c, &[writer", "s.see(c, &[writer", 1);
            change("println!(", "note!(", 2);
            change("start.elapsed()", "soak::elapsed()", 3);
            // Reuse the stopwatch slot to select the write count. The
            // full-width eviction starts from eight prepared bookmarks.
            change(
                "let start = Instant::now();",
                "let writes=soak::writes();",
                1,
            );
            change(
                "let mut retained = VecDeque::new();",
                "let mut retained=history(&path);",
                1,
            );
            change("let mut rounds = 0;", "let mut rounds=n();", 1);
            let start = out.find("fn main() {").unwrap();
            let end = out[start..].find("#[cfg(test)]").unwrap() + start;
            let body = &out[start..end];
            assert_eq!(body.matches("WRITES").count(), 8);
            out.replace_range(start..end, &body.replace("WRITES", "writes"));
        }
        "tools/resource-envelope/src/main.rs" => {
            // Keep the parent/child dispatch and command arguments. Neither a
            // real child nor the large worker bodies run from the CLI test.
            change("std::env::args_os()", "sim::args()", 1);
            change("std::env::var_os(", "sim::flag(", 1);
            change("std::env::var(", "sim::id(", 1);
            change("stack_case(dir);", "sim::stack(dir);", 1);
            change("nested_case(dir);", "sim::nested(dir);", 1);
            change("large_case(dir);", "sim::large(dir);", 1);
            change(".status()", ".record()", 1);
            change("snapshot.get(c,", "snapshot.req(c,", 3);
            change(
                "db.retained_snapshot(id).unwrap()",
                "tests_local::required(db, id)",
                3,
            );
            change("match db.bytes(&input)", "match db.fill( &input)", 1);
            change("for _ in 0..512", "for n in 0..512", 1);
            change(
                "let mut draft = db.begin();",
                "let mut draft=step(&db,n);",
                1,
            );
            change("db.bytes(&bytes(key,", "db.bytes(&trial(key,", 1);
            change(", LARGE_BYTES)", ", item_len())", 2);
            change("LARGE_BYTES as u64", "item_len() as u64", 2);
            change(
                "value.list_get(0).unwrap()",
                "tests_local::first(&value)",
                2,
            );
            change("value.as_bytes().unwrap()", "tests_local::leaf(&value)", 2);
            change(
                "Database::create_file(&path, limits(LARGE_CORE))",
                "tests_local::padded(&path, limits(LARGE_CORE))",
                1,
            );
            change(
                ".get(c, &key.to_le_bytes())",
                ".see(c, &key.to_le_bytes())",
                2,
            );
        }
        "tools/resource-envelope/src/breadth_sustained.rs" => {
            // Leave the controller and its serialized output in place. Replay
            // only the sample inputs, using a small retained-marker database.
            change("seed(&db)", "tiny(&db)", 1);
            change("verify(&", "sample(&", 3);
            change("run_cycle(&db", "sim_cycle(&db", 1);
            change("complete(profile)", "observed(profile)", 1);
            change("print!(", "emit!(", 4);
            change("println!(", "emitln!(", 2);
            change("thread::sleep(PACED_DELAY)", "pause(PACED_DELAY)", 1);
            change(
                "snapshot_sample(db, collection, Instant::now()",
                "lane           (db, collection, Instant::now()",
                2,
            );
            // The direct writer test observes a serial execution of every lane.
            // Scope this adjustment to run_cycle, leaving the real Start and
            // separate native synchronization tests unchanged.
            let start = out.find("fn run_cycle<").unwrap();
            let end = out.find("fn completion_paced(").unwrap();
            let mut body = out[start..end].to_owned();
            for (from, to, count) in [
                ("thread::scope(|scope|", "inline(|scope|", 1),
                ("start.wait()", "tick(start)", 2),
                ("WRITES", "BATCH", 2),
                ("draft.put(collection,", "draft.log(collection,", 1),
            ] {
                assert_eq!(body.matches(from).count(), count, "{from}");
                assert!(to.len() <= from.len());
                body = body.replace(from, &format!("{to:width$}", width = from.len()));
            }
            assert!(!body.contains(".wait("));
            assert!(!body.contains("thread::scope"));
            out.replace_range(start..end, &body);
        }

        "tools/resource-envelope/src/compound.rs" => {
            change(
                "tx.put(db.collection_id(3), b\"image-limit\"",
                "tx.add(db.collection_id(3), b\"image-limit\"",
                1,
            );
            change(
                "let args: Vec<_> = std::env::args_os().collect();",
                "use cli::*; let args=cli::args();",
                1,
            );
            change(
                "value.as_bytes().unwrap(),\n            payload(if",
                "tests_local::leaf(&value),\n            payload(if",
                1,
            );
            change(
                ".args([\"maintenance-child\", phase])\n            .output()",
                ".args([\"maintenance-child\", phase])\n            .worker()",
                1,
            );
            // No live threads or blocking waits may run under the private
            // loop controls. Record the calls on a small marker database.
            let start = out.find("fn contended(").unwrap();
            let end = out.find("fn reject_large_commit(").unwrap();
            let mut body = out[start..end].to_owned();
            for (from, to, count) in [
                ("thread::scope(|scope|", "inline(|scope|", 1),
                ("Barrier::new(", "Gate::new(", 3),
                ("row(db, writer, seq)", "tag(db, writer, seq)", 1),
                ("check_cell(", "observe(", 2),
                ("event(", "clock(", 1),
            ] {
                assert_eq!(body.matches(from).count(), count, "{from}");
                assert!(to.len() <= from.len());
                body = body.replace(from, &format!("{to:width$}", width = from.len()));
            }
            assert!(!body.contains("thread::scope"));
            assert!(!body.contains("Barrier::"));
            assert_eq!(body.matches(".wait()").count(), 5);
            out.replace_range(start..end, &body);
            // Keep native seed, storage admissions and copies. The concurrent
            // schedule is exercised separately and must not run under mutation.
            let start = out.find("fn native(dir:").unwrap();
            let end = out.find("fn verify_file_bytes(").unwrap();
            let mut body = out[start..end].to_owned();
            for (from, to, n) in [
                (
                    "Database::create_file(&path, limits(CORE))",
                    "sparse(&path,limits(CORE))",
                    1,
                ),
                ("payload(100 + key, LARGE)", "payload(100 + key, 128)", 1),
                ("&nested(&db, epoch)", "&marker(&db, epoch)", 1),
                ("&rejected, limits(CORE)", "&rejected, limits(LOW)", 1),
                (
                    r#"100663296,\"error\":\"Limit\"}","#,
                    r#"4194304,\"error\":\"Limit\"}","#,
                    1,
                ),
                (
                    "storage::backup_file(&path, destination,",
                    "copy_to(&path, destination,",
                    1,
                ),
                ("storage::restore_file(&backup,", "restore(&backup,", 1),
                ("event(", "stage(", 4),
                ("pressure(&db)", "ready(&db)", 1),
                ("contended(&db, 0)", "sequential(&db)", 1),
                (
                    "reject_large_commit(&db, FINAL, ROUNDS)",
                    "at_capacity(&db, FINAL, ROUNDS)",
                    1,
                ),
                (
                    "Database::compact_file(destination,",
                    "checked_compact(destination,",
                    1,
                ),
            ] {
                assert!(to.len() <= from.len());
                assert_eq!(body.matches(from).count(), n, "{from}");
                body = body.replace(from, &format!("{to:width$}", width = from.len()));
            }
            out.replace_range(start..end, &body);
            // Replay the isolated cycle controller with a private one-row
            // image and independent worker replies. Keep its exact schedule,
            // reopen operations, byte comparisons and retirement in place.
            let start = out.find("fn cycles(dir:").unwrap();
            let end = out.find("fn probe(db:").unwrap();
            let mut body = out[start..end].to_owned();
            for (from, to, n) in [
                ("contended(&db, start_seq)", "sim::write(&db,start_seq)", 1),
                ("reject_large_commit(", "sim::decline(", 1),
                ("maintenance_detail(", "sim::answer(", 2),
                ("verify_file_bytes(", "sim::compare(", 3),
                ("event(", "log(", 3),
            ] {
                assert!(to.len() <= from.len());
                assert_eq!(body.matches(from).count(), n, "{from}");
                body = body.replace(from, &format!("{to:width$}", width = from.len()));
            }
            out.replace_range(start..end, &body);
            // Exercise the same fault schedule on a single retained row.
            // Keep the full-size image verification in its separate fixture.
            let start = out.find("fn faults(dir:").unwrap();
            let end = out.find("fn complete(profile:").unwrap();
            let mut body = out[start..end].to_owned();
            for (from, to, n) in [
                ("CORE", "TINY", 8),
                ("FINAL", "START", 4),
                ("scope.spawn(", "scope.named(", 1),
                ("pending.commit()", "pending.record()", 1),
                (".recv()", ".pull()", 2),
                (
                    "let (send, wait) = mpsc::channel();",
                    "let (send, wait) = send_on_panic();",
                    1,
                ),
                ("verify(", "audit (", 1),
                ("event(", "note (", 1),
            ] {
                assert_eq!(from.len(), to.len());
                assert_eq!(body.matches(from).count(), n, "{from}");
                body = body.replace(from, to);
            }
            out.replace_range(start..end, &body);
        }
        "apps/weekend-replicate/examples/live_month/native.rs" => {
            // Keep enough snapshots for both a dropped acknowledgment and
            // a later successful export without transferring a GiB per mutation.
            change("DAYS: u64 = 30;", "DAYS: u64 = 7;", 1);
            change("ROWS: u8 = 32;", "ROWS: u8 = 3;", 1);
            change("BYTES: usize = 32 * 1024;", "BYTES: usize = 64;", 1);
            change("std::env::args_os()", "sim::args()", 1);
            change("tls::", "sim::", 4);
            change("println!(", "record!(", 4);
        }
        "xtask/src/study_soak.rs" => {
            change("TcpListener::bind(", "sim::endpoint(", 2);
            change("interactive::Session", "study_soak::sim::Job", 1);
            change("session: Session,", "session: Job,", 1);
            change("Session::start(", "Job::start(", 1);
            change("Instant::now()", "sim::clock()", 7);
            change("std::thread::sleep(", "sim::delay(", 2);
            let (body, rest) = out.split_once("pub fn run(").unwrap();
            assert_eq!(body.matches("c.command(").count(), 5);
            out = format!(
                "{}pub fn run({rest}",
                body.replace("c.command(", "c.fixture(")
            );
        }
        _ => unreachable!(),
    }
    assert_eq!(src.len(), out.len());
    Some(out)
}

#[cfg(unix)]
#[test]
fn serial_cycle_records_each_start_without_touching_the_native_clock() {
    let file = "tools/resource-envelope/src/breadth_sustained.rs";
    let src = include_str!("../../../../tools/resource-envelope/src/breadth_sustained.rs");
    let out = adapt(file, src).unwrap();
    let begin = src.find("fn run_cycle<").unwrap();
    let end = src.find("fn completion_paced(").unwrap();
    let clock = src.find("impl Start {").unwrap();
    assert_eq!(&out[clock..begin], &src[clock..begin]);
    let body = &out[begin..end];
    assert_eq!(body.matches("tick(start)").count(), 2);
    assert_eq!(body.matches("scope.spawn").count(), 2);
    assert_eq!(body.matches("worker.join()").count(), 2);
    assert_eq!(body.matches("draft.commit()").count(), 1);
    assert_eq!(body.matches("draft.log(").count(), 1);
    assert!(!body.contains(".wait("));
    assert_eq!(
        src[end..].matches("start.wait()").count(),
        out[end..].matches("start.wait()").count()
    );
    for token in [
        "start.wait()",
        "draft.put(collection,",
        "thread::scope(|scope|",
    ] {
        let changed = src.replacen(token, "changed", 1);
        assert!(std::panic::catch_unwind(|| adapt(file, &changed)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn compound_faults_keep_the_original_schedule_and_bound_both_channels() {
    let file = "tools/resource-envelope/src/compound.rs";
    let src = include_str!("../../../../tools/resource-envelope/src/compound.rs");
    let out = adapt(file, src).unwrap();
    let start = src.find("    let cases = [").unwrap();
    let end = src
        .find("    for (name, fault, crash, error, survives)")
        .unwrap();
    assert_eq!(src[start..end], out[start..end]);
    let detail = out
        .split_once("fn maintenance_detail(")
        .unwrap()
        .1
        .split_once("fn maintenance_child(")
        .unwrap()
        .0;
    assert_eq!(detail.matches(".worker()").count(), 1);
    for method in [".spawn(", ".output(", ".status("] {
        assert!(!detail.contains(method));
    }
    for token in [
        "Barrier::new(WRITERS + 3)",
        "prepared.wait()",
        "pressure(&db)",
        "contended(&db, start_seq)",
        "maintenance_detail(phase, from, path, isolated)",
        "contended(&db, 0)",
        "reject_large_commit(&db, FINAL, ROUNDS)",
        "payload(100 + key, LARGE)",
        "&rejected, limits(CORE)",
        "let (send, wait) = mpsc::channel();",
        "wait.recv()",
        "pending.commit()",
        "scope.spawn(",
        "receive.recv()",
        "verify(&reopened, revision,",
        "CORE * 9 / 10",
        "maintenance-child",
    ] {
        let changed = src.replace(token, "changed");
        assert!(std::panic::catch_unwind(|| adapt(file, &changed)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn peer_transcripts_keep_control_sites_and_reject_changed_boundaries() {
    for (file, src, input) in [
        (
            "tools/serialization-scale/src/main.rs",
            include_str!("../../../../tools/serialization-scale/src/main.rs"),
            "view.scan(",
        ),
        (
            "tools/serialization-scale/src/main.rs",
            include_str!("../../../../tools/serialization-scale/src/main.rs"),
            "tx.commit()",
        ),
        (
            "tools/serialization-scale/src/main.rs",
            include_str!("../../../../tools/serialization-scale/src/main.rs"),
            "measured(\"reopen\",",
        ),
        (
            "tools/serialization-scale/examples/cache-forks.rs",
            include_str!("../../../../tools/serialization-scale/examples/cache-forks.rs"),
            "env::args_os()",
        ),
        (
            "tools/soak/src/main.rs",
            include_str!("../../../../tools/soak/src/main.rs"),
            "std::env::args()",
        ),
        (
            "tools/soak/src/main.rs",
            include_str!("../../../../tools/soak/src/main.rs"),
            "                                tx.commit().unwrap();",
        ),
        (
            "tools/resource-envelope/src/main.rs",
            include_str!("../../../../tools/resource-envelope/src/main.rs"),
            r#".get(c, b"nested")"#,
        ),
        (
            "tools/resource-envelope/src/breadth_sustained.rs",
            include_str!("../../../../tools/resource-envelope/src/breadth_sustained.rs"),
            "run_cycle(&db",
        ),
        (
            "tools/resource-envelope/src/compound.rs",
            include_str!("../../../../tools/resource-envelope/src/compound.rs"),
            "std::env::args_os()",
        ),
        (
            "tools/incident-recovery/src/main.rs",
            include_str!("../../../../tools/incident-recovery/src/main.rs"),
            "std::env::args_os()",
        ),
        (
            "tools/sqlite-baseline/src/arrivals.rs",
            include_str!("../../../../tools/sqlite-baseline/src/arrivals.rs"),
            "thread::sleep(delay)",
        ),
        (
            "apps/weekend-replicate/examples/live_month/native.rs",
            include_str!("../../../../apps/weekend-replicate/examples/live_month/native.rs"),
            "tls::",
        ),
        (
            "xtask/src/study_soak.rs",
            include_str!("../../../../xtask/src/study_soak.rs"),
            "Session::start(",
        ),
    ] {
        let out = adapt(file, src).unwrap();
        if file == "tools/resource-envelope/src/main.rs" {
            let main = out.split_once("fn main() {").unwrap().1;
            assert!(main.contains("weekend_db::version::FEATURES, 0"));
            assert!(main.contains(".record()"));
            for launch in [".status(", ".spawn(", ".output("] {
                assert!(!main.contains(launch));
            }
        }
        for token in ["?", "if ", "for ", "while ", "\n"] {
            assert!(
                src.match_indices(token).eq(out.match_indices(token)),
                "{file}: {token}"
            );
        }
        assert!(!out.contains(input));
        assert!(syn::parse_file(&out).is_ok());
        let changed = src.replacen(input, "stale", 1);
        assert!(std::panic::catch_unwind(|| adapt(file, &changed)).is_err());
    }
}

// Observe calls that the model and the implementation could both omit.
// Keep the arguments, every decision offset and any existing input adapter.
// Real calls are forwarded except for the monthly transport, which uses a
// preconnected pair to avoid binding or dialing any network address.
fn model_calls(file: &str) -> &'static [(&'static str, &'static str, usize)] {
    match file {
        "examples/recovery_scale.rs" => {
            &[("elapsed.sort_unstable()", "elapsed.sort_measured()", 1)]
        }
        "examples/study_progress.rs" | "examples/rust_package/src/main.rs" => &[
            (".set_write_timeout(", ".log_write_timeout(", 1),
            ("    thread::scope(|scope|", "v();thread::scope(|scope|", 1),
        ],
        "examples/crdt_policy_migration.rs" => &[
            (".set_write_timeout(", ".log_write_timeout(", 1),
            (
                "    std::thread::scope(|scope|",
                "v();std::thread::scope(|scope|",
                1,
            ),
        ],
        "tools/monthly_workload.rs" if cfg!(unix) => &[
            (
                "let mut store = open(path);",
                "let mut store = load(path);",
                1,
            ),
            (
                "stream(s: TcpStream) -> TcpStream",
                "stream(s: Socket) -> Socket      ",
                1,
            ),
            (
                "TcpStream::connect_timeout(",
                "link::connect(             ",
                1,
            ),
            ("TcpListener::bind(", "link::bind(       ", 1),
        ],
        "tools/monthly_workload.rs" => &[(
            "let mut store = open(path);",
            "let mut store = load(path);",
            1,
        )],
        "fuzz/src/adversarial.rs" => &[("list.list_set(index,", "list.set_item(index,", 1)],
        "fuzz/src/crash.rs" => &[
            ("clean.trace()", "clean.audit()", 1),
            (
                r#"panic!("commit must have three separate barriers")"#,
                r#"issue!("commit must have three separate barriers")"#,
                1,
            ),
            (
                "calibration.arm(usize::MAX, Fault::Error)",
                "calibration.via(usize::MAX, Fault::Error)",
                1,
            ),
            ("disk.arm(step, fault)", "disk.set(step, fault)", 2),
            (
                "Database::open_on(disk.clone(), limits).err()",
                "recorder::open_on(disk.clone(), limits).err()",
                1,
            ),
        ],
        "fuzz/src/crdt.rs" => &[(
            "verify(&databases[i], i, models[i])",
            "sample(&databases[i], i, models[i])",
            1,
        )],
        "fuzz/src/history.rs" => &[(
            "SimulatedDisk::from_image(&image)",
            "supplied_disk::from_image(&image)",
            1,
        )],
        "fuzz/src/image.rs" => &[("checked_open(&image)", "record_image(&image)", 2)],
        "fuzz/src/registers.rs" => &[("assert_ne!(", "v::ne    !(", 1)],
        "fuzz/src/schedule.rs" => &[
            ("Draft::begin(", "draft::start(", 1),
            ("tx.put(id, &[key]", "tx.set(id, &[key]", 1),
        ],
        "fuzz/src/typed.rs" => &[("Store::open_on(", "audit::open_on(", 1)],
        "fuzz/src/values.rs" => &[("map.map_set(&name,", "map.put_key(&name,", 1)],
        _ => &[],
    }
}

fn model_input(file: &str, src: &str) -> Option<String> {
    let calls = model_calls(file);
    if calls.is_empty() {
        return None;
    }
    let mut out = super::offline_inputs(file, src);
    for &(original, observer, count) in calls {
        assert_eq!(original.len(), observer.len(), "{file} {original}");
        assert_eq!(out.matches(original).count(), count, "{file} {original}");
        out = out.replace(original, observer);
    }
    assert_eq!(out.len(), src.len(), "{file}");
    if calls
        .iter()
        .any(|(original, _, _)| *original == ".set_write_timeout(")
    {
        out.push('\n');
        out.push_str(include_str!("socket_checks.rs"));
    }
    Some(out)
}

#[test]
fn model_observers_preserve_offsets_and_reject_stale_calls() {
    macro_rules! sources {
        ($($path:literal),+) => {
            [$(($path, include_str!(concat!("../../../../", $path)))),+]
        };
    }
    for (file, src) in sources!(
        "examples/recovery_scale.rs",
        "examples/study_progress.rs",
        "examples/crdt_policy_migration.rs",
        "examples/rust_package/src/main.rs",
        "tools/monthly_workload.rs",
        "fuzz/src/adversarial.rs",
        "fuzz/src/crash.rs",
        "fuzz/src/crdt.rs",
        "fuzz/src/history.rs",
        "fuzz/src/image.rs",
        "fuzz/src/registers.rs",
        "fuzz/src/schedule.rs",
        "fuzz/src/typed.rs",
        "fuzz/src/values.rs"
    ) {
        let copy = adapt(file, src).unwrap();
        let prefix = &copy[..src.len()];
        for marker in ["?", "if ", "for ", "thread::scope("] {
            assert!(
                src.match_indices(marker).eq(prefix.match_indices(marker)),
                "{file} {marker}"
            );
        }
        syn::parse_file(&copy).unwrap();
        for &(original, observer, _) in model_calls(file) {
            for (offset, _) in src.match_indices(original) {
                assert!(copy[offset..].starts_with(observer), "{file} {original}");
            }
            let stale = src.replacen(original, "changed", 1);
            assert!(
                std::panic::catch_unwind(|| adapt(file, &stale)).is_err(),
                "{file} {original}"
            );
        }
    }
}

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
            change("s.get(c, &[writer", "s.see(c, &[writer", 1);
            change("println!(", "note!(", 2);
            change("start.elapsed()", "soak::elapsed()", 3);
            // A private run uses two updates per writer. Other tests keep
            // the full production count. The unused stopwatch slot avoids
            // shifting the source addresses of the nested controls.
            change("let start = Instant::now();", "const WRITES:u64=2;", 1);
        }
        "tools/resource-envelope/src/main.rs" => {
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
            change(r#".get(c, b"nested")"#, r#".see(c, b"nested")"#, 2);
            change(
                ".get(c, &key.to_le_bytes())",
                ".see(c, &key.to_le_bytes())",
                3,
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
        }

        "tools/resource-envelope/src/compound.rs" => {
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
            // Exercise the same fault schedule on a single retained row.
            // Keep the full-size image verification in its separate fixture.
            let start = out.find("fn faults(dir:").unwrap();
            let end = out.find("fn complete(profile:").unwrap();
            let mut body = out[start..end].to_owned();
            for (from, to, n) in [
                ("CORE", "TINY", 8),
                ("FINAL", "START", 4),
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
        "let (send, wait) = mpsc::channel();",
        "wait.recv()",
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
// All replacements forward the original operation in the private fixture.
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
        "tools/monthly_workload.rs" => &[(
            "let mut store = open(path);",
            "let mut store = load(path);",
            1,
        )],
        "fuzz/src/adversarial.rs" => &[("list.list_set(index,", "list.set_item(index,", 1)],
        "fuzz/src/crash.rs" => &[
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

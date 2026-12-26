//! Private, bounded inputs for the example and peer controllers. Leave every
//! inventoried operand, branch and return boundary at its original offset.
pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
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
            // Exercise the same fault schedule on a single retained row.
            // Keep the full-size image verification in its separate fixture.
            let start = out.find("fn faults(dir:").unwrap();
            let end = out.find("fn complete(profile:").unwrap();
            let mut body = out[start..end].to_owned();
            for (from, to, n) in [
                ("CORE", "TINY", 8),
                ("FINAL", "START", 4),
                (".recv()", ".pull()", 2),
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
    for token in [
        "wait.recv()",
        "receive.recv()",
        "verify(&reopened, revision,",
        "CORE * 9 / 10",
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

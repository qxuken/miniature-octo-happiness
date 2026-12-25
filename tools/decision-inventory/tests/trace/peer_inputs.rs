//! Private, bounded inputs for the example and peer controllers. Leave every
//! inventoried operand, branch and return boundary at its original offset.
pub(super) fn adapt(file: &str, src: &str) -> Option<String> {
    if !cfg!(unix)
        || !matches!(
            file,
            "tools/resource-envelope/src/breadth_sustained.rs"
                | "tools/resource-envelope/src/compound.rs"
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
fn peer_transcripts_keep_control_sites_and_reject_changed_boundaries() {
    for (file, src, input) in [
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

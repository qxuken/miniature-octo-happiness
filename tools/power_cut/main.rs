//! External controller and native worker for physical power-cut trials.
use std::{
    env,
    error::Error,
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
};
use weekend_db::{
    CollectionId, Database, DatabaseOptions, Limits, ReadOnlyDatabase, Snapshot, Transaction,
    storage::FileCapacity,
};

mod barrier;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn report(line: std::fmt::Arguments<'_>) -> io::Result<()> {
    write_report(&mut io::stdout().lock(), line)
}

fn write_report(output: &mut impl Write, line: std::fmt::Arguments<'_>) -> io::Result<()> {
    writeln!(output, "{line}")?;
    output.flush()
}

fn options() -> DatabaseOptions {
    DatabaseOptions::from(Limits {
        max_live_bytes: 64 << 20,
        ..Limits::default()
    })
    .with_file_capacity(FileCapacity::Unbounded)
}

// Each four operations edit, retain, overwrite, and release. Both edits leave
// permanent sequence keys. The overwritten BLOB survives only in the bookmark.
fn edit(n: u64) -> bool {
    n % 2 == 1
}
fn payload(seed: u64, n: u64) -> Vec<u8> {
    let mut state = seed ^ n.wrapping_mul(0x9e3779b97f4a7c15);
    let mut bytes = vec![0; 32 * 1024];
    for chunk in bytes.as_chunks_mut::<8>().0 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        *chunk = state.to_le_bytes();
    }
    bytes
}

fn init(path: &Path, seed: u64, opts: DatabaseOptions) -> Result<()> {
    let db = Database::create_file_with_options(path, opts)?;
    let c = db.create_collection()?;
    let mut tx = prepare_seed(&db, c, seed)?;
    tx.commit()?;
    Ok(())
}

fn prepare_seed(db: &Database, c: CollectionId, seed: u64) -> weekend_db::Result<Transaction<'_>> {
    let mut tx = db.begin();
    tx.put(c, b"trial", &db.unsigned(seed)?)?;
    Ok(tx)
}

fn prepare_edit(
    db: &Database,
    c: CollectionId,
    seed: u64,
    n: u64,
) -> weekend_db::Result<Transaction<'_>> {
    let mut tx = db.begin();
    tx.put(c, &n.to_be_bytes(), &db.unsigned(n)?)?;
    tx.put(c, b"current", &db.bytes(&payload(seed, n))?)?;
    Ok(tx)
}

fn ack(n: u64, revision: u64, id: u64) -> String {
    format!("ACK {n} {revision} {id}")
}
fn bookmark(n: u64) -> u64 {
    n.div_ceil(4)
}
fn expected_ack(n: u64) -> String {
    ack(n, n + 2, if edit(n) { 0 } else { bookmark(n) })
}

fn worker(path: &Path) -> Result<()> {
    let (store, hook) = barrier::open(path)?;
    let db = Database::open_on_with_options(store, options())?;
    serve(db, hook, io::stdin().lock(), io::stdout())
}

fn serve(
    db: Database,
    hook: barrier::Hook,
    mut input: impl BufRead,
    mut output: impl Write,
) -> Result<()> {
    let c = db.collection_id(1);
    let snapshot = db.snapshot();
    let seed = snapshot
        .get(c, b"trial")?
        .ok_or("missing trial")?
        .as_u64()?;
    if snapshot.revision() != 2 || snapshot.count(c)? != 1 {
        return Err("worker requires a fresh trial".into());
    }
    drop(snapshot);
    let mode = if cfg!(windows) {
        "write-through"
    } else {
        "native"
    };
    write_report(&mut output, format_args!("READY {seed} {mode}"))?;
    let mut buffer = String::new();
    for expected in 1u64.. {
        buffer.clear();
        if input.read_line(&mut buffer)? == 0 {
            break;
        }
        let line = protocol_line(&buffer, "truncated worker request")?;
        let (seq, phase) = line.split_once(' ').ok_or("invalid request")?;
        let n = seq.parse::<u64>()?;
        if n != expected {
            return Err("sequence mismatch".into());
        }
        hook.arm(phase)?;
        let id = if edit(n) {
            let mut tx = prepare_edit(&db, c, seed, n)?;
            tx.commit()?;
            0
        } else if n % 4 == 2 {
            db.retain_snapshot(&db.snapshot())?
        } else {
            db.release_retained(bookmark(n))?;
            bookmark(n)
        };
        hook.finished()?;
        write_report(
            &mut output,
            format_args!("{}", ack(n, db.snapshot().revision(), id)),
        )?;
    }
    Ok(())
}

fn record(file: &mut File, line: &str) -> Result<()> {
    writeln!(file, "{line}")?;
    file.sync_all()?;
    Ok(())
}

fn response(input: &mut impl BufRead) -> Result<String> {
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Err("worker disconnected".into());
    }
    Ok(protocol_line(&line, "truncated worker reply")?.to_owned())
}

fn drive(
    path: &Path,
    seed: u64,
    count: u64,
    cut: &str,
    command: &[std::ffi::OsString],
) -> Result<()> {
    if !(1..=4096).contains(&count) || command.is_empty() {
        return Err("expected 1..4096 steps and a worker command".into());
    }
    barrier::validate(cut)?;
    let mut ledger = OpenOptions::new().write(true).create_new(true).open(path)?;
    record(&mut ledger, &format!("WDB-CUT-1 {seed}"))?;
    let mut child = Command::new(&command[0])
        .args(&command[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = (|| -> Result<()> {
        let mut input = BufReader::new(child.stdout.take().unwrap());
        let mut output = child.stdin.take().unwrap();
        let ready = response(&mut input)?;
        if !["write-through", "native"]
            .iter()
            .any(|mode| ready == format!("READY {seed} {mode}"))
        {
            return Err("wrong trial".into());
        }
        record(&mut ledger, &ready)?;
        for n in 1..=count {
            let phase = if n == count { cut } else { "complete" };
            record(&mut ledger, &format!("SEND {n}"))?;
            writeln!(output, "{n} {phase}")?;
            output.flush()?;
            let reply = response(&mut input)?;
            if matches!(phase, "complete" | "ack") {
                if reply != expected_ack(n) {
                    return Err(format!("unexpected reply: {reply}").into());
                }
                record(&mut ledger, &reply)?;
            } else if reply != format!("BOUNDARY {phase}") {
                return Err(format!("unexpected boundary: {reply}").into());
            }
            if phase != "complete" {
                record(&mut ledger, &format!("CUT {n} {phase}"))?;
                report(format_args!("CUT_READY step={n} phase={phase}"))?;
                // Keep stdin and the exclusive file handle open until external power is cut.
                let mut line = String::new();
                if input.read_line(&mut line)? != 0 {
                    return Err("unexpected response after cut marker".into());
                }
            }
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    result?;
    if cut == "complete" && !status.success() {
        return Err("worker failed".into());
    }
    Ok(())
}

fn ledger(path: &Path) -> Result<(u64, u64, u64, Option<String>)> {
    let data = std::fs::read_to_string(path)?;
    if !data.ends_with('\n') {
        return Err("truncated ledger".into());
    }
    let mut lines = data.lines();
    let seed = lines
        .next()
        .and_then(|s| s.strip_prefix("WDB-CUT-1 "))
        .ok_or("invalid header")?
        .parse()?;
    let ready = lines.next().ok_or("missing worker identity")?;
    if !["write-through", "native"]
        .iter()
        .any(|mode| ready == format!("READY {seed} {mode}"))
    {
        return Err("invalid worker identity".into());
    }
    let (mut sent, mut acknowledged) = (0, 0);
    let mut terminal = None;
    while let Some(line) = lines.next() {
        if sent == acknowledged && sent < 4096 && line == format!("SEND {}", sent + 1) {
            sent += 1;
        } else if sent == acknowledged + 1 && line == expected_ack(sent) {
            acknowledged = sent;
        } else if let Some(phase) = line.strip_prefix(&format!("CUT {sent} ")) {
            barrier::validate(phase)?;
            if sent == 0
                || phase == "complete"
                || (phase == "ack") != (sent == acknowledged)
                || lines.next().is_some()
            {
                return Err("invalid terminal cut".into());
            }
            // Before the slot write the previous root is the only possible root.
            // After the successful third flush the new root must survive, even
            // if the client has not yet observed a return from the API.
            terminal = Some(phase);
            break;
        } else {
            return Err(format!("invalid ledger entry: {line}").into());
        }
    }
    Ok((seed, acknowledged, sent, terminal.map(str::to_owned)))
}

fn check_root(db: &ReadOnlyDatabase, snap: Snapshot<'_>, seed: u64, n: u64) -> Result<()> {
    let c = db.collection_id(1);
    if snap.revision() != n + 2
        || snap.count(c)? != 1 + n.div_ceil(2) as usize + usize::from(n > 0)
        || snap.get(c, b"trial")?.ok_or("missing trial")?.as_u64()? != seed
    {
        return Err("root revision, row count or trial mismatch".into());
    }
    for edit in (1..=n).step_by(2) {
        if snap
            .get(c, &edit.to_be_bytes())?
            .ok_or("missing edit")?
            .as_u64()?
            != edit
        {
            return Err("edit mismatch".into());
        }
    }
    if n > 0 {
        let last = if edit(n) { n } else { n - 1 };
        if snap
            .get(c, b"current")?
            .ok_or("missing payload")?
            .as_bytes()?
            != payload(seed, last)
        {
            return Err("payload mismatch".into());
        }
    }
    Ok(())
}

fn verify(log: &Path, path: &Path) -> Result<()> {
    let (seed, acknowledged, sent, terminal) = ledger(log)?;
    let db = ReadOnlyDatabase::open_file(path, options())?;
    db.check()?;
    let n = db
        .snapshot()
        .revision()
        .checked_sub(2)
        .ok_or("missing seed")?;
    let allowed = match terminal.as_deref() {
        Some("before-1" | "after-1") => acknowledged..=acknowledged,
        Some("after-3") => sent..=sent,
        _ => acknowledged..=sent,
    };
    if !allowed.contains(&n) {
        return Err(format!("recovered step {n}, ledger permits {allowed:?}").into());
    }
    check_root(&db, db.snapshot(), seed, n)?;
    let ids = db.retained_ids()?;
    if n % 4 >= 2 {
        let id = bookmark(n);
        if ids != [id] {
            return Err("retained IDs mismatch".into());
        }
        check_root(&db, db.retained_snapshot(id)?, seed, 4 * (id - 1) + 1)?;
    } else if !ids.is_empty() {
        return Err("unexpected bookmark".into());
    }
    report(format_args!(
        "verified acknowledged={acknowledged} recovered={n} retained={ids:?}"
    ))?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [cmd, path, seed] if cmd == "init" => init(path.as_ref(), cli_text(seed)?.parse()?, options()),
        [cmd, path] if cmd == "worker" => worker(path.as_ref()),
        [cmd, log, path] if cmd == "verify" => verify(log.as_ref(), path.as_ref()),
        [cmd, log, seed, count, cut, command @ ..] if cmd == "drive" => drive(
            log.as_ref(),
            cli_text(seed)?.parse()?,
            cli_text(count)?.parse()?,
            cli_text(cut)?,
            command,
        ),
        _ => Err("usage: power-cut init DB SEED | worker DB | drive LEDGER SEED STEPS PHASE COMMAND [ARGS...] | verify LEDGER RECOVERED_DB".into())
    }
}

fn cli_text(value: &std::ffi::OsStr) -> Result<&str> {
    value
        .to_str()
        .ok_or_else(|| "expected UTF-8 for a number or phase".into())
}

fn protocol_line<'a>(line: &'a str, truncated: &'static str) -> Result<&'a str> {
    let content = line.strip_suffix('\n').ok_or(truncated)?;
    Ok(content.strip_suffix('\r').unwrap_or(content))
}

#[cfg(test)]
mod ledger_tests;

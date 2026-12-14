# Architecture review reproductions

The [review](architecture-review.md) describes the expected observations on `822c4c5f`. These are small external Rust client experiments. Successful execution means that the probes completed. Inspect the results, since several operations intentionally report errors. The simulator step numbers and precise heap sizes can vary by build and platform.

## Run on macOS or Linux

From the repository root, use a local filesystem and an empty temporary directory. The commands below leave the results there for inspection. The offline commands assume the dependencies are cached. The test client is private. The workspace build uses the repository lockfile, while the separate client resolves its path dependencies offline.

```sh
repo="$PWD"
work=$(mktemp -d)
echo "$work"
mkdir -p "$work/src"
cat >"$work/Cargo.toml" <<MANIFEST
[workspace]
[package]
name = "architecture-review"
edition = "2024"
version = "0.0.0"
publish = false

[dependencies]
weekend-db = { path = "$repo" }
weekend-db-typed = { path = "$repo/crates/weekend-db-typed" }
weekend-tasks = { path = "$repo/apps/weekend-tasks" }
MANIFEST
awk '/^```rust$/ {inside=1; next} /^```$/ {inside=0} inside' \
  docs/architecture-review-probes.md >"$work/src/main.rs"
export CARGO_TARGET_DIR="$work/build"
cargo +1.100.0 build --offline --locked --all-features \
  -p weekend-db -p weekend-replicate -p weekend-tasks
bin="$CARGO_TARGET_DIR/debug"
cd "$work" || exit 1
cargo +1.100.0 run --offline --release
```

Run the CLI checks individually after the client finishes. Both undo attempts and the final four maintenance and capture commands are expected to fail at the reviewed revision. Each invocation reopens its database.

```sh
"$bin/weekend-tasks" --db ordinary.db checkpoint
"$bin/weekend-tasks" --db ordinary.db done t1
"$bin/weekend-tasks" --db ordinary.db undo 1
"$bin/weekend-tasks" --db ordinary.db history
"$bin/weekend-tasks" --db ordinary.db undo 1
"$bin/weekend-tasks" --db ordinary.db history
"$bin/weekend-tasks" --db ordinary.db show t1
"$bin/weekend-admin" check ordinary.db
"$bin/weekend-admin" backup ordinary.db backup.db

"$bin/weekend-admin" export-stream small data.wdb
"$bin/weekend-admin" import-stream data.wdb imported
"$bin/weekend-admin" check imported
"$bin/weekend-admin" backup imported dupe
"$bin/weekend-admin" compact imported
"$bin/weekend-replicate" capture imported 11111111111111111111111111111111 shot desc
```

## Client

```rust
use weekend_db::{
    Database, DatabaseOptions, Limits,
    storage::{Fault, FileCapacity, IoKind, SimulatedDisk},
};
use weekend_db_typed::Model;
use weekend_db_typed::Store;
use weekend_tasks::Tasks;
#[derive(Model)]
#[weekend(type_id = 777, version = 1)]
struct Item {
    #[weekend(id = 1, unique)]
    slug: String,
}
fn main() {
    basic();
    typed();
    maintenance();
    tasks("ordinary.db", false);
    tasks("packed.db", true);
}
fn basic() {
    let n = 2usize << 20;
    let limits = Limits {
        max_bytes: n,
        max_live_bytes: 512 << 10,
        ..Default::default()
    };
    let opts = || DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB64);
    {
        let db = Database::create_file_with_options("blob.db", opts()).unwrap();
        let c = db.create_collection().unwrap();
        println!(
            "stream {:?}",
            db.put_blob(c, b"a", n as u64, std::io::repeat(23))
        );
    }
    {
        let db = Database::open_file_with_options("blob.db", opts()).unwrap();
        let c = db.collection_id(1);
        let s = db.snapshot();
        println!(
            "snapshot count {:?}, copy {:?}",
            s.count(c),
            s.copy_blob(c, b"a", std::io::sink())
        );
        let mut tx = db.begin();
        println!(
            "transaction presence {:?}, count {:?}, delete {:?}, scan after delete {:?}, commit {:?}",
            tx.contains(c, b"a"),
            tx.count(c),
            tx.delete(c, b"a"),
            tx.scan(c).map(|v| v.len()),
            tx.commit()
        );
    }
    let disk = SimulatedDisk::new().unwrap();
    let db = Database::create_on_with_options(disk.clone(), [42; 16], opts()).unwrap();
    let c = db.create_collection().unwrap();
    db.put_blob(c, b"a", 8000, std::io::repeat(1)).unwrap();
    let image = disk.durable_image().unwrap();
    disk.arm(usize::MAX, Fault::Error);
    db.put_blob(c, b"a", 8000, std::io::repeat(2)).unwrap();
    let trace = disk.trace().unwrap();
    let sync = trace.iter().position(|x| x.kind == IoKind::Sync).unwrap();
    for step in (0..sync)
        .filter(|i| trace[*i].kind == IoKind::Write)
        .take(5)
        .chain([sync])
    {
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let db = Database::open_on_with_options(disk.clone(), opts()).unwrap();
        let c = db.collection_id(1);
        disk.arm(step, Fault::Error);
        let err = db.put_blob(c, b"a", 8000, std::io::repeat(2));
        let rec = db.requires_recovery();
        let retry = db.put_blob(c, b"a", 8000, std::io::repeat(3));
        println!(
            "backend step {step} {:?}: {err:?}, recovery {rec}, retry {retry:?}",
            trace[step].kind
        );
    }
    {
        let db = Database::new().unwrap();
        let c = db.create_collection().unwrap();
        let mut tx = db.begin();
        tx.put(c, b"x", &db.bytes(&vec![1; 1 << 19]).unwrap())
            .unwrap();
        tx.commit().unwrap();
        drop(tx);
        let mut del = db.begin();
        del.delete(c, b"x").unwrap();
        del.commit().unwrap();
        let before = db.memory_usage().live_bytes;
        drop(del);
        println!(
            "closed tx {} bytes, dropped {} bytes",
            before,
            db.memory_usage().live_bytes
        );
    }
    {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(disk.clone(), [9; 16], opts()).unwrap();
        drop(Store::initialize(db).unwrap());
        let db = Database::open_on_with_options(disk.clone(), opts()).unwrap();
        disk.arm(0, Fault::Error);
        println!(
            "typed catalog {:?}, trace {:?}",
            Store::from_database(db).err(),
            disk.trace().unwrap().first()
        );
    }
    let mut store = Store::memory().unwrap();
    let tasks = Tasks::attach(&mut store).unwrap();
    for i in 1..=513 {
        tasks
            .add(&store, format!("slug{i}"), "title".to_owned())
            .unwrap();
        if i >= 512 {
            let id = store.checkpoint().unwrap();
            println!(
                "{i} tasks, history {:?}, undo {:?}, history {:?}",
                store.history(),
                tasks.undo(&store, id),
                store.history()
            );
        }
    }
}
fn typed() {
    let mut store = Store::memory().unwrap();
    let a = store.table::<Item>("a").unwrap();
    let b = store.table::<Item>("b").unwrap();
    let outer = store.write(|w| {
        w.insert(
            &a,
            1,
            &Item {
                slug: "one".to_owned(),
            },
        )?;
        let inner = store.write(|w| {
            w.insert(
                &b,
                99,
                &Item {
                    slug: "two".to_owned(),
                },
            )
        });
        println!("other table {:?}", inner);
        Ok(())
    });
    println!("first table {:?}", outer);
    let mut store = Store::initialize(
        Database::with_limits(Limits {
            max_writes: 1,
            ..Limits::default()
        })
        .unwrap(),
    )
    .unwrap();
    for _ in 1..=2 {
        let start = store.database().snapshot().revision();
        let result = store.table::<Item>("a").err();
        println!(
            "register start={start}, error={result:?}, end={}",
            store.database().snapshot().revision()
        );
    }
}
fn maintenance() {
    let n = 64usize << 20;
    let limits = Limits {
        max_bytes: n,
        max_value_bytes: n + 16,
        max_transaction_bytes: n + 4096,
        ..Default::default()
    };
    for (name, size) in [("small", 2 << 20), ("boundary", n)] {
        let db = Database::create_file_with_options(
            name,
            DatabaseOptions::from(limits).with_file_capacity(FileCapacity::MiB256),
        )
        .unwrap();
        let c = db.create_collection().unwrap();
        db.put_blob(c, b"a", size as u64, std::io::repeat(23))
            .unwrap();
        drop(db);
        println!(
            "{name} inspect {:?}, backup {:?}, salvage {:?}",
            weekend_db::storage::inspect_file(name, limits).map(|i| i.revision),
            weekend_db::storage::backup_file(name, format!("{name}.copy"), limits).map(|_| ()),
            weekend_db::storage::salvage_file(name, format!("{name}.salvage"), limits)
                .map(|s| s.revision)
        );
    }
}
fn tasks(path: &str, packed: bool) {
    let mut store = if packed {
        Store::initialize(
            Database::create_file_with_options(
                path,
                DatabaseOptions::default().with_file_capacity(FileCapacity::MiB64),
            )
            .unwrap(),
        )
        .unwrap()
    } else {
        Store::create_file(path).unwrap()
    };
    let tasks = Tasks::attach(&mut store).unwrap();
    for i in 1..=513 {
        let r = tasks.add(&store, format!("t{i}"), "t".to_owned());
        if i % 50 == 0 || r.is_err() || i == 513 {
            println!(
                "{i} {r:?}, {} physical bytes",
                std::fs::metadata(path).unwrap().len()
            );
        }
        if r.is_err() {
            break;
        }
    }
    drop(store);
    let store = Store::open_file(path).unwrap();
    println!(
        "reopened, revision {}",
        store.database().snapshot().revision()
    );
}
```

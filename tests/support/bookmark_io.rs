//! Test-only timings around the native adapter. Forward its transfer windows unchanged.
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use weekend_db::{
    Result,
    storage::{ByteStore, FileStore},
};

#[derive(Clone, Copy, Default)]
struct Counter {
    calls: u64,
    bytes: u64,
    time: Duration,
}

#[derive(Default, Clone)]
pub struct Meter(Arc<Mutex<[Counter; 4]>>);

impl Meter {
    pub fn wrap(&self, store: FileStore) -> Measured {
        let window = store.write_window();
        self.with_window(store, window)
    }
    pub fn with_window(&self, store: FileStore, window: usize) -> Measured {
        Measured(store, self.clone(), window)
    }
    pub fn counts(&self) -> [u64; 4] {
        self.0.lock().unwrap().map(|c| c.calls)
    }
    fn record(&self, index: usize, bytes: usize, elapsed: Duration) {
        let mut counters = self.0.lock().unwrap();
        let c = &mut counters[index];
        c.calls += 1;
        c.bytes += bytes as u64;
        c.time += elapsed;
    }
    pub fn finish(&self, phase: &str, start: Instant) {
        let wall = start.elapsed();
        let counts = std::mem::take(&mut *self.0.lock().unwrap());
        print!("phase={phase} wall_ms={:.2}", wall.as_secs_f64() * 1000.);
        for (name, c) in ["read", "write", "sync", "length"].into_iter().zip(counts) {
            print!(
                " {name}_calls={} {name}_bytes={} {name}_ms={:.2}",
                c.calls,
                c.bytes,
                c.time.as_secs_f64() * 1000.
            );
        }
        println!();
    }
}
pub struct Measured(FileStore, Meter, usize);
impl ByteStore for Measured {
    fn read_window(&self) -> usize {
        self.0.read_window()
    }
    fn write_window(&self) -> usize {
        self.2
    }
    fn verify_binding(&mut self) -> Result<()> {
        self.0.verify_binding()
    }
    fn lock(&mut self) -> Result<()> {
        self.0.lock()
    }
    fn unlock(&mut self) {
        self.0.unlock()
    }
    fn length(&mut self) -> Result<u64> {
        let t = Instant::now();
        let r = self.0.length();
        self.1.record(3, 0, t.elapsed());
        r
    }
    fn read(&mut self, offset: u64, bytes: &mut [u8]) -> Result<usize> {
        let t = Instant::now();
        let r = self.0.read(offset, bytes);
        self.1.record(0, r.unwrap_or(0), t.elapsed());
        r
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<usize> {
        let t = Instant::now();
        let r = self.0.write(offset, bytes);
        self.1.record(1, r.unwrap_or(0), t.elapsed());
        r
    }
    fn sync(&mut self) -> Result<()> {
        let t = Instant::now();
        let r = self.0.sync();
        self.1.record(2, 0, t.elapsed());
        r
    }
}

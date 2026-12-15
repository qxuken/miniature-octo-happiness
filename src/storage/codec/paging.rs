//! Process-local directory pages over an immutable, strictly verified v2 generation.
use super::*;
use crate::memory::AllocatorHandle;
use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicUsize, Ordering},
};

// All positional operations use the same lease, including reads by old snapshots.
// Releasing the last owner unlocks the original backend even on a failed open.
struct Lease {
    backend: Box<dyn ByteStore, AllocatorHandle>,
    locked: bool,
    append_failed: bool,
}
impl Drop for Lease {
    fn drop(&mut self) {
        if self.locked {
            self.backend.unlock();
        }
    }
}
#[derive(Clone, Copy)]
struct TransferWindows {
    read: u32,
    write: u32,
}
#[derive(Clone)]
pub(crate) struct Source(
    Shared<Mutex<Lease>>,
    TransferWindows,
    usize,
    pub(super) FileFormat,
);
impl Source {
    pub(crate) fn acquire<B: ByteStore + 'static>(backend: B, mem: &Memory) -> Result<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        Self::acquire_with_counter(backend, mem, &NEXT)
    }

    fn acquire_with_counter<B: ByteStore + 'static>(
        backend: B,
        mem: &Memory,
        next: &AtomicUsize,
    ) -> Result<Self> {
        let windows = TransferWindows {
            read: backend.read_window().clamp(1, 64 * 1024) as u32,
            write: backend
                .write_window()
                .clamp(1, crate::storage::MAX_WRITE_WINDOW) as u32,
        };
        let mut lease = Lease {
            backend: mem.boxed(backend)?,
            locked: false,
            append_failed: false,
        };
        lease.backend.lock()?;
        lease.locked = true;
        // Owned Values can outlive this lease. Never recycle a source identity.
        let id = next
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| Error::Exhausted)?;
        Ok(Self(
            mem.shared(Mutex::new(lease))?,
            windows,
            id,
            FileFormat::V2,
        ))
    }
    pub(in crate::storage) fn with_format(mut self, format: FileFormat) -> Self {
        self.3 = format;
        self
    }
    pub(crate) fn id(&self) -> usize {
        self.2
    }
    // A streamed append writes through the same lease before ordinary
    // publication. Only destination I/O poisons it, never input or page reads.
    pub(super) fn append(&self, offset: u64, bytes: &[u8]) -> Result<()> {
        let mut lease = self.0.lock().map_err(|_| Error::RecoveryRequired)?;
        write_all(&mut *lease.backend, offset, bytes).map_err(|_| {
            lease.append_failed = true;
            Error::Io
        })
    }
    pub(in crate::storage) fn append_failed(&self) -> bool {
        self.0.lock().map_or(true, |lease| lease.append_failed)
    }
    pub(super) fn access<T>(&self, f: impl FnOnce(&mut dyn ByteStore) -> Result<T>) -> Result<T> {
        let mut lease = self.0.lock().map_err(|_| Error::RecoveryRequired)?;
        f(&mut *lease.backend)
    }
}
impl ByteStore for Source {
    fn verify_binding(&mut self) -> Result<()> {
        self.access(|io| io.verify_binding())
    }
    fn read_window(&self) -> usize {
        self.1.read as usize
    }
    fn write_window(&self) -> usize {
        self.1.write as usize
    }

    fn lock(&mut self) -> Result<()> {
        Ok(())
    }
    fn unlock(&mut self) {}
    fn read(&mut self, o: u64, b: &mut [u8]) -> Result<usize> {
        self.access(|io| io.read(o, b))
    }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<usize> {
        self.access(|io| io.write(o, b))
    }
    fn length(&mut self) -> Result<u64> {
        self.access(|io| io.length())
    }
    fn sync(&mut self) -> Result<()> {
        self.access(|io| io.sync())
    }
}

#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub end: u64,
    pub weight: usize,
    pub depth: usize,
    pub digest: u64,
    pub composite: bool,
}
struct Index {
    regions: ChargedVec<usize>,
    shapes: ChargedVec<Shape>,
}
pub(crate) struct Graph {
    source: Source,
    index: OnceLock<Index>,
}
impl Graph {
    pub(super) fn new(source: Source) -> Self {
        Self {
            source,
            index: OnceLock::new(),
        }
    }
    pub(super) fn finish(&self, regions: ChargedVec<usize>, shapes: ChargedVec<Shape>) {
        assert!(self.index.set(Index { regions, shapes }).is_ok());
    }
    pub(super) fn source(&self) -> &Source {
        &self.source
    }
    pub(crate) fn source_id(&self) -> usize {
        self.source.id()
    }
    fn read(&self, mem: &Memory, offset: u64, n: usize) -> Result<ChargedVec<u8>> {
        let mut bytes = ChargedVec::new();
        mem.reserve(&mut bytes, n)?;
        bytes.resize(n, 0);
        self.source.access(|io| read_all(io, offset, &mut bytes))?;
        Ok(bytes)
    }
    pub(crate) fn load(&self, mem: &Memory, off: u64) -> Result<Value> {
        self.load_cached(mem, off, &mut ChargedVec::new())
    }
    pub(super) fn prepare_cache(
        &self,
        mem: &Memory,
        cache: &mut ChargedVec<Option<Value>>,
    ) -> Result<()> {
        if cache.is_empty() {
            let n = self.index.get().ok_or(Error::Corrupt)?.shapes.len();
            mem.reserve(cache, n)?;
            cache.resize(n, None);
        }
        Ok(())
    }
    pub(crate) fn load_cached(
        &self,
        mem: &Memory,
        off: u64,
        cache: &mut ChargedVec<Option<Value>>,
    ) -> Result<Value> {
        let index = self.index.get().ok_or(Error::Corrupt)?;
        if !off.is_multiple_of(REGION as u64) {
            return Err(Error::Corrupt);
        }
        let i = index
            .regions
            .get((off / REGION as u64) as usize)
            .and_then(|v| v.checked_sub(2))
            .ok_or(Error::Corrupt)?;
        let shape = index.shapes.get(i).ok_or(Error::Corrupt)?;
        if let Some(Some(v)) = cache.get(i) {
            return Ok(v.clone());
        }
        diagnostics::verify(Stage::Value, Some(off), || {
            let length = shape
                .end
                .checked_sub(off)
                .and_then(|n| usize::try_from(n).ok())
                .ok_or(Error::Corrupt)?;
            let b = self.read(mem, off, length)?;
            if u64_at(&b, 48) != shape.digest || checksum(&b, 48) != shape.digest {
                return Err(Error::Corrupt);
            }
            if shape.composite && cache.is_empty() {
                mem.reserve(cache, index.shapes.len())?;
                cache.resize(index.shapes.len(), None);
            }
            let length = u64_at(&b, 16) as usize;
            let payload = b
                .get(OBJECT_HEADER..)
                .and_then(|p| p.get(..length))
                .ok_or(Error::Corrupt)?;
            if b[OBJECT_HEADER + length..].iter().any(|&v| v != 0) {
                return Err(Error::Corrupt);
            }
            let v = decode_value(mem, payload, |child| self.load_cached(mem, child, cache))?
                .with_disk_origin(self.source_id(), off);
            if !cache.is_empty() {
                cache[i] = Some(v.clone());
            }
            Ok(v)
        })
    }
}

struct Fence {
    first: ChargedVec<u8>,
    offset: u64,
    length: usize,
    digest: u64,
}
pub(crate) struct Directory {
    pub(crate) graph: Shared<Graph>,
    fences: ChargedVec<Fence>,
}
impl Directory {
    pub(super) fn new(graph: Shared<Graph>) -> Self {
        Self {
            graph,
            fences: ChargedVec::new(),
        }
    }
    pub(super) fn add(&mut self, mem: &Memory, off: u64, rows: &[u8]) -> Result<()> {
        let first = Cursor::new(rows).key(mem.limits().max_bytes)?;
        mem.reserve_geometric(&mut self.fences, 1, mem.limits().max_collection_keys)?;
        self.fences.push(Fence {
            first: mem.copy(first)?,
            offset: off,
            length: rows.len(),
            digest: crc(rows),
        });
        Ok(())
    }
    fn page(&self, mem: &Memory, f: &Fence) -> Result<ChargedVec<u8>> {
        let bytes = self.graph.read(mem, f.offset, f.length)?;
        if crc(&bytes) != f.digest {
            return Err(Error::Corrupt);
        }
        Ok(bytes)
    }
    pub(crate) fn find(&self, mem: &Memory, key: &[u8]) -> Result<Option<(u64, u64)>> {
        let n = self.fences.partition_point(|p| p.first.as_slice() <= key);
        if n == 0 {
            return Ok(None);
        }
        let b = self.page(mem, &self.fences[n - 1])?;
        let mut c = Cursor::new(&b);
        while c.pos < b.len() {
            let k = c.key(mem.limits().max_bytes)?;
            let rev = c.int()?;
            let off = c.int()?;
            match k.cmp(key) {
                std::cmp::Ordering::Equal => return Ok(Some((rev, off))),
                std::cmp::Ordering::Greater => break,
                _ => (),
            }
        }
        Ok(None)
    }
    pub(crate) fn visit(
        &self,
        mem: &Memory,
        mut f: impl FnMut(&[u8], u64, u64) -> Result<()>,
    ) -> Result<()> {
        for page in &self.fences {
            let b = self.page(mem, page)?;
            let mut c = Cursor::new(&b);
            while c.pos < b.len() {
                f(c.key(mem.limits().max_bytes)?, c.int()?, c.int()?)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod compact_tests {
    use super::*;
    use crate::{Limits, storage::SimulatedDisk};

    #[test]
    fn exhausted_source_ids_release_the_new_lease_and_preserve_the_last_owner() {
        let mem = Memory::new(Limits::default()).unwrap();
        let before = mem.public_usage().live_bytes;
        let mut held = SimulatedDisk::new().unwrap();
        let mut candidate = SimulatedDisk::new().unwrap();
        let next = AtomicUsize::new(usize::MAX - 1);
        let last = Source::acquire_with_counter(held.clone(), &mem, &next).unwrap();
        assert_eq!(last.id(), usize::MAX - 1);
        let live = mem.public_usage().live_bytes;

        for _ in 0..2 {
            assert_eq!(
                Source::acquire_with_counter(candidate.clone(), &mem, &next).err(),
                Some(Error::Exhausted)
            );
            assert_eq!(next.load(Ordering::Relaxed), usize::MAX);
            candidate.lock().unwrap();
            candidate.unlock();
            assert_eq!(mem.public_usage().live_bytes, live);
            assert_eq!(held.lock(), Err(Error::Busy));
            assert_eq!(last.access(|io| io.length()), Ok(0));
        }
        drop(last);
        held.lock().unwrap();
        held.unlock();
        assert_eq!(mem.public_usage().live_bytes, before);
    }

    #[test]
    fn compact_backend_window_and_empty_drain() {
        let mem = Memory::new(Limits::default()).unwrap();
        let mut source = Source::acquire(SimulatedDisk::new().unwrap(), &mem).unwrap();
        for (hint, window) in [
            (REGION, 0),
            (REGION + 1, REGION + 1),
            (2 * APPEND_SEGMENT_BYTES, APPEND_SEGMENT_BYTES),
        ] {
            source.1.write = hint as u32;
            let mut writer = FreshAppend::compact(source.clone(), 0);
            assert_eq!(writer.window, window);
            writer.flush().unwrap();
            assert_eq!(writer.offset, 0);
            writer.object(&mem, [&[7], &[], &[]], 1).unwrap();
            writer.flush().unwrap();
            assert_eq!(writer.offset, 1);
            assert!(writer.pending.is_empty());
            let mut byte = [0];
            source.access(|io| read_all(io, 0, &mut byte)).unwrap();
            assert_eq!(byte, [7]);
        }
    }

    #[test]
    fn poisoned_source_refuses_later_io_and_releases_the_lease() {
        let mem = Memory::new(Limits::default()).unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let source = Source::acquire(disk.clone(), &mem).unwrap();
        assert_eq!(source.access(|io| io.length()), Ok(0));
        assert!(!source.append_failed());
        source.append(0, &[1]).unwrap();
        assert!(!source.append_failed());
        let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _: Result<()> = source.access(|_| panic!("interrupt backend operation"));
        }));
        assert!(interrupted.is_err());
        assert!(source.append_failed());
        assert_eq!(source.append(1, &[2]), Err(Error::RecoveryRequired));
        assert_eq!(
            source.access(|_| -> Result<()> { panic!("poisoned backend was accessed") }),
            Err(Error::RecoveryRequired)
        );
        drop(source);
        assert!(Source::acquire(disk, &mem).is_ok());
    }

    #[test]
    fn cache_preparation_requires_an_index_and_reuses_existing_storage() {
        let mem = Memory::new(Limits::default()).unwrap();
        let graph = Graph::new(Source::acquire(SimulatedDisk::new().unwrap(), &mem).unwrap());
        let mut cache = ChargedVec::new();
        assert_eq!(graph.prepare_cache(&mem, &mut cache), Err(Error::Corrupt));
        assert!(cache.is_empty());

        let mut shapes = ChargedVec::new();
        mem.reserve(&mut shapes, 1).unwrap();
        shapes.push(Shape {
            end: 0,
            weight: 0,
            depth: 0,
            digest: 0,
            composite: false,
        });
        graph.finish(ChargedVec::new(), shapes);
        graph.prepare_cache(&mem, &mut cache).unwrap();
        assert_eq!(cache.len(), 1);
        let usage = mem.usage();
        graph.prepare_cache(&mem, &mut cache).unwrap();
        assert_eq!(mem.usage(), usage);
    }

    #[test]
    fn directory_fence_admission_and_lookup_preserve_the_original_page() {
        use crate::storage::Fault;

        let mem = Memory::new(Limits {
            max_collection_keys: 1,
            ..Limits::default()
        })
        .unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let source = Source::acquire(disk.clone(), &mem).unwrap();
        let mut rows = 1u64.to_le_bytes().to_vec();
        rows.push(b'm');
        rows.extend(7u64.to_le_bytes());
        rows.extend(8192u64.to_le_bytes());
        source
            .access(|io| crate::storage::write_all(io, 0, &rows))
            .unwrap();
        let mut dir = Directory::new(mem.shared(Graph::new(source)).unwrap());

        assert_eq!(dir.add(&mem, 0, &rows[..8]), Err(Error::Corrupt));
        assert!(dir.fences.is_empty());
        dir.add(&mem, 0, &rows).unwrap();
        assert_eq!(dir.add(&mem, 25, &rows), Err(Error::Limit));
        assert_eq!(dir.fences.len(), 1);

        disk.arm(0, Fault::Error);
        assert_eq!(dir.find(&mem, b"a"), Ok(None));
        assert_eq!(dir.find(&mem, b"m"), Err(Error::Io));
        disk.clear_fault();
        assert_eq!(dir.find(&mem, b"m"), Ok(Some((7, 8192))));
        assert_eq!(dir.find(&mem, b"z"), Ok(None));
    }

    #[test]
    fn directory_lookup_and_visit_require_complete_rows() {
        let mem = Memory::new(Limits::default()).unwrap();
        let mut rows = Vec::new();
        for (key, revision, offset) in [(b'a', 7u64, 8192u64), (b'c', 11, 16384)] {
            rows.extend(1u64.to_le_bytes());
            rows.push(key);
            rows.extend(revision.to_le_bytes());
            rows.extend(offset.to_le_bytes());
        }
        // Cut the second row inside its key length, revision, or offset.
        for end in [32, 41, 49, rows.len()] {
            let bytes = &rows[..end];
            let source = Source::acquire(SimulatedDisk::new().unwrap(), &mem).unwrap();
            source
                .access(|io| crate::storage::write_all(io, 0, bytes))
                .unwrap();
            let mut dir = Directory::new(mem.shared(Graph::new(source)).unwrap());
            dir.add(&mem, 0, bytes).unwrap();
            assert_eq!(dir.find(&mem, b"a"), Ok(Some((7, 8192))));
            let mut visited = Vec::new();
            let scan = dir.visit(&mem, |key, revision, offset| {
                visited.push((key.to_vec(), revision, offset));
                Ok(())
            });
            if end == rows.len() {
                assert_eq!(dir.find(&mem, b"c"), Ok(Some((11, 16384))));
                assert_eq!(dir.find(&mem, b"b"), Ok(None));
                assert_eq!(scan, Ok(()));
                assert_eq!(
                    visited,
                    [(b"a".to_vec(), 7, 8192), (b"c".to_vec(), 11, 16384)]
                );
            } else {
                assert_eq!(dir.find(&mem, b"c"), Err(Error::Corrupt));
                assert_eq!(scan, Err(Error::Corrupt));
                assert_eq!(visited, [(b"a".to_vec(), 7, 8192)]);
            }
        }
    }

    #[test]
    fn directory_retry_preserves_fences_and_search_stops_at_the_first_greater_key() {
        let allocator =
            std::sync::Arc::new(crate::memory::test_allocator::TestAllocator::default());
        let mem = Memory::with_allocator(Limits::default(), allocator.handle()).unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let source = Source::acquire(disk, &mem).unwrap();
        let mut rows = Vec::new();
        for (key, revision, offset) in [(b'a', 3u64, 8192u64), (b'c', 5, 12288)] {
            rows.extend(1u64.to_le_bytes());
            rows.push(key);
            rows.extend(revision.to_le_bytes());
            rows.extend(offset.to_le_bytes());
        }
        // A partial trailing row makes scanning past the first greater key observable.
        rows.push(1);
        source
            .access(|io| crate::storage::write_all(io, 0, &rows))
            .unwrap();
        let mut dir = Directory::new(mem.shared(Graph::new(source)).unwrap());
        mem.reserve(&mut dir.fences, 1).unwrap();
        let before = allocator.live_bytes();
        assert_eq!(
            allocator.count_with_refusal(0, || dir.add(&mem, 0, &rows)),
            (Err(Error::OutOfMemory), 1)
        );
        assert!(dir.fences.is_empty());
        assert_eq!(allocator.live_bytes(), before);
        dir.add(&mem, 0, &rows).unwrap();
        assert_eq!(dir.find(&mem, b"a"), Ok(Some((3, 8192))));
        assert_eq!(dir.find(&mem, b"b"), Ok(None));
        assert_eq!(dir.find(&mem, b"c"), Ok(Some((5, 12288))));
        assert_eq!(dir.find(&mem, b"d"), Err(Error::Corrupt));
    }
}

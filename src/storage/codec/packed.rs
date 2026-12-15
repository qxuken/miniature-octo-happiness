//! Format 3. A DATA catalog names branches, each branch names ordered immutable
//! leaves, and each leaf contains whole key/revision/value records.
use super::*;
use crate::engine::{Backing, Base};
pub(super) mod blob;
use blob::Blob;
pub(crate) use blob::LogicalValue;
pub(crate) use write::{LogicalRows, LogicalStage};
mod write;
pub(super) use write::Relocation;

const LEAF: u32 = 4;
const BRANCH: u32 = 5;
const FANOUT: usize = 128;
pub(crate) const LEAF_BYTES: usize = REGION - OBJECT_HEADER;

impl Cursor<'_> {
    fn short(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize)
    }
}
fn sized<'a>(c: &mut Cursor<'a>, limit: usize) -> Result<&'a [u8]> {
    let len = c.short()?;
    if len > limit {
        return Err(Error::Limit);
    }
    c.take(len)
}
fn encode_value(w: &mut Writer<'_>, v: &Value) -> Result<()> {
    w.add(&[v.kind() as u8])?;
    match v.kind() {
        Kind::None => Ok(()),
        Kind::Boolean => w.add(&[u8::from(v.as_bool()?)]),
        Kind::Integer => w.int(v.as_i64()? as u64),
        Kind::Unsigned => w.int(v.as_u64()?),
        Kind::Float => w.int(v.as_f64()?.to_bits()),
        Kind::Bytes => w.small_bytes(v.as_bytes()?),
        Kind::Map => {
            let entries = v.map_entries_for_encoding(w.mem)?;
            w.short(entries.len())?;
            for (k, child) in entries {
                w.small_bytes(k)?;
                encode_value(w, child)?;
            }
            Ok(())
        }
        Kind::List => {
            w.short(v.len()?)?;
            for i in 0..v.len()? {
                encode_value(w, &v.list_get(i)?)?;
            }
            Ok(())
        }
    }
}
impl Writer<'_> {
    fn short(&mut self, n: usize) -> Result<()> {
        self.add(&u32::try_from(n).map_err(|_| Error::Limit)?.to_le_bytes())
    }
    fn small_bytes(&mut self, b: &[u8]) -> Result<()> {
        self.short(b.len())?;
        self.add(b)
    }
}

fn decode(mem: &Memory, bytes: &[u8]) -> Result<Value> {
    fn value(mem: &Memory, c: &mut Cursor<'_>, depth: usize) -> Result<Value> {
        if depth > mem.limits().max_depth {
            return Err(Error::Limit);
        }
        let tag = c.take(1)?[0];
        match tag {
            0 => Value::scalar(mem, Kind::None, 0),
            1 => {
                let v = c.take(1)?[0];
                if v > 1 {
                    return Err(Error::Corrupt);
                }
                Value::scalar(mem, Kind::Boolean, u64::from(v))
            }
            2..=4 => Value::scalar(
                mem,
                match tag {
                    2 => Kind::Integer,
                    3 => Kind::Unsigned,
                    _ => Kind::Float,
                },
                c.int()?,
            ),
            5 => Value::bytes_new(mem, sized(c, mem.limits().max_bytes)?),
            6 | 7 => {
                let n = c.short()?;
                if n > mem.limits().max_entries {
                    return Err(Error::Limit);
                }
                if tag == 6 {
                    let mut map = Map::new();
                    let mut prev = None;
                    for _ in 0..n {
                        let k = sized(c, mem.limits().max_bytes)?;
                        if prev.is_some_and(|p: &[u8]| p >= k) {
                            return Err(Error::Corrupt);
                        }
                        map = map.set(mem, k, value(mem, c, depth + 1)?)?;
                        prev = Some(k);
                    }
                    Value::from_map(mem, map)
                } else {
                    let mut list = List::new();
                    for _ in 0..n {
                        list = list.push(mem, value(mem, c, depth + 1)?)?;
                    }
                    Value::from_list(mem, list)
                }
            }
            _ => Err(Error::Corrupt),
        }
    }
    let mut c = Cursor::new(bytes);
    let v = value(mem, &mut c, 1)?;
    c.done()?;
    Ok(v)
}
struct Entry<'a> {
    key: &'a [u8],
    revision: u64,
    value: &'a [u8],
}
fn entry<'a>(mem: &Memory, c: &mut Cursor<'a>) -> Result<Entry<'a>> {
    let key = sized(c, mem.limits().max_bytes)?;
    let revision = c.int()?;
    let length = c.short()?;
    Ok(Entry {
        key,
        revision,
        value: c.take(length)?,
    })
}

struct Leaf {
    first: ChargedVec<u8>,
    last: ChargedVec<u8>,
    offset: u64,
    end: u64,
    len: usize,
    digest: u64,
    count: usize,
    max_revision: u64,
    born: u64,
}
impl Leaf {
    fn read(&self, io: &mut dyn ByteStore, mem: &Memory) -> Result<ChargedVec<u8>> {
        let mut bytes = ChargedVec::new();
        mem.reserve(&mut bytes, self.len)?;
        bytes.resize(self.len, 0);
        read_all(io, self.offset + OBJECT_HEADER as u64, &mut bytes)?;
        if crc(&bytes) != self.digest {
            return Err(Error::Corrupt);
        }
        Ok(bytes)
    }
}
struct Branch {
    offset: u64,
    end: u64,
    born: u64,
    leaves: ChargedVec<Shared<Leaf>>,
}
impl Branch {
    fn first(&self) -> &[u8] {
        &self.leaves[0].first
    }
    fn last(&self) -> &[u8] {
        &self.leaves.last().unwrap().last
    }
}
pub(crate) struct Tree {
    source: Source,
    branches: ChargedVec<Shared<Branch>>,
}
impl Tree {
    fn load(&self, mem: &Memory, raw: &[u8]) -> Result<Value> {
        if let Some(blob) = Blob::parse(raw)? {
            if !self.source.3.extended() {
                return Err(Error::Corrupt);
            }
            let (_, bytes) = self.source.access(|io| blob.read(io, mem))?;
            Value::owned_bytes(mem, bytes)
        } else {
            decode(mem, raw)
        }
    }

    pub(crate) fn find(&self, mem: &Memory, key: &[u8]) -> Result<Option<Record>> {
        self.point(mem, key, |r| {
            Ok(Record {
                revision: r.revision,
                value: self.load(mem, r.value)?,
            })
        })
    }
    pub(crate) fn revision(&self, mem: &Memory, key: &[u8]) -> Result<Option<u64>> {
        self.point(mem, key, |r| Ok(r.revision))
    }
    fn point<T>(
        &self,
        mem: &Memory,
        key: &[u8],
        project: impl FnOnce(Entry<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let i = self.branches.partition_point(|b| b.first() <= key);
        if i == 0 {
            return Ok(None);
        }
        let branch = &self.branches[i - 1];
        let i = branch.leaves.partition_point(|l| l.first.as_slice() <= key);
        let leaf = &branch.leaves[i - 1];
        if key > leaf.last.as_slice() {
            return Ok(None);
        }
        let bytes = self.source.access(|io| leaf.read(io, mem))?;
        let mut c = Cursor::new(&bytes);
        while c.pos < bytes.len() {
            let row = entry(mem, &mut c)?;
            match row.key.cmp(key) {
                std::cmp::Ordering::Equal => {
                    return project(row).map(Some);
                }
                std::cmp::Ordering::Greater => break,
                _ => (),
            }
        }
        Ok(None)
    }
    #[cfg(test)]
    pub(crate) fn visit(
        &self,
        mem: &Memory,
        f: impl FnMut(&[u8], Record) -> Result<()>,
    ) -> Result<()> {
        self.visit_visible(mem, |_| true, f)
    }
    pub(crate) fn visit_visible(
        &self,
        mem: &Memory,
        visible: impl Fn(&[u8]) -> bool,
        mut f: impl FnMut(&[u8], Record) -> Result<()>,
    ) -> Result<()> {
        for branch in &self.branches {
            for leaf in &branch.leaves {
                let bytes = self.source.access(|io| leaf.read(io, mem))?;
                let mut c = Cursor::new(&bytes);
                while c.pos < bytes.len() {
                    let r = entry(mem, &mut c)?;
                    if !visible(r.key) {
                        continue;
                    }
                    f(
                        r.key,
                        Record {
                            revision: r.revision,
                            value: self.load(mem, r.value)?,
                        },
                    )?;
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone)]
enum VerifiedPage {
    Leaf(Shared<Leaf>),
    Branch(Shared<Branch>),
}
pub(super) struct PageCache(
    ChargedVec<Option<VerifiedPage>>,
    extents::Offsets<VerifiedPage>,
);
impl PageCache {
    pub(super) fn new() -> Self {
        Self(ChargedVec::new(), extents::Offsets::new())
    }
    fn get(&self, i: usize) -> Option<&VerifiedPage> {
        if self.0.is_empty() {
            self.1.get(i as u64)
        } else {
            self.0[i].as_ref()
        }
    }
    fn save(&mut self, mem: &Memory, i: usize, p: VerifiedPage) -> Result<()> {
        if self.0.is_empty() {
            self.1.insert(mem, i as u64, p)
        } else {
            self.0[i] = Some(p);
            Ok(())
        }
    }
    fn index(
        &mut self,
        mem: &Memory,
        regions: usize,
        off: u64,
        parent: u64,
        sparse: bool,
    ) -> Result<usize> {
        if off < APPEND_START as u64 || off >= parent || !off.is_multiple_of(REGION as u64) {
            return Err(Error::Corrupt);
        }
        let i = (off / REGION as u64) as usize;
        if i >= regions {
            return Err(Error::Corrupt);
        }
        if !sparse && self.0.is_empty() {
            mem.reserve(&mut self.0, regions)?;
            self.0.resize(regions, None);
        }
        Ok(i)
    }
}
impl Reader<'_> {
    fn packed_leaf(&mut self, off: u64, parent: u64) -> Result<Shared<Leaf>> {
        let i = self.page_cache.index(
            self.mem,
            self.region_count,
            off,
            parent,
            self.packed.extended(),
        )?;
        if let Some(page) = self.page_cache.get(i) {
            return match page {
                VerifiedPage::Leaf(l) if l.end <= parent => Ok(l.clone()),
                _ => Err(Error::Corrupt),
            };
        }
        let obj = self.object(off, LEAF, parent)?;
        let mut c = Cursor::new(&obj.payload);
        let mut first = None;
        let mut prev = None;
        let mut count = 0;
        let mut max_revision = 0;
        while c.pos < obj.payload.len() {
            let r = entry(self.mem, &mut c)?;
            if prev.is_some_and(|old: &[u8]| old >= r.key)
                || r.revision == 0
                || r.revision > obj.born
            {
                return Err(Error::Corrupt);
            }
            if let Some(blob) = Blob::parse(r.value)? {
                self.verify_blob(blob, off, r.revision)?;
            } else {
                decode(self.mem, r.value)?;
            }
            first.get_or_insert(r.key);
            prev = Some(r.key);
            count += 1;
            max_revision = max_revision.max(r.revision);
        }
        if count != 1 && obj.payload.len() > LEAF_BYTES {
            return Err(Error::Corrupt);
        }
        let leaf = self.mem.shared(Leaf {
            first: self.mem.copy(first.ok_or(Error::Corrupt)?)?,
            last: self.mem.copy(prev.unwrap())?,
            offset: off,
            end: obj.end,
            len: obj.payload.len(),
            digest: crc(&obj.payload),
            count,
            max_revision,
            born: obj.born,
        })?;
        self.page_cache
            .save(self.mem, i, VerifiedPage::Leaf(leaf.clone()))?;
        self.scratch = obj.payload;
        Ok(leaf)
    }
    fn packed_branch(&mut self, off: u64, parent: u64) -> Result<Shared<Branch>> {
        let i = self.page_cache.index(
            self.mem,
            self.region_count,
            off,
            parent,
            self.packed.extended(),
        )?;
        if let Some(page) = self.page_cache.get(i) {
            return match page {
                VerifiedPage::Branch(b) if b.end <= parent => Ok(b.clone()),
                _ => Err(Error::Corrupt),
            };
        }
        let obj = self.object(off, BRANCH, parent)?;
        if obj.payload.is_empty() || obj.payload.len() > 8 * FANOUT {
            return Err(Error::Corrupt);
        }
        let mut c = Cursor::new(&obj.payload);
        let mut leaves: ChargedVec<Shared<Leaf>> = ChargedVec::new();
        self.mem.reserve(&mut leaves, obj.payload.len() / 8)?;
        while c.pos < obj.payload.len() {
            let leaf = self.packed_leaf(c.int()?, off)?;
            if leaf.born > obj.born
                || leaves
                    .last()
                    .is_some_and(|l| l.last.as_slice() >= leaf.first.as_slice())
            {
                return Err(Error::Corrupt);
            }
            leaves.push(leaf);
        }
        let branch = self.mem.shared(Branch {
            offset: off,
            end: obj.end,
            born: obj.born,
            leaves,
        })?;
        self.page_cache
            .save(self.mem, i, VerifiedPage::Branch(branch.clone()))?;
        Ok(branch)
    }
    pub(super) fn packed_collection(
        &mut self,
        c: &mut Cursor<'_>,
        offset: u64,
        revision: u64,
        count: usize,
    ) -> Result<Collection> {
        let n = c.count(if self.packed.extended() {
            self.mem.limits().max_collection_keys
        } else {
            MAX_OBJECTS
        })?;
        if n > count {
            return Err(Error::Corrupt);
        }
        let mut branches: ChargedVec<Shared<Branch>> = ChargedVec::new();
        self.mem.reserve(&mut branches, n)?;
        let mut total = 0usize;
        let mut records = Map::new();
        for _ in 0..n {
            let b = self.packed_branch(c.int()?, offset)?;
            if b.born > revision || branches.last().is_some_and(|old| old.last() >= b.first()) {
                return Err(Error::Corrupt);
            }
            for l in &b.leaves {
                if l.max_revision > revision {
                    return Err(Error::Corrupt);
                }
                total = total
                    .checked_add(l.count)
                    .filter(|v| *v <= count)
                    .ok_or(Error::Corrupt)?;
                // Quiescent consumers that borrow a backend need owned values after recovery.
                if self.graph.is_none() {
                    let raw = l.read(self.backend, self.mem)?;
                    let mut rows = Cursor::new(&raw);
                    while rows.pos < raw.len() {
                        let r = entry(self.mem, &mut rows)?;
                        records = records.set_record(
                            self.mem,
                            r.key,
                            Record {
                                revision: r.revision,
                                value: if let Some(blob) = Blob::parse(r.value)? {
                                    Value::owned_bytes(
                                        self.mem,
                                        blob.read(self.backend, self.mem)?.1,
                                    )?
                                } else {
                                    decode(self.mem, r.value)?
                                },
                            },
                        )?;
                    }
                }
            }
            branches.push(b);
        }
        if total != count {
            return Err(Error::Corrupt);
        }
        let base = if let Some(g) = &self.graph {
            Some(Base::packed(
                self.mem.shared(Tree {
                    source: g.source().clone(),
                    branches,
                })?,
                count,
            ))
        } else {
            None
        };
        Ok(Collection {
            revision,
            records,
            base,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Limits;

    pub(super) fn strict_page_reader<'a>(
        mem: &'a Memory,
        src: &'a mut Source,
        identity: [u8; 16],
        end: u64,
    ) -> Reader<'a> {
        Reader {
            packed: src.3,
            page_cache: PageCache::new(),
            extents: extents::Offsets::new(),
            blobs: extents::Offsets::new(),
            defer_blobs: false,
            graph: None,
            shapes: ChargedVec::new(),
            scratch: ChargedVec::new(),
            backend: src,
            mem,
            identity,
            revision: 8,
            cache: ChargedVec::new(),
            regions: ChargedVec::new(),
            region_count: (end / REGION as u64) as usize,
            objects: 0,
            work: 0,
            data_cache: ChargedVec::new(),
        }
    }

    const PAGE_IDENTITY: [u8; 16] = [93; 16];

    fn append_test_page(image: &mut Vec<u8>, kind: u32, born: u64, payload: &[u8]) -> u64 {
        let start = image.len();
        let size = (OBJECT_HEADER + payload.len()).next_multiple_of(REGION);
        image.resize(start + size, 0);
        let object = &mut image[start..];
        object[..8].copy_from_slice(b"WDBOBJ01");
        put32(object, 8, kind);
        put32(object, 12, VERSION);
        put64(object, 16, payload.len() as u64);
        put64(object, 24, born);
        object[32..48].copy_from_slice(&PAGE_IDENTITY);
        object[OBJECT_HEADER..OBJECT_HEADER + payload.len()].copy_from_slice(payload);
        let digest = checksum(object, 48);
        put64(object, 48, digest);
        start as u64
    }

    fn test_row(key: u8, revision: u64, byte_count: usize) -> Vec<u8> {
        let mut row = vec![1, 0, 0, 0, key];
        row.extend_from_slice(&revision.to_le_bytes());
        row.extend_from_slice(&(5 + byte_count as u32).to_le_bytes());
        row.push(5); // Inline byte value.
        row.extend_from_slice(&(byte_count as u32).to_le_bytes());
        row.resize(row.len() + byte_count, key);
        row
    }

    #[test]
    fn sealed_leaf_checks_key_order_revision_and_multirow_size() {
        use crate::storage::SimulatedDisk;
        let mem = Memory::new(Limits::default()).unwrap();
        let first = test_row(b'a', 1, 0);
        let overhead = first.len();
        let at_limit = LEAF_BYTES - 2 * overhead;
        for (key, revision, length, two_rows, valid) in [
            (b'b', 7, at_limit, true, true),
            (b'a', 7, at_limit, true, false),
            (b'b', 0, at_limit, true, false),
            (b'b', 8, at_limit, true, false),
            (b'b', 7, at_limit + 1, true, false),
            (b'b', 7, LEAF_BYTES + 1 - overhead, false, true),
        ] {
            let mut payload = if two_rows { first.clone() } else { Vec::new() };
            payload.extend(test_row(key, revision, length));
            let mut image = vec![0; APPEND_START];
            let offset = append_test_page(&mut image, LEAF, 7, &payload);
            let end = image.len() as u64;
            let mut source =
                Source::acquire(SimulatedDisk::from_image(&image).unwrap(), &mem).unwrap();
            source = source.with_format(FileFormat::Packed);
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            let result = reader.packed_leaf(offset, end);
            if valid {
                let leaf = result.unwrap();
                assert_eq!(leaf.count, if two_rows { 2 } else { 1 });
                assert_eq!((leaf.len, leaf.max_revision), (payload.len(), revision));
                assert_eq!(leaf.first.as_slice(), &[if two_rows { b'a' } else { key }]);
                assert_eq!(leaf.last.as_slice(), &[key]);
            } else {
                assert_eq!(result.err(), Some(Error::Corrupt));
                assert!(reader.page_cache.get(offset as usize / REGION).is_none());
            }
        }
    }

    #[test]
    fn sealed_branch_checks_fanout_child_birth_and_key_order() {
        use crate::storage::SimulatedDisk;
        let mem = Memory::new(Limits::default()).unwrap();
        for (count, last_key, last_born, valid) in [
            (0, 0, 7, false),
            (FANOUT, 127, 7, true),
            (FANOUT + 1, 128, 7, false),
            (2, 1, 7, true),
            (2, 0, 7, false),
            (2, 1, 8, false),
        ] {
            let mut image = vec![0; APPEND_START];
            let mut payload = Vec::new();
            for n in 0..count {
                let (key, born) = if n + 1 == count {
                    (last_key, last_born)
                } else {
                    (n as u8, 7)
                };
                let offset = append_test_page(&mut image, LEAF, born, &test_row(key, born, 1));
                payload.extend_from_slice(&offset.to_le_bytes());
            }
            let off = append_test_page(&mut image, BRANCH, 7, &payload);
            let end = image.len() as u64;
            let mut source = Source::acquire(SimulatedDisk::from_image(&image).unwrap(), &mem)
                .unwrap()
                .with_format(FileFormat::Packed);
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            let result = reader.packed_branch(off, end);
            if valid {
                let branch = result.unwrap();
                assert_eq!(branch.leaves.len(), count);
                assert_eq!((branch.first(), branch.last()), (&[0][..], &[last_key][..]));
            } else {
                assert_eq!(result.err(), Some(Error::Corrupt));
                assert!(reader.page_cache.get(off as usize / REGION).is_none());
            }
        }
    }

    #[test]
    fn cached_pages_check_type_and_parent_without_rereading() {
        use crate::storage::{Fault, FileCapacity, SimulatedDisk};
        let mem = Memory::new(Limits::default()).unwrap();
        let mut image = vec![0; APPEND_START];
        let leaf = append_test_page(&mut image, LEAF, 7, &test_row(b'k', 7, 1));
        let branch = append_test_page(&mut image, BRANCH, 7, &leaf.to_le_bytes());
        let end = image.len() as u64;

        for format in [
            FileFormat::Packed,
            FileFormat::Extended(FileCapacity::MiB64),
        ] {
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let mut source = Source::acquire(disk.clone(), &mem)
                .unwrap()
                .with_format(format);
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            disk.arm(0, Fault::Error);
            assert_eq!(reader.packed_leaf(0, end).err(), Some(Error::Corrupt));
            assert_eq!(reader.packed_branch(0, end).err(), Some(Error::Corrupt));
            assert!(disk.trace().unwrap().is_empty());
            disk.arm(usize::MAX, Fault::Error);
            assert_eq!(reader.packed_branch(branch, end).unwrap().leaves.len(), 1);
            assert!(!disk.trace().unwrap().is_empty());

            disk.arm(0, Fault::Error);
            assert_eq!(reader.packed_leaf(leaf, branch).unwrap().count, 1);
            assert_eq!(reader.packed_branch(branch, end).unwrap().first(), b"k");
            assert_eq!(
                reader.packed_leaf(leaf, branch - 1).err(),
                Some(Error::Corrupt)
            );
            assert_eq!(
                reader.packed_branch(branch, end - 1).err(),
                Some(Error::Corrupt)
            );
            assert_eq!(reader.packed_leaf(branch, end).err(), Some(Error::Corrupt));
            assert_eq!(reader.packed_branch(leaf, end).err(), Some(Error::Corrupt));
            assert!(disk.trace().unwrap().is_empty());
        }
    }

    #[test]
    fn collection_directory_checks_totals_order_and_parent_revision() {
        use crate::storage::{FileCapacity, SimulatedDisk};
        let mem = Memory::new(Limits::default()).unwrap();
        for (last_key, last_born, count, valid) in [
            (b'c', 7, 3, true),
            (b'b', 7, 3, false),
            (b'c', 8, 3, false),
            (b'c', 7, 2, false),
            (b'c', 7, 4, false),
        ] {
            let mut image = vec![0; APPEND_START];
            let mut directory = 2u64.to_le_bytes().to_vec();
            for (rows, born) in [
                ([test_row(b'a', 6, 1), test_row(b'b', 6, 1)].concat(), 6),
                (test_row(last_key, 6, 1), last_born),
            ] {
                let leaf = append_test_page(&mut image, LEAF, 6, &rows);
                let branch = append_test_page(&mut image, BRANCH, born, &leaf.to_le_bytes());
                directory.extend_from_slice(&branch.to_le_bytes());
            }
            let end = image.len() as u64;
            for format in [
                FileFormat::Packed,
                FileFormat::Extended(FileCapacity::MiB64),
            ] {
                for deferred in [false, true] {
                    let mut source =
                        Source::acquire(SimulatedDisk::from_image(&image).unwrap(), &mem)
                            .unwrap()
                            .with_format(format);
                    let graph = deferred.then(|| mem.shared(Graph::new(source.clone())).unwrap());
                    let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
                    reader.graph = graph;
                    let mut cursor = Cursor::new(&directory);
                    let result = reader.packed_collection(&mut cursor, end, 7, count);
                    if valid {
                        let collection = result.unwrap();
                        cursor.done().unwrap();
                        assert_eq!(collection.revision, 7);
                        assert_eq!(collection.len(), count);
                        assert_eq!(collection.base.is_some(), deferred);
                        assert_eq!(collection.records.len(), if deferred { 0 } else { count });
                    } else {
                        assert_eq!(result.err(), Some(Error::Corrupt));
                    }
                }
            }
        }
    }

    #[test]
    fn collection_branch_count_uses_the_format_limit_before_reading_offsets() {
        use crate::storage::{Fault, FileCapacity, SimulatedDisk};
        let mem = Memory::new(Limits {
            max_collection_keys: 1,
            ..Limits::default()
        })
        .unwrap();
        let disk = SimulatedDisk::new().unwrap();
        for (format, expected) in [
            (FileFormat::Packed, Error::Corrupt),
            (FileFormat::Extended(FileCapacity::MiB64), Error::Limit),
        ] {
            let mut source = Source::acquire(disk.clone(), &mem)
                .unwrap()
                .with_format(format);
            let mut reader =
                strict_page_reader(&mem, &mut source, PAGE_IDENTITY, APPEND_START as u64);
            let directory = [2u64.to_le_bytes(), 123u64.to_le_bytes()].concat();
            let mut cursor = Cursor::new(&directory);
            disk.arm(0, Fault::Error);
            assert_eq!(
                reader
                    .packed_collection(&mut cursor, APPEND_START as u64, 7, 1)
                    .err(),
                Some(expected)
            );
            assert_eq!(cursor.pos, 8);
            assert!(disk.trace().unwrap().is_empty());
        }
    }

    #[test]
    fn tree_load_distinguishes_inline_and_external_values_by_format() {
        use crate::storage::{Fault, FileCapacity, SimulatedDisk};
        let mem = Memory::new(Limits::default()).unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let source = Source::acquire(disk.clone(), &mem).unwrap();
        let payload = [55; 8000];
        let (blob, _) = Blob::append_stream(
            &mem,
            &source,
            APPEND_START as u64,
            PAGE_IDENTITY,
            1,
            payload.len(),
            &mut &payload[..],
        )
        .unwrap();
        for format in [
            FileFormat::V2,
            FileFormat::Packed,
            FileFormat::Extended(FileCapacity::MiB64),
        ] {
            let tree = Tree {
                source: source.clone().with_format(format),
                branches: ChargedVec::new(),
            };
            disk.arm(0, Fault::Error);
            assert_eq!(
                tree.load(&mem, &[5, 2, 0, 0, 0, 33, 34])
                    .unwrap()
                    .as_bytes()
                    .unwrap(),
                [33, 34]
            );
            assert_eq!(
                tree.load(&mem, &blob.bytes()[..24]).err(),
                Some(Error::Corrupt)
            );
            assert!(disk.trace().unwrap().is_empty());
            if format.extended() {
                assert_eq!(tree.load(&mem, &blob.bytes()).err(), Some(Error::Io));
                disk.clear_fault();
                assert_eq!(
                    tree.load(&mem, &blob.bytes()).unwrap().as_bytes().unwrap(),
                    payload
                );
            } else {
                assert_eq!(tree.load(&mem, &blob.bytes()).err(), Some(Error::Corrupt));
                assert!(disk.trace().unwrap().is_empty());
            }
        }
    }

    #[test]
    fn packed_tags_round_trip_their_exact_wire_bytes() {
        let mem = Memory::new(Limits::default()).unwrap();
        let samples: &[(Kind, &[u8])] = &[
            (Kind::None, &[0]),
            (Kind::Boolean, &[1, 0]),
            (Kind::Boolean, &[1, 1]),
            (
                Kind::Integer,
                &[2, 0xfe, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
            ),
            (Kind::Unsigned, &[3, 1, 0, 0, 0, 0, 0, 0, 0x80]),
            (Kind::Float, &[4, 0, 0, 0, 0, 0, 0, 0, 0x80]),
            (Kind::Bytes, &[5, 2, 0, 0, 0, 0, 0xff]),
            (Kind::Map, &[6, 1, 0, 0, 0, 1, 0, 0, 0, b'k', 1, 1]),
            (Kind::List, &[7, 2, 0, 0, 0, 0, 1, 0]),
        ];
        for &(kind, wire) in samples {
            let value = decode(&mem, wire).unwrap();
            assert_eq!(value.kind(), kind);
            match kind {
                Kind::None => (),
                Kind::Boolean => assert_eq!(value.as_bool(), Ok(wire[1] == 1)),
                Kind::Integer => assert_eq!(value.as_i64(), Ok(-2)),
                Kind::Unsigned => assert_eq!(value.as_u64(), Ok((1 << 63) + 1)),
                Kind::Float => assert_eq!(value.as_f64().unwrap().to_bits(), 1 << 63),
                Kind::Bytes => assert_eq!(value.as_bytes().unwrap(), [0, 0xff]),
                Kind::Map => assert_eq!(value.map_get(b"k").unwrap().unwrap().as_bool(), Ok(true)),
                Kind::List => {
                    assert_eq!(value.list_get(0).unwrap().kind(), Kind::None);
                    assert_eq!(value.list_get(1).unwrap().as_bool(), Ok(false));
                }
            }
            let mut writer = Writer::new(&mem);
            encode_value(&mut writer, &value).unwrap();
            assert_eq!(writer.bytes.as_slice(), wire);
        }
        for tag in 8..=u8::MAX {
            assert_eq!(decode(&mem, &[tag]).err(), Some(Error::Corrupt));
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn short_length_rejects_overflow_before_appending() {
        let mem = Memory::new(Limits::default()).unwrap();
        let mut writer = Writer::new(&mem);
        writer.short(u32::MAX as usize).unwrap();
        assert_eq!(writer.short(u32::MAX as usize + 1), Err(Error::Limit));
        writer.short(1).unwrap();
        assert_eq!(writer.bytes.as_slice(), [255, 255, 255, 255, 1, 0, 0, 0]);
    }

    #[test]
    fn packed_value_and_entry_truncations_preserve_errors() {
        let mem = Memory::new(Limits::default()).unwrap();
        // Each complete value is valid. Every proper prefix ends inside a required field.
        for bytes in [
            vec![0],
            vec![1, 1],
            vec![2, 1, 2, 3, 4, 5, 6, 7, 8],
            vec![5, 2, 0, 0, 0, 11, 22],
            vec![6, 1, 0, 0, 0, 1, 0, 0, 0, b'k', 1, 0],
            vec![7, 1, 0, 0, 0, 1, 1],
        ] {
            decode(&mem, &bytes).unwrap();
            for end in 0..bytes.len() {
                assert_eq!(decode(&mem, &bytes[..end]).err(), Some(Error::Corrupt));
            }
            let mut trailing = bytes;
            trailing.push(0);
            assert_eq!(decode(&mem, &trailing).err(), Some(Error::Corrupt));
        }
        let mut row = vec![1, 0, 0, 0, b'k'];
        row.extend_from_slice(&27u64.to_le_bytes());
        row.extend_from_slice(&[2, 0, 0, 0, 1, 1]);
        for end in 0..row.len() {
            assert_eq!(
                entry(&mem, &mut Cursor::new(&row[..end])).err(),
                Some(Error::Corrupt)
            );
        }
        let mut c = Cursor::new(&row);
        let r = entry(&mem, &mut c).unwrap();
        assert_eq!((r.key, r.revision, r.value), (&b"k"[..], 27, &[1, 1][..]));
        c.done().unwrap();
    }

    #[test]
    fn packed_value_admission_boundaries() {
        let mem = Memory::new(Limits {
            max_depth: 2,
            max_bytes: 2,
            max_entries: 2,
            ..Limits::default()
        })
        .unwrap();
        let read = |raw: &[u8]| decode(&mem, raw);
        assert!(read(&[1, 1]).unwrap().as_bool().unwrap());
        assert_eq!(read(&[1, 2]).err(), Some(Error::Corrupt));
        assert_eq!(
            read(&[5, 2, 0, 0, 0, 9, 8]).unwrap().as_bytes().unwrap(),
            &[9, 8]
        );
        assert_eq!(read(&[5, 3, 0, 0, 0, 9, 8, 7]).err(), Some(Error::Limit));
        let list = read(&[7, 2, 0, 0, 0, 0, 0]).unwrap();
        assert_eq!(list.kind(), Kind::List);
        assert_eq!(list.len().unwrap(), 2);
        assert_eq!(read(&[7, 3, 0, 0, 0, 0, 0, 0]).err(), Some(Error::Limit));
        assert_eq!(
            read(&[7, 1, 0, 0, 0, 7, 1, 0, 0, 0, 0]).err(),
            Some(Error::Limit)
        );
        let mut map = [6, 2, 0, 0, 0, 1, 0, 0, 0, b'a', 0, 1, 0, 0, 0, b'b', 0];
        let value = read(&map).unwrap();
        assert_eq!(value.kind(), Kind::Map);
        assert_eq!(value.len().unwrap(), 2);
        for second in *b"aA" {
            map[15] = second;
            assert_eq!(read(&map).err(), Some(Error::Corrupt));
        }
    }

    #[test]
    fn packed_cache_geometry_and_storage_modes() {
        use crate::memory::test_allocator::TestAllocator;
        use std::sync::Arc;
        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(Limits::default());
        let first = APPEND_START as u64;
        let parent = first + 2 * REGION as u64;
        let i = APPEND_START / REGION;
        let regions = i + 1;
        let mut cache = PageCache::new();
        for (offset, bound, count) in [
            (first - REGION as u64, parent, regions),
            (first, first, regions),
            (first + 1, parent, regions),
            (first, parent, i),
        ] {
            assert_eq!(
                cache.index(&mem, count, offset, bound, true),
                Err(Error::Corrupt)
            );
        }
        let make_page = || {
            VerifiedPage::Branch(
                mem.shared(Branch {
                    offset: first,
                    end: parent,
                    born: 1,
                    leaves: ChargedVec::new(),
                })
                .unwrap(),
            )
        };
        assert_eq!(cache.index(&mem, regions, first, parent, true), Ok(i));
        assert!(cache.0.is_empty());
        cache.save(&mem, i, make_page()).unwrap();
        assert!(matches!(cache.get(i), Some(VerifiedPage::Branch(_))));
        let mut dense = PageCache::new();
        assert_eq!(
            allocator.with_refusal(0, || dense.index(&mem, regions, first, parent, false)),
            Err(Error::OutOfMemory)
        );
        assert_eq!(dense.index(&mem, regions, first, parent, false), Ok(i));
        assert!(dense.get(i).is_none());
        dense.save(&mem, i, make_page()).unwrap();
        assert_eq!(
            allocator.with_refusal(0, || dense.index(&mem, regions, first, parent, false)),
            Ok(i)
        );
        assert!(matches!(dense.get(i), Some(VerifiedPage::Branch(_))));
    }

    #[test]
    fn packed_nested_values_round_trip_at_the_exact_allocation_allowance() {
        use crate::memory::test_allocator::TestAllocator;
        use std::sync::Arc;
        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(Limits::default());
        let mut blob = vec![5, 128, 0, 0, 0];
        blob.extend(0..128u8);
        let mut map = vec![6, 1, 0, 0, 0, 96, 0, 0, 0];
        map.extend_from_slice(&[b'k'; 96]);
        map.extend_from_slice(&blob);
        let mut list = vec![7, 2, 0, 0, 0];
        list.extend_from_slice(&map);
        list.extend_from_slice(&[1, 1]);
        for raw in [&blob, &map, &list] {
            let before = allocator.requests();
            let value = decode(&mem, raw).unwrap();
            let decode_cost = allocator.requests() - before;
            let live = mem.public_usage().live_bytes;
            for allowed in 0..decode_cost {
                assert_eq!(
                    allocator.with_refusal(allowed, || decode(&mem, raw)).err(),
                    Some(Error::OutOfMemory)
                );
                assert_eq!(mem.public_usage().live_bytes, live);
            }
            drop(
                allocator
                    .with_refusal(decode_cost, || decode(&mem, raw))
                    .unwrap(),
            );
            let encode = || {
                let mut writer = Writer::new(&mem);
                encode_value(&mut writer, &value)?;
                Ok(writer.bytes)
            };
            let before = allocator.requests();
            assert_eq!(encode().unwrap().as_slice(), raw.as_slice());
            let encode_cost = allocator.requests() - before;
            for allowed in 0..encode_cost {
                assert_eq!(
                    allocator.with_refusal(allowed, encode).err(),
                    Some(Error::OutOfMemory)
                );
                assert_eq!(mem.public_usage().live_bytes, live);
            }
            assert_eq!(
                allocator
                    .with_refusal(encode_cost, encode)
                    .unwrap()
                    .as_slice(),
                raw.as_slice()
            );
        }
    }

    #[test]
    fn packed_lookup_and_scan_stop_on_read_or_visitor_failure() {
        use crate::{
            Database, DatabaseOptions,
            engine::Backing,
            storage::{Fault, FileCapacity, IoKind, SimulatedDisk},
        };
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(
            disk.clone(),
            [31; 16],
            DatabaseOptions::default().with_file_capacity(FileCapacity::MiB64),
        )
        .unwrap();
        let id = db.create_collection().unwrap();
        let mut tx = db.begin();
        for (key, data) in [(b"b", &[2; 8000][..]), (b"d", &[4][..])] {
            tx.put(id, key, &db.bytes(data).unwrap()).unwrap();
        }
        tx.commit().unwrap();
        drop(tx);
        drop(db);
        let mem = Memory::new(Limits::default()).unwrap();
        let source = Source::acquire(disk.clone(), &mem).unwrap();
        let root = recover_with_pages(&mut source.clone(), &mem, Some(source)).unwrap();
        let c = root
            .head
            .collections
            .get(&id.as_u64().to_le_bytes())
            .unwrap();
        let Backing::Packed(tree) = &c.base.as_ref().unwrap().directory else {
            panic!("expected packed tree")
        };
        let image = disk.durable_image().unwrap();
        for (key, reads_leaf) in [(b"a", false), (b"c", true), (b"e", false)] {
            disk.arm(usize::MAX, Fault::Error);
            assert!(tree.find(&mem, key).unwrap().is_none());
            assert_eq!(!disk.trace().unwrap().is_empty(), reads_leaf);
        }
        assert_eq!(
            tree.find(&mem, b"d")
                .unwrap()
                .unwrap()
                .value
                .as_bytes()
                .unwrap(),
            &[4]
        );
        for scan in [false, true] {
            let observe = || -> Result<()> {
                if scan {
                    let mut keys = Vec::new();
                    tree.visit(&mem, |key, row| {
                        keys.push(key.to_vec());
                        let expected: &[u8] = if key == b"b" { &[2; 8000] } else { &[4] };
                        assert_eq!(row.value.as_bytes()?, expected);
                        Ok(())
                    })?;
                    assert_eq!(keys, [b"b", b"d"]);
                } else {
                    assert_eq!(
                        tree.find(&mem, b"b")?.unwrap().value.as_bytes()?,
                        &[2; 8000]
                    );
                }
                Ok(())
            };
            disk.arm(usize::MAX, Fault::Error);
            observe().unwrap();
            let trace = disk.trace().unwrap();
            assert!(!trace.is_empty());
            for (step, event) in trace.iter().enumerate() {
                assert_eq!(event.kind, IoKind::Read);
                disk.arm(step, Fault::Error);
                assert_eq!(observe(), Err(Error::Io));
                assert_eq!(disk.trace().unwrap(), trace[..=step]);
                disk.clear_fault();
                observe().unwrap();
            }
        }
        let mut visited = 0;
        let result = tree.visit(&mem, |_, _| {
            visited += 1;
            Err(Error::Limit)
        });
        assert_eq!(result, Err(Error::Limit));
        assert_eq!(visited, 1);
        assert!(disk.durable_image().unwrap() == image);
    }

    #[test]
    fn verified_value_shapes_distinguish_scalars_bytes_maps_lists_and_unknown_tags() {
        let mem = Memory::new(Limits::default()).unwrap();
        for tag in 0..=8u64 {
            let mut image = vec![0; APPEND_START];
            let mut child_payload = 2u64.to_le_bytes().to_vec();
            child_payload.extend_from_slice(&42u64.to_le_bytes());
            let child = append_test_page(&mut image, VALUE, 1, &child_payload);
            let mut payload = tag.to_le_bytes().to_vec();
            let (weight, depth) = match tag {
                0..=4 => {
                    payload.extend_from_slice(&u64::from(tag != 0).to_le_bytes());
                    (16, 1)
                }
                5 => {
                    payload.extend_from_slice(&3u64.to_le_bytes());
                    payload.extend_from_slice(b"abc");
                    (19, 1)
                }
                6 | 7 => {
                    payload.extend_from_slice(&1u64.to_le_bytes());
                    if tag == 6 {
                        payload.extend_from_slice(&1u64.to_le_bytes());
                        payload.push(b'k');
                    }
                    payload.extend_from_slice(&child.to_le_bytes());
                    (32 + usize::from(tag == 6), 2)
                }
                _ => (0, 0),
            };
            let offset = append_test_page(&mut image, VALUE, 2, &payload);
            let end = image.len() as u64;
            let disk = crate::storage::SimulatedDisk::from_image(&image).unwrap();
            let mut source = Source::acquire(disk, &mem).unwrap();
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            let result = reader.verify_shape(offset, end, 1);
            if tag == 8 {
                assert_eq!(result.err(), Some(Error::Corrupt), "tag {tag}");
                assert!(reader.shapes.is_empty());
            } else {
                let shape = result.unwrap();
                assert_eq!(
                    (shape.weight, shape.depth, shape.end),
                    (weight, depth, end),
                    "tag {tag}"
                );
                assert_eq!(shape.composite, matches!(tag, 6 | 7), "tag {tag}");
                assert_eq!(reader.shapes.len(), depth);
            }
        }
    }

    #[test]
    fn shared_shape_weights_check_key_and_child_addition_before_cache_insertion() {
        let limits = Limits {
            max_value_bytes: isize::MAX as usize,
            max_live_bytes: 64 << 20,
            ..Limits::default()
        };
        let mem = Memory::new(limits).unwrap();
        let mut image = vec![0; APPEND_START];
        let scalar = append_test_page(&mut image, VALUE, 1, &[0; 16]);
        let mut child = scalar;
        let mut weight = 16usize;
        let mut depth = 1;
        // Two references to the same child double its logical weight but add one page.
        while weight < limits.max_value_bytes - 15 {
            let mut list = Vec::new();
            for word in [7, 2, child, child] {
                list.extend_from_slice(&word.to_le_bytes());
            }
            child = append_test_page(&mut image, VALUE, 1, &list);
            weight = 16 + 2 * weight;
            depth += 1;
        }
        assert_eq!(weight, limits.max_value_bytes - 15);
        let child_end = image.len() as u64;
        for map in [false, true] {
            let mut container = Vec::new();
            container.extend_from_slice(&(if map { 6u64 } else { 7u64 }).to_le_bytes());
            container.extend_from_slice(&3u64.to_le_bytes());
            for (key, value) in [
                (b"a".as_slice(), child),
                (b"b", child),
                (&[b'c'; 32], if map { scalar } else { child }),
            ] {
                if map {
                    container.extend_from_slice(&(key.len() as u64).to_le_bytes());
                    container.extend_from_slice(key);
                }
                container.extend_from_slice(&value.to_le_bytes());
            }
            image.truncate(child_end as usize);
            let root = append_test_page(&mut image, VALUE, 1, &container);
            let end = image.len() as u64;
            let disk = crate::storage::SimulatedDisk::from_image(&image).unwrap();
            let mut source = Source::acquire(disk, &mem).unwrap();
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            let valid = reader.verify_shape(child, root, 1).unwrap();
            assert_eq!((valid.weight, valid.depth), (weight, depth));
            assert_eq!(
                reader.verify_shape(root, end, 1).err(),
                Some(Error::Limit),
                "map={map}"
            );
            assert_eq!(reader.shapes.len(), depth);
            assert_eq!(reader.verify_shape(child, root, 1).unwrap().weight, weight);
        }
    }

    #[test]
    fn graph_reader_enforces_work_before_body_reads_and_records_each_range_once() {
        use crate::storage::{Fault, FileCapacity, SimulatedDisk};
        let mem = Memory::new(Limits::default()).unwrap();
        let mut image = vec![0; APPEND_START];
        let offset = append_test_page(&mut image, VALUE, 1, &[0; 16]);
        let end = image.len() as u64;
        for format in [FileFormat::V2, FileFormat::Extended(FileCapacity::MiB64)] {
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let mut source = Source::acquire(disk.clone(), &mem)
                .unwrap()
                .with_format(format);
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            let cap = format.capacity() as usize * 2;
            let charge = REGION + OBJECT_HEADER;
            for initial in [cap - charge + 1, usize::MAX] {
                reader.work = initial;
                disk.arm(1, Fault::Error);
                assert_eq!(reader.object(offset, VALUE, end).err(), Some(Error::Limit));
                assert_eq!(reader.work, initial);
                assert_eq!(reader.objects, 0);
                assert_eq!(disk.trace().unwrap().len(), 1);
            }
            disk.clear_fault();
            reader.work = cap - charge;
            assert_eq!(reader.object(offset, VALUE, end).unwrap().end, end);
            assert_eq!(reader.work, cap);
            if format.extended() {
                assert_eq!(reader.extents.get(offset), Some(&end));
                assert!(reader.regions.is_empty());
            } else {
                assert_eq!(reader.regions[(offset / REGION as u64) as usize], 1);
                assert!(reader.extents.get(offset).is_none());
            }
            reader.work = 0;
            disk.arm(1, Fault::Error);
            assert_eq!(
                reader.object(offset, VALUE, end).err(),
                Some(Error::Corrupt)
            );
            assert_eq!(reader.objects, 1);
            assert_eq!(disk.trace().unwrap().len(), 1);
        }
    }

    #[test]
    fn deferred_value_verification_releases_each_refused_allocation() {
        use crate::memory::test_allocator::TestAllocator;
        use crate::storage::{Fault, SimulatedDisk};
        use std::sync::Arc;

        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(Limits::default());
        let mut payload = Vec::from(5u64.to_le_bytes());
        payload.extend_from_slice(&(REGION as u64).to_le_bytes());
        payload.resize(16 + REGION, 0x65);
        let mut image = vec![0; APPEND_START];
        let offset = append_test_page(&mut image, VALUE, 1, &payload);
        let end = image.len() as u64;
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let mut source = Source::acquire(disk.clone(), &mem)
            .unwrap()
            .with_format(FileFormat::V2);
        let live = mem.public_usage().live_bytes;
        // Prefix buffer, region array, then shape cache. Retry with a fresh reader.
        for allowed in 0..=3 {
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            reader.defer_blobs = true;
            disk.arm(usize::MAX, Fault::Error);
            let (result, requests) =
                allocator.count_with_refusal(allowed, || reader.verify_shape(offset, end, 1));
            let reads = disk.trace().unwrap();
            assert_eq!(reads.len(), 2);
            assert_eq!((reads[0].offset, reads[0].len), (offset, OBJECT_HEADER));
            assert_eq!(
                (reads[1].offset, reads[1].len),
                (offset + OBJECT_HEADER as u64, 16)
            );
            if allowed < 3 {
                assert_eq!(
                    result.err(),
                    Some(Error::OutOfMemory),
                    "allowance {allowed}"
                );
                assert_eq!(requests, allowed + 1);
                assert!(reader.shapes.is_empty());
                assert_eq!(reader.objects, usize::from(allowed == 2));
            } else {
                let shape = result.unwrap();
                assert_eq!(
                    (shape.end, shape.weight, shape.depth),
                    (end, payload.len(), 1)
                );
                assert_eq!(requests, 3);
                disk.arm(0, Fault::Error);
                let cached = allocator
                    .with_refusal(0, || reader.verify_shape(offset, end, 1))
                    .unwrap();
                assert_eq!(cached.digest, shape.digest);
                assert!(disk.trace().unwrap().is_empty());
            }
            drop(reader);
            assert_eq!(mem.public_usage().live_bytes, live);
        }
    }

    #[test]
    fn deferred_object_header_uses_extended_capacity_only_for_blobs() {
        use crate::storage::{Fault, FileCapacity, SimulatedDisk};
        let mem = Memory::new(Limits::default()).unwrap();
        let extended = FileFormat::Extended(FileCapacity::MiB256);
        let offset = APPEND_START as u64;
        let first_large_size = MAX_IMAGE_BYTES as u64 + 1;
        for (format, kind, length, accepted) in [
            (extended, blob::BLOB, first_large_size, true),
            (extended, VALUE, first_large_size, false),
            (FileFormat::V2, blob::BLOB, first_large_size, false),
            (extended, blob::BLOB, extended.capacity() - offset, true),
            (extended, blob::BLOB, extended.capacity() + 1, false),
        ] {
            // Exercise header admission in isolation. Any access to the absent body fails.
            let mut image = vec![0; APPEND_START + OBJECT_HEADER];
            let header = &mut image[APPEND_START..];
            header[..8].copy_from_slice(b"WDBOBJ01");
            put32(header, 8, kind);
            put32(header, 12, VERSION);
            put64(header, 16, length - OBJECT_HEADER as u64);
            header[32..48].copy_from_slice(&PAGE_IDENTITY);
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let mut source = Source::acquire(disk.clone(), &mem)
                .unwrap()
                .with_format(format);
            let mut reader =
                strict_page_reader(&mem, &mut source, PAGE_IDENTITY, format.capacity());
            reader.defer_blobs = true;
            disk.arm(1, Fault::Error);
            let result = reader.object(offset, kind, format.capacity());
            if accepted {
                let object = result.unwrap();
                assert!(object.deferred_blob);
                assert_eq!(object.end, offset + length.next_multiple_of(REGION as u64));
                assert_eq!(reader.extents.get(offset), Some(&object.end));
            } else {
                assert_eq!(result.err(), Some(Error::Corrupt));
                assert!(reader.extents.get(offset).is_none());
            }
            let reads = disk.trace().unwrap();
            assert_eq!(reads.len(), 1);
            assert_eq!((reads[0].offset, reads[0].len), (offset, OBJECT_HEADER));
        }
    }

    #[test]
    fn deferred_prefix_requires_a_witness_a_value_and_a_second_region() {
        use crate::storage::{Fault, SimulatedDisk};
        let mem = Memory::new(Limits::default()).unwrap();
        let boundary = REGION - OBJECT_HEADER;
        for (witness, kind, length, deferred) in [
            (true, VALUE, boundary + 1, true),
            (false, VALUE, boundary + 1, false),
            (true, DATA, boundary + 1, false),
            (true, VALUE, boundary, false),
        ] {
            // The structural object's bytes deliberately resemble a byte VALUE.
            // Only the envelope is being verified here.
            let mut payload = vec![0xa6; length];
            put64(&mut payload, 0, 5);
            put64(&mut payload, 8, (length - 16) as u64);
            let mut image = vec![0; APPEND_START];
            let offset = append_test_page(&mut image, kind, 1, &payload);
            let end = image.len() as u64;
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let mut source = Source::acquire(disk.clone(), &mem)
                .unwrap()
                .with_format(FileFormat::V2);
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            reader.defer_blobs = witness;
            disk.arm(usize::MAX, Fault::Error);
            let object = reader.object(offset, kind, end).unwrap();
            assert_eq!(object.deferred_blob, deferred);
            let reads = disk.trace().unwrap();
            let mut expected_reads = vec![(offset, OBJECT_HEADER)];
            if deferred {
                expected_reads.push((offset + OBJECT_HEADER as u64, 16));
            } else {
                expected_reads.extend((offset..end).step_by(REGION).map(|at| (at, REGION)));
            }
            let actual: Vec<_> = reads.iter().map(|read| (read.offset, read.len)).collect();
            assert_eq!(actual, expected_reads);
            let expected = if deferred { &payload[..16] } else { &payload };
            assert_eq!(&object.payload[..], expected);
        }
    }

    #[test]
    fn packed_data_rebases_only_the_current_head_with_identical_wire_bytes() {
        use crate::memory::test_allocator::TestAllocator;
        use crate::storage::SimulatedDisk;
        use std::sync::Arc;

        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(Limits::default());
        let source = Source::acquire(SimulatedDisk::new().unwrap(), &mem)
            .unwrap()
            .with_format(FileFormat::Packed);
        let id = 1u64.to_le_bytes();
        let collection = Collection {
            revision: 1,
            base: None,
            records: Map::new(),
        };
        let before = allocator.requests();
        let collections = Map::new().set(&mem, &id, collection).unwrap();
        let insert_requests = allocator.requests() - before;
        let encode = |revision| {
            let head = Head {
                revision,
                data_revision: 1,
                collections: collections.clone(),
            };
            let mut encoder = Encoder::new(
                &mem,
                PAGE_IDENTITY,
                2,
                APPEND_START as u64,
                AppendBytes::Contiguous(ChargedVec::new()),
                Some(source.clone()),
                CacheState::Owned(ValueCache::new()),
                CacheState::Owned(DataCache::new()),
            );
            let before = allocator.requests();
            let offset = encoder.packed_data(&head, 2, source.clone()).unwrap();
            let requests = allocator.requests() - before;
            let AppendBytes::Contiguous(bytes) = encoder.bytes else {
                unreachable!()
            };
            (offset, bytes, encoder.rebased, requests)
        };

        let (old_offset, old_bytes, old_head, old_requests) = encode(1);
        let (offset, bytes, current_head, requests) = encode(2);
        assert_eq!(old_offset, offset);
        assert_eq!(old_bytes.as_slice(), bytes.as_slice());
        assert!(old_head.is_none());
        let current = current_head.unwrap();
        assert_eq!((current.revision, current.data_revision), (2, 1));
        assert_eq!(current.collections.len(), 1);
        let rebased = current.collections.get(&id).unwrap();
        assert!(matches!(
            &rebased.base,
            Some(Base {
                directory: Backing::Packed(_),
                ..
            })
        ));
        assert_eq!(rebased.revision, 1);
        // Current encoding builds the singleton map and one shared Head.
        assert_eq!(requests, old_requests + insert_requests + 1);
    }

    #[test]
    fn legacy_data_overlay_releases_each_refused_allocation_and_retries_exactly() {
        use crate::memory::test_allocator::TestAllocator;
        use crate::storage::SimulatedDisk;
        use std::sync::Arc;

        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(Limits::default());
        let source = Source::acquire(SimulatedDisk::new().unwrap(), &mem)
            .unwrap()
            .with_format(FileFormat::Packed);
        let tree = mem
            .shared(Tree {
                source,
                branches: ChargedVec::new(),
            })
            .unwrap();
        let key = [0xc5; 2048];
        let record = Record {
            revision: 1,
            value: Value::bytes_new(&mem, &[0x53; 5000]).unwrap(),
        };
        let collection = Collection {
            revision: 1,
            records: Map::new().set_record(&mem, &key, record).unwrap(),
            base: Some(Base::packed(tree, 1)),
        };
        let head = Head {
            revision: 1,
            data_revision: 1,
            collections: Map::new()
                .set(&mem, &1u64.to_le_bytes(), collection)
                .unwrap(),
        };
        let encode = || {
            let mut e = Encoder::new(
                &mem,
                PAGE_IDENTITY,
                1,
                APPEND_START as u64,
                AppendBytes::Contiguous(ChargedVec::new()),
                None,
                CacheState::Owned(ValueCache::new()),
                CacheState::Owned(DataCache::new()),
            );
            let offset = e.data(&head, 2)?;
            let AppendBytes::Contiguous(bytes) = e.bytes else {
                unreachable!()
            };
            Ok((offset, bytes.to_vec()))
        };
        let live = mem.public_usage().live_bytes;
        let before = allocator.requests();
        let baseline = encode().unwrap();
        let requests = allocator.requests() - before;
        let mut payload: Vec<u8> = [1u64, 2, 1, 1, 1, 1, key.len() as u64]
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect();
        payload.extend_from_slice(&key);
        payload.extend_from_slice(&1u64.to_le_bytes());
        payload.extend_from_slice(&(APPEND_START as u64).to_le_bytes());
        let data = &baseline.1[(baseline.0 as usize - APPEND_START)..];
        assert_eq!(u32_at(data, 8), DATA);
        assert_eq!(u64_at(data, 16), payload.len() as u64);
        assert_eq!(&data[OBJECT_HEADER..OBJECT_HEADER + payload.len()], payload);
        for allowed in 0..requests {
            assert_eq!(
                allocator.with_refusal(allowed, encode).err(),
                Some(Error::OutOfMemory),
                "allowance {allowed}"
            );
            assert_eq!(mem.public_usage().live_bytes, live);
        }
        assert_eq!(allocator.with_refusal(requests, encode).unwrap(), baseline);
        assert_eq!(mem.public_usage().live_bytes, live);
    }

    #[test]
    fn cached_value_and_shape_enforce_depth_parent_and_alignment_before_reuse() {
        use crate::storage::{Fault, SimulatedDisk};

        let mem = Memory::new(Limits::default()).unwrap();
        let max_depth = mem.limits().max_depth;
        let mut image = vec![0; APPEND_START];
        let offset = append_test_page(&mut image, VALUE, 1, &[0; 16]);
        let end = image.len() as u64;
        let disk = SimulatedDisk::from_image(&image).unwrap();
        let mut source = Source::acquire(disk.clone(), &mem)
            .unwrap()
            .with_format(FileFormat::V2);
        for shape_only in [false, true] {
            let mut reader = strict_page_reader(&mem, &mut source, PAGE_IDENTITY, end);
            let mut read = |at, bound, depth| -> Result<()> {
                if shape_only {
                    let shape = reader.verify_shape(at, bound, depth)?;
                    assert_eq!((shape.end, shape.depth, shape.weight), (end, 1, 16));
                } else {
                    assert_eq!(reader.value_inner(at, bound, depth)?.kind(), Kind::None);
                }
                Ok(())
            };
            read(offset, end, max_depth).unwrap();
            disk.arm(0, Fault::Error);
            for (at, bound, depth, expected) in [
                (offset, end, max_depth, Ok(())),
                (offset, end, max_depth + 1, Err(Error::Corrupt)),
                (offset, offset, max_depth, Err(Error::Corrupt)),
                (offset + 1, end, max_depth, Err(Error::Corrupt)),
            ] {
                assert_eq!(read(at, bound, depth), expected);
                assert!(disk.trace().unwrap().is_empty());
            }
            disk.clear_fault();
        }
    }

    #[test]
    fn owned_collection_rechecks_row_framing_and_descriptor_after_the_leaf_read() {
        use crate::storage::{Fault, SimulatedDisk};

        let mem = Memory::new(Limits::default()).unwrap();
        let valid = test_row(b'k', 1, 3);
        let mut short_descriptor = valid.clone();
        short_descriptor[17] = 8; // BLOB tag; this inline field is shorter than 25 bytes.
        for (raw, accepted) in [
            (&valid[..valid.len() - 1], false),
            (short_descriptor.as_slice(), false),
            (valid.as_slice(), true),
        ] {
            let mut image = vec![0; APPEND_START];
            let leaf_offset = append_test_page(&mut image, LEAF, 1, raw);
            let branch_offset = append_test_page(&mut image, BRANCH, 1, &leaf_offset.to_le_bytes());
            let end = image.len() as u64;
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let mut src = Source::acquire(disk.clone(), &mem)
                .unwrap()
                .with_format(FileFormat::Packed);
            let mut reader = strict_page_reader(&mem, &mut src, PAGE_IDENTITY, end);
            // Supply cached branch metadata to exercise the owned materializer
            // independently of the earlier packed_leaf parser.
            let mut leaves = ChargedVec::new();
            mem.reserve(&mut leaves, 1).unwrap();
            leaves.push(
                mem.shared(Leaf {
                    first: mem.copy(b"k").unwrap(),
                    last: mem.copy(b"k").unwrap(),
                    len: raw.len(),
                    digest: crc(raw),
                    offset: leaf_offset,
                    end: branch_offset,
                    count: 1,
                    born: 1,
                    max_revision: 1,
                })
                .unwrap(),
            );
            let branch = mem
                .shared(Branch {
                    leaves,
                    offset: branch_offset,
                    end,
                    born: 1,
                })
                .unwrap();
            let slot = reader
                .page_cache
                .index(&mem, reader.region_count, branch_offset, end, false)
                .unwrap();
            reader
                .page_cache
                .save(&mem, slot, VerifiedPage::Branch(branch))
                .unwrap();
            disk.arm(1, Fault::Error);
            let directory = [1u64.to_le_bytes(), branch_offset.to_le_bytes()].concat();
            let result = reader.packed_collection(&mut Cursor::new(&directory), end, 1, 1);
            if accepted {
                let c = result.unwrap();
                assert_eq!(
                    c.records.get(b"k").unwrap().value.as_bytes().unwrap(),
                    b"kkk"
                );
            } else {
                assert_eq!(result.err(), Some(Error::Corrupt));
            }
            let reads = disk.trace().unwrap();
            assert_eq!(reads.len(), 1);
            assert_eq!(
                (reads[0].offset, reads[0].len),
                (leaf_offset + OBJECT_HEADER as u64, raw.len())
            );
        }
    }

    #[test]
    fn object_admission_keeps_the_legacy_count_guard_and_checks_occupied_regions() {
        use crate::storage::{Fault, FileCapacity, SimulatedDisk};

        let mem = Memory::new(Limits::default()).unwrap();
        let mut image = vec![0; APPEND_START];
        let first = append_test_page(&mut image, VALUE, 1, &[0; 16]);
        let next = append_test_page(&mut image, VALUE, 1, &[0; 16]);
        let end = image.len() as u64;
        for format in [FileFormat::V2, FileFormat::Extended(FileCapacity::MiB256)] {
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let mut src = Source::acquire(disk.clone(), &mem)
                .unwrap()
                .with_format(format);
            let mut reader = strict_page_reader(&mem, &mut src, PAGE_IDENTITY, end);
            assert_eq!(reader.object(first, VALUE, end).unwrap().end, next);
            // A nonempty legacy bitmap must still permit the next free region.
            assert_eq!(reader.object(next, VALUE, end).unwrap().end, end);
            disk.arm(1, Fault::Error);
            assert_eq!(reader.object(first, VALUE, end).err(), Some(Error::Corrupt));
            assert_eq!(disk.trace().unwrap().len(), 1);
            assert_eq!(reader.objects, 2);
            drop(reader);

            // Isolate the defensive counter. A full legacy file has five
            // reserved regions and cannot naturally reach MAX_OBJECTS.
            disk.clear_fault();
            let mut reader = strict_page_reader(&mem, &mut src, PAGE_IDENTITY, end);
            reader.objects = MAX_OBJECTS - 1;
            assert_eq!(reader.object(first, VALUE, end).unwrap().end, next);
            assert_eq!(reader.objects, MAX_OBJECTS);
            disk.arm(usize::MAX, Fault::Error);
            let result = reader.object(next, VALUE, end);
            if format.extended() {
                assert_eq!(result.unwrap().end, end);
                assert_eq!(disk.trace().unwrap().len(), 2);
                assert_eq!(reader.objects, MAX_OBJECTS + 1);
            } else {
                assert_eq!(result.err(), Some(Error::Corrupt));
                assert_eq!(disk.trace().unwrap().len(), 1);
                assert_eq!(reader.objects, MAX_OBJECTS);
            }
        }
    }
}

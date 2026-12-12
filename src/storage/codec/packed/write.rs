use super::*;

#[derive(Clone, Copy)]
enum Change<'a> {
    Record(Option<&'a Record>),
    Blob(Blob),
}
type Edit<'a> = (&'a [u8], Change<'a>);

// A builder is scoped to a single collection. Only the input leaf containing an
// edit is decoded; undisturbed siblings and branches keep their physical offsets.
struct Builder<'a, 'm> {
    encoder: &'a mut Encoder<'m>,
    leaf: Writer<'m>,
    row: Writer<'m>,
    first: std::ops::Range<usize>,
    last: std::ops::Range<usize>,
    born: u64,
    count: usize,
    max_revision: u64,
    leaves: ChargedVec<Shared<Leaf>>,
    branches: ChargedVec<Shared<Branch>>,
}
impl<'a, 'm> Builder<'a, 'm> {
    fn new(e: &'a mut Encoder<'m>, born: u64) -> Self {
        let mem = e.mem;
        Self {
            born,
            encoder: e,
            leaf: Writer::new(mem),
            row: Writer::new(mem),
            first: 0..0,
            last: 0..0,
            count: 0,
            max_revision: 0,
            leaves: ChargedVec::new(),
            branches: ChargedVec::new(),
        }
    }
    fn finish_branch(&mut self) -> Result<()> {
        if self.leaves.is_empty() {
            return Ok(());
        }
        let mut payload = Writer::new(self.encoder.mem);
        for l in &self.leaves {
            payload.int(l.offset)?;
        }
        let (offset, end) = self
            .encoder
            .object_born(BRANCH, &payload.bytes, self.born)?;
        let leaves = std::mem::replace(&mut self.leaves, ChargedVec::new());
        let b = self.encoder.mem.shared(Branch {
            leaves,
            offset,
            end,
            born: self.born,
        })?;
        self.push_branch(b)
    }
    fn push_branch(&mut self, b: Shared<Branch>) -> Result<()> {
        self.encoder.mem.reserve_geometric(
            &mut self.branches,
            1,
            if self.encoder.packed.as_ref().is_some_and(|s| s.3.extended()) {
                self.encoder.mem.limits().max_collection_keys
            } else {
                MAX_OBJECTS
            },
        )?;
        self.branches.push(b);
        Ok(())
    }
    fn push_leaf(&mut self, l: Shared<Leaf>) -> Result<()> {
        if self.leaves.len() == FANOUT {
            self.finish_branch()?;
        }
        self.encoder
            .mem
            .reserve_geometric(&mut self.leaves, 1, FANOUT)?;
        self.leaves.push(l);
        Ok(())
    }
    fn finish_leaf(&mut self) -> Result<()> {
        if self.count == 0 {
            return Ok(());
        }
        let raw = &self.leaf.bytes;
        let (offset, end) = self.encoder.object_born(LEAF, raw, self.born)?;
        let mem = self.encoder.mem;
        let leaf = mem.shared(Leaf {
            first: mem.copy(&raw[self.first.clone()])?,
            last: mem.copy(&raw[self.last.clone()])?,
            offset,
            end,
            len: raw.len(),
            digest: crc(raw),
            count: self.count,
            max_revision: self.max_revision,
            born: self.born,
        })?;
        self.count = 0;
        self.max_revision = 0;
        self.leaf.bytes.clear();
        self.push_leaf(leaf)
    }
    fn emit(&mut self, key: &[u8], revision: u64, raw: &[u8]) -> Result<()> {
        let row_len = 16usize
            .checked_add(key.len())
            .and_then(|n| n.checked_add(raw.len()))
            .ok_or(Error::Limit)?;
        if self.count > 0 && self.leaf.bytes.len() + row_len > LEAF_BYTES {
            self.finish_leaf()?;
        }
        self.leaf.short(key.len())?;
        let start = self.leaf.bytes.len();
        self.leaf.add(key)?;
        self.last = start..self.leaf.bytes.len();
        if self.count == 0 {
            self.first = self.last.clone();
        }
        self.leaf.int(revision)?;
        self.leaf.small_bytes(raw)?;
        self.count += 1;
        self.max_revision = self.max_revision.max(revision);
        Ok(())
    }
    fn edit(&mut self, (key, change): Edit<'_>) -> Result<()> {
        let record = match change {
            Change::Blob(blob) => return self.emit(key, self.born, &blob.bytes()),
            Change::Record(record) => record,
        };
        if let Some(r) = record {
            if self.encoder.packed.as_ref().is_some_and(|s| s.3.extended())
                && r.value.kind() == Kind::Bytes
                && r.value.as_bytes()?.len() > LEAF_BYTES
            {
                let blob = Blob::write(self.encoder, r.value.as_bytes()?, r.revision)?;
                return self.emit(key, r.revision, &blob.bytes());
            }
            let mut row = std::mem::replace(&mut self.row, Writer::new(self.encoder.mem));
            row.bytes.clear();
            encode_value(&mut row, &r.value)?;
            self.emit(key, r.revision, &row.bytes)?;
            self.row = row;
        }
        Ok(())
    }
    fn rewrite(&mut self, src: &Source, l: &Leaf, mut edits: &[Edit<'_>]) -> Result<()> {
        let mem = self.encoder.mem;
        let raw = src.access(|io| l.read(io, mem))?;
        let mut rows = Cursor::new(&raw);
        while rows.pos < raw.len() {
            let r = entry(mem, &mut rows)?;
            while let Some((&e, rest)) = edits.split_first()
                && e.0 < r.key
            {
                self.edit(e)?;
                edits = rest;
            }
            if let Some((&e, rest)) = edits.split_first()
                && e.0 == r.key
            {
                self.edit(e)?;
                edits = rest;
            } else {
                self.emit(r.key, r.revision, r.value)?;
            }
        }
        for &e in edits {
            self.edit(e)?;
        }
        self.finish_leaf()
    }
    fn patch(&mut self, t: &Tree, mut edits: &[Edit<'_>]) -> Result<()> {
        for (i, b) in t.branches.iter().enumerate() {
            let n = t.branches.get(i + 1).map_or(edits.len(), |next| {
                edits.partition_point(|e| e.0 < next.first())
            });
            let (mut changes, rest) = edits.split_at(n);
            edits = rest;
            if changes.is_empty() {
                self.push_branch(b.clone())?;
                continue;
            }
            for (i, l) in b.leaves.iter().enumerate() {
                let n = b.leaves.get(i + 1).map_or(changes.len(), |next| {
                    changes.partition_point(|e| e.0 < next.first.as_slice())
                });
                let (in_leaf, rest) = changes.split_at(n);
                changes = rest;
                if in_leaf.is_empty() {
                    self.push_leaf(l.clone())?;
                } else {
                    self.rewrite(&t.source, l, in_leaf)?;
                }
            }
            self.finish_branch()?;
        }
        // The empty tree has no key boundaries yet.
        for &e in edits {
            self.edit(e)?;
        }
        Ok(())
    }
}
impl Encoder<'_> {
    fn packed_collection(&mut self, c: &Collection, source: &Source) -> Result<Shared<Tree>> {
        let mem = self.mem;
        let old = match &c.base {
            Some(Base {
                directory: Backing::Packed(tree),
                deleted,
                ..
            }) => {
                let same_source = tree.source.id() == source.id();
                if c.records.len() == 0 && deleted.len() == 0 {
                    if same_source {
                        return Ok(tree.clone());
                    }
                    if tree.source.3.extended() == source.3.extended() {
                        return self.copy_tree(tree, source);
                    }
                }
                same_source.then_some((tree, deleted))
            }
            _ => None,
        };
        let mut build = Builder::new(self, c.revision);
        if c.base.is_some() && old.is_none() {
            c.visit_paged(mem, |k, r| {
                let revision = r.revision();
                let value = r.load(mem)?;
                build.edit((k, Change::Record(Some(&Record { revision, value }))))
            })?;
        } else {
            let mut edits = ChargedVec::new();
            mem.reserve(
                &mut edits,
                c.records.len() + old.map_or(0, |(_, d)| d.len()),
            )?;
            c.records.visit(&mut |k, r| {
                edits.push((k, Change::Record(Some(r))));
                Ok(())
            })?;
            if let Some((_, deleted)) = old {
                deleted.visit(&mut |k, _| {
                    edits.push((k, Change::Record(None)));
                    Ok(())
                })?;
            }
            edits.sort_unstable_by(|a, b| a.0.cmp(b.0));
            if let Some((t, _)) = old {
                build.patch(t, &edits)?;
            } else {
                for e in edits {
                    build.edit(e)?;
                }
            }
        }
        build.finish_leaf()?;
        build.finish_branch()?;
        mem.shared(Tree {
            source: source.clone(),
            branches: build.branches,
        })
    }
    pub(in crate::storage::codec) fn packed_data(
        &mut self,
        head: &Head,
        next_collection: u64,
        source: Source,
    ) -> Result<u64> {
        let mem = self.mem;
        let mut rows = ChargedVec::new();
        mem.reserve(&mut rows, head.collections.len())?;
        head.collections.visit(&mut |k, c| {
            rows.push((
                u64::from_le_bytes(k.try_into().map_err(|_| Error::Invalid)?),
                c,
            ));
            Ok(())
        })?;
        rows.sort_unstable_by_key(|r| r.0);
        let mut w = Writer::new(mem);
        w.int(head.data_revision)?;
        w.int(next_collection)?;
        w.int(rows.len() as u64)?;
        let mut collections = Map::new();
        for (id, c) in rows {
            let tree = self.packed_collection(c, &source)?;
            w.int(id)?;
            w.int(c.revision)?;
            w.int(c.len() as u64)?;
            w.int(tree.branches.len() as u64)?;
            for b in &tree.branches {
                w.int(b.offset)?;
            }
            if head.revision == self.revision {
                collections = collections.set(
                    mem,
                    &id.to_le_bytes(),
                    Collection {
                        records: Map::new(),
                        revision: c.revision,
                        base: Some(Base::packed(tree, c.len())),
                    },
                )?;
            }
        }
        let (offset, _) = self.object_born(DATA, &w.bytes, head.data_revision)?;
        if head.revision == self.revision {
            self.rebased = Some(mem.shared(Head {
                revision: head.revision,
                data_revision: head.data_revision,
                collections,
            })?);
        }
        self.cache_data(head.data_revision, next_collection, offset)
    }
}

impl crate::storage::Storage {
    /// Append only outside the selected generation. Publication later flushes this
    /// object and the path-copied pages before selecting their new catalog.
    pub(crate) fn stage_blob(
        &mut self,
        mem: &Memory,
        collection: &Collection,
        key: &[u8],
        born: u64,
        length: usize,
        reader: &mut dyn std::io::Read,
    ) -> Result<Collection> {
        let Some(Base {
            directory: Backing::Packed(tree),
            ..
        }) = &collection.base
        else {
            return Err(Error::UnsupportedFormat);
        };
        let source = tree.source.clone();
        if !source.3.extended() {
            return Err(Error::UnsupportedFormat);
        }
        let exists = tree.revision(mem, key)?.is_some();
        let count = collection
            .len()
            .checked_add(usize::from(!exists))
            .filter(|&n| n <= mem.limits().max_collection_keys)
            .ok_or(Error::Limit)?;
        let start = self.space()?.next_append_offset;
        let (blob, end) =
            Blob::append_stream(mem, &source, start, self.identity, born, length, reader)?;
        let mut encoder = Encoder::new(
            mem,
            self.identity,
            born,
            end,
            AppendBytes::FreshFile(FreshAppend::direct(source.clone(), end)),
            Some(source.clone()),
            CacheState::Owned(ValueCache::new()),
            CacheState::Owned(DataCache::new()),
        );
        let mut builder = Builder::new(&mut encoder, born);
        builder.patch(tree, &[(key, Change::Blob(blob))])?;
        builder.finish_leaf()?;
        builder.finish_branch()?;
        let tree = mem.shared(Tree {
            source,
            branches: builder.branches,
        })?;
        Ok(Collection {
            base: Some(Base::packed(tree, count)),
            records: Map::new(),
            revision: born,
        })
    }
}

// Offsets are local to an image. During a fresh copy, retain the relocation
// table across the current and historical catalogs so their common pages are
// emitted once. It is dropped before destination verification.
pub(in crate::storage::codec) struct Relocation {
    source: usize,
    pages: extents::Offsets<VerifiedPage>,
    blobs: extents::Offsets<Blob>,
}
impl Relocation {
    pub(in crate::storage::codec) fn new() -> Self {
        Self {
            source: 0,
            pages: extents::Offsets::new(),
            blobs: extents::Offsets::new(),
        }
    }
    fn select(&mut self, source: usize) {
        if self.source != source {
            self.pages = extents::Offsets::new();
            self.blobs = extents::Offsets::new();
            self.source = source;
        }
    }
}

impl Encoder<'_> {
    fn relocate_blobs(&mut self, src: &Source, raw: &mut [u8]) -> Result<()> {
        let mut pos = 0;
        while pos < raw.len() {
            let mut cursor = Cursor::new(&raw[pos..]);
            let entry = entry(self.mem, &mut cursor)?;
            let blob = Blob::parse(entry.value)?;
            pos += cursor.pos;
            if let Some(blob) = blob {
                let new = if let Some(copy) = self.relocation.blobs.get(blob.offset) {
                    *copy
                } else {
                    let copy = match &mut self.bytes {
                        AppendBytes::FreshFile(writer) => {
                            writer.flush()?;
                            let (copy, end) =
                                blob.relocate(src, &writer.destination, self.mem, writer.offset)?;
                            writer.offset = end;
                            self.end = end;
                            copy
                        }
                        _ => {
                            let (born, data) = src.access(|io| blob.read(io, self.mem))?;
                            Blob::write(self, &data, born)?
                        }
                    };
                    self.relocation.blobs.insert(self.mem, blob.offset, copy)?;
                    copy
                };
                let descriptor = new.bytes();
                raw[pos - descriptor.len()..pos].copy_from_slice(&descriptor);
            }
        }
        Ok(())
    }
    fn copy_tree(&mut self, tree: &Tree, destination: &Source) -> Result<Shared<Tree>> {
        let mem = self.mem;
        let mut branches = ChargedVec::new();
        mem.reserve(&mut branches, tree.branches.len())?;
        self.relocation.select(tree.source.id());
        for b in &tree.branches {
            if let Some(VerifiedPage::Branch(old)) = self.relocation.pages.get(b.offset) {
                branches.push(old.clone());
                continue;
            }
            let mut leaves = ChargedVec::new();
            mem.reserve(&mut leaves, b.leaves.len())?;
            let mut pointers = Writer::new(mem);
            for l in &b.leaves {
                let copy =
                    if let Some(VerifiedPage::Leaf(old)) = self.relocation.pages.get(l.offset) {
                        old.clone()
                    } else {
                        let mut raw = tree.source.access(|io| l.read(io, mem))?;
                        if tree.source.3.extended() {
                            self.relocate_blobs(&tree.source, &mut raw)?;
                        }

                        let (offset, end) = self.object_born(LEAF, &raw, l.born)?;
                        let copy = mem.shared(Leaf {
                            first: mem.copy(&l.first)?,
                            last: mem.copy(&l.last)?,
                            offset,
                            end,
                            len: l.len,
                            digest: crc(&raw),
                            count: l.count,
                            max_revision: l.max_revision,
                            born: l.born,
                        })?;
                        self.relocation.pages.insert(
                            mem,
                            l.offset,
                            VerifiedPage::Leaf(copy.clone()),
                        )?;
                        copy
                    };
                pointers.int(copy.offset)?;
                leaves.push(copy);
            }
            let (offset, end) = self.object_born(BRANCH, &pointers.bytes, b.born)?;
            let copy = mem.shared(Branch {
                offset,
                end,
                born: b.born,
                leaves,
            })?;
            self.relocation
                .pages
                .insert(mem, b.offset, VerifiedPage::Branch(copy.clone()))?;
            branches.push(copy);
        }
        mem.shared(Tree {
            source: destination.clone(),
            branches,
        })
    }
}

// Logical rows arrive in key order. Build physical pages directly in a
// private file; roots and the publication header are written only at the end.
pub(crate) struct LogicalStage {
    pub(crate) source: Source,
    pub(crate) identity: [u8; 16],
    pub(crate) end: u64,
}
pub(crate) struct LogicalRows<'a, 'm>(Builder<'a, 'm>);
impl LogicalRows<'_, '_> {
    pub(crate) fn value(&mut self, key: &[u8], revision: u64, value: Value) -> Result<()> {
        self.0
            .edit((key, Change::Record(Some(&Record { revision, value }))))
    }
    pub(crate) fn blob(
        &mut self,
        key: &[u8],
        revision: u64,
        len: usize,
        mut fill: impl FnMut(&mut [u8]) -> Result<()>,
    ) -> Result<()> {
        let e = &mut self.0.encoder;
        if len <= LEAF_BYTES {
            let mut bytes = [0; LEAF_BYTES];
            fill(&mut bytes[..len])?;
            let value = Value::bytes_new(e.mem, &bytes[..len])?;
            return self.value(key, revision, value);
        }
        let AppendBytes::FreshFile(writer) = &mut e.bytes else {
            return Err(Error::Invalid);
        };
        let (blob, end) = Blob::append_chunks(
            e.mem,
            &writer.destination,
            writer.offset,
            e.identity,
            revision,
            len,
            fill,
        )?;
        writer.offset = end;
        e.end = end;
        self.0.emit(key, revision, &blob.bytes())
    }
}
impl LogicalStage {
    pub(crate) fn collection(
        &mut self,
        mem: &Memory,
        revision: u64,
        count: usize,
        mut row: impl FnMut(&mut LogicalRows<'_, '_>) -> Result<()>,
    ) -> Result<Base> {
        let mut encoder = Encoder::new(
            mem,
            self.identity,
            revision,
            self.end,
            AppendBytes::FreshFile(FreshAppend::direct(self.source.clone(), self.end)),
            Some(self.source.clone()),
            CacheState::Owned(ValueCache::new()),
            CacheState::Owned(DataCache::new()),
        );
        let mut rows = LogicalRows(Builder::new(&mut encoder, revision));
        for _ in 0..count {
            row(&mut rows)?;
        }
        rows.0.finish_leaf()?;
        rows.0.finish_branch()?;
        let tree = mem.shared(Tree {
            source: self.source.clone(),
            branches: rows.0.branches,
        })?;
        self.end = encoder.end;
        Ok(Base::packed(tree, count))
    }
}

#[cfg(test)]
mod relocation_tests {
    use super::*;
    use crate::Limits;
    use crate::storage::{FileCapacity, SimulatedDisk};

    #[test]
    fn relocation_checks_each_row_and_copies_exact_blob_bytes_in_every_append_mode() {
        let mem = Memory::new(Limits::default()).unwrap();
        let format = FileFormat::Extended(FileCapacity::MiB64);
        let source = Source::acquire(SimulatedDisk::new().unwrap(), &mem)
            .unwrap()
            .with_format(format);
        let identity = [0x38; 16];
        let body = vec![0xaa; REGION + 7];
        let (blob, start) = Blob::append_stream(
            &mem,
            &source,
            APPEND_START as u64,
            identity,
            3,
            body.len(),
            &mut &body[..],
        )
        .unwrap();
        let mut original = vec![0; (start - blob.offset) as usize];
        source
            .access(|io| read_all(io, blob.offset, &mut original))
            .unwrap();

        let row = |value: &[u8]| {
            let mut bytes = Vec::from(1u32.to_le_bytes());
            bytes.push(b'k');
            bytes.extend_from_slice(&3u64.to_le_bytes());
            bytes.extend_from_slice(&(value.len() as u32).to_le_bytes());
            bytes.extend_from_slice(value);
            bytes
        };
        let dst = Source::acquire(SimulatedDisk::new().unwrap(), &mem)
            .unwrap()
            .with_format(format);
        for bytes in [
            AppendBytes::FreshFile(FreshAppend::direct(dst.clone(), start)),
            AppendBytes::Contiguous(ChargedVec::new()),
            AppendBytes::Segmented(ChargedVec::new()),
        ] {
            let mut encoder = Encoder::new(
                &mem,
                identity,
                5,
                start,
                bytes,
                Some(dst.clone()),
                CacheState::Owned(ValueCache::new()),
                CacheState::Owned(DataCache::new()),
            );
            for mut invalid in [vec![1], row(&blob.bytes()[..24])] {
                let before = invalid.clone();
                assert_eq!(
                    encoder.relocate_blobs(&source, &mut invalid),
                    Err(Error::Corrupt)
                );
                assert_eq!(invalid, before);
                assert_eq!(encoder.end, start);
            }
            let inline = row(&[0]);
            let mut entries = inline.clone();
            entries.extend_from_slice(&row(&blob.bytes()));
            encoder.relocate_blobs(&source, &mut entries).unwrap();
            let mut descriptor = blob.bytes();
            put64(&mut descriptor, 1, start);
            let mut expected = inline;
            expected.extend_from_slice(&row(&descriptor));
            assert_eq!(entries, expected);
            assert_eq!(encoder.end, start + original.len() as u64);
            let copy = match encoder.bytes {
                AppendBytes::FreshFile(_) => {
                    let mut copied = vec![0; original.len()];
                    dst.access(|io| read_all(io, start, &mut copied)).unwrap();
                    copied
                }
                AppendBytes::Contiguous(bytes) => bytes.to_vec(),
                AppendBytes::Segmented(parts) => {
                    parts.iter().flat_map(|p| p.iter().copied()).collect()
                }
            };
            assert_eq!(copy, original);
        }
    }
}

#[cfg(test)]
mod builder_tests {
    use super::*;
    use crate::Limits;
    use crate::storage::{FileCapacity, SimulatedDisk};

    fn encoder(mem: &Memory, source: Option<Source>) -> Encoder<'_> {
        Encoder::new(
            mem,
            [0x27; 16],
            2,
            APPEND_START as u64,
            AppendBytes::Contiguous(ChargedVec::new()),
            source,
            CacheState::Owned(ValueCache::new()),
            CacheState::Owned(DataCache::new()),
        )
    }

    #[test]
    fn branch_accumulation_selects_the_limit_from_the_output_format() {
        for maximum in [1, MAX_OBJECTS + 1] {
            let mem = Memory::new(Limits {
                max_collection_keys: maximum,
                ..Limits::default()
            })
            .unwrap();
            let source = Source::acquire(SimulatedDisk::new().unwrap(), &mem).unwrap();
            for format in [
                None,
                Some(FileFormat::Packed),
                Some(FileFormat::Extended(FileCapacity::MiB256)),
            ] {
                let mut e = encoder(&mem, format.map(|f| source.clone().with_format(f)));
                let mut builder = Builder::new(&mut e, 2);
                builder.emit(b"k", 2, &[0]).unwrap();
                builder.finish_leaf().unwrap();
                builder.finish_branch().unwrap();
                let branch = builder.branches[0].clone();
                // Repeat a shared branch to isolate the directory vector's cap.
                let cap = if matches!(format, Some(FileFormat::Extended(_))) {
                    maximum
                } else {
                    MAX_OBJECTS
                };
                for _ in 1..cap {
                    builder.push_branch(branch.clone()).unwrap();
                }
                assert_eq!(builder.push_branch(branch.clone()), Err(Error::Limit));
                assert_eq!(builder.branches.len(), cap);
                assert!(builder.branches[cap - 1].ptr_eq(&branch));
            }
        }
    }

    #[test]
    fn rewrite_refuses_truncated_framing_before_emitting_and_retries_exactly() {
        let mem = Memory::new(Limits::default()).unwrap();
        let start = APPEND_START as u64;
        let source = Source::acquire(SimulatedDisk::new().unwrap(), &mem)
            .unwrap()
            .with_format(FileFormat::Packed);
        let mut raw = Vec::from(1u32.to_le_bytes());
        raw.push(b'k');
        raw.extend_from_slice(&2u64.to_le_bytes());
        raw.extend_from_slice(&1u32.to_le_bytes());
        raw.push(0); // Inline None.
        let mut e = encoder(&mem, Some(source.clone()));
        let mut builder = Builder::new(&mut e, 2);
        for length in [raw.len() - 1, raw.len()] {
            let bytes = &raw[..length];
            source
                .access(|io| write_all(io, start + OBJECT_HEADER as u64, bytes))
                .unwrap();
            let leaf = Leaf {
                offset: start,
                end: start + REGION as u64,
                len: length,
                digest: crc(bytes),
                count: 1,
                born: 2,
                max_revision: 2,
                first: mem.copy(b"k").unwrap(),
                last: mem.copy(b"k").unwrap(),
            };
            let result = builder.rewrite(&source, &leaf, &[]);
            if length < raw.len() {
                assert_eq!(result, Err(Error::Corrupt));
                assert_eq!(builder.encoder.end, start);
                assert_eq!(builder.count, 0);
                assert!(builder.leaves.is_empty());
            } else {
                result.unwrap();
                assert_eq!(builder.leaves.len(), 1);
                let AppendBytes::Contiguous(out) = &builder.encoder.bytes else {
                    unreachable!()
                };
                assert_eq!(&out[OBJECT_HEADER..OBJECT_HEADER + length], bytes);
                assert_eq!(builder.leaves[0].digest, crc(bytes));
            }
        }
    }
}

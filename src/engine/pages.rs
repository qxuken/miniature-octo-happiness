use super::*;
use crate::storage::codec::packed::Tree;
use crate::storage::codec::paging::{Directory, Graph};

#[derive(Clone)]
pub(crate) enum Backing {
    Legacy(Shared<Directory>),
    Packed(Shared<Tree>),
}
impl Backing {
    fn revision(&self, mem: &Memory, key: &[u8]) -> Result<Option<u64>> {
        match self {
            Self::Legacy(d) => Ok(d.find(mem, key)?.map(|r| r.0)),
            Self::Packed(t) => t.revision(mem, key),
        }
    }
    fn find(&self, mem: &Memory, key: &[u8]) -> Result<Option<Row<'_>>> {
        match self {
            Self::Legacy(d) => Ok(d.find(mem, key)?.map(|(revision, offset)| Row::Disk {
                graph: &d.graph,
                revision,
                offset,
            })),
            Self::Packed(t) => Ok(t.find(mem, key)?.map(Row::Packed)),
        }
    }
    fn visit(&self, mem: &Memory, mut f: impl FnMut(&[u8], Row<'_>) -> Result<()>) -> Result<()> {
        match self {
            Self::Legacy(d) => d.visit(mem, |k, revision, offset| {
                f(
                    k,
                    Row::Disk {
                        graph: &d.graph,
                        revision,
                        offset,
                    },
                )
            }),
            Self::Packed(t) => t.visit(mem, |k, r| f(k, Row::Packed(r))),
        }
    }
}
#[derive(Clone)]
pub(crate) struct Base {
    pub(crate) directory: Backing,
    pub(crate) deleted: Map<()>,
    len: usize,
}
impl Base {
    pub(crate) fn packed(tree: Shared<Tree>, len: usize) -> Self {
        Self {
            directory: Backing::Packed(tree),
            deleted: Map::new(),
            len,
        }
    }
    pub(crate) fn new(directory: Shared<Directory>, len: usize) -> Self {
        Self {
            directory: Backing::Legacy(directory),
            deleted: Map::new(),
            len,
        }
    }
}
pub(crate) enum Row<'a> {
    Memory(&'a Record),
    Packed(Record),
    Disk {
        graph: &'a Graph,
        offset: u64,
        revision: u64,
    },
}
impl Row<'_> {
    pub(crate) fn revision(&self) -> u64 {
        match self {
            Self::Memory(r) => r.revision,
            Self::Packed(r) => r.revision,
            Self::Disk { revision, .. } => *revision,
        }
    }
    pub(crate) fn load(&self, mem: &Memory) -> Result<Value> {
        match self {
            Self::Memory(r) => Ok(r.value.clone()),
            Self::Packed(r) => Ok(r.value.clone()),
            Self::Disk { graph, offset, .. } => graph.load(mem, *offset),
        }
    }
}
impl Collection {
    pub(crate) fn len(&self) -> usize {
        self.base.as_ref().map_or(self.records.len(), |b| b.len)
    }
    fn row(&self, mem: &Memory, key: &[u8]) -> Result<Option<Row<'_>>> {
        if let Some(r) = self.records.get(key) {
            return Ok(Some(Row::Memory(r)));
        }
        let Some(b) = &self.base else { return Ok(None) };
        if b.deleted.get(key).is_some() {
            return Ok(None);
        }
        b.directory.find(mem, key)
    }
    pub(super) fn lookup(&self, mem: &Memory, key: &[u8]) -> Result<Option<Value>> {
        self.row(mem, key)?.map(|r| r.load(mem)).transpose()
    }
    pub(super) fn record_revision(&self, mem: &Memory, key: &[u8]) -> Result<Option<u64>> {
        if let Some(r) = self.records.get(key) {
            return Ok(Some(r.revision));
        }
        match &self.base {
            Some(b) if b.deleted.get(key).is_none() => b.directory.revision(mem, key),
            _ => Ok(None),
        }
    }
    // Only unpublished collection clones are mutated. Allocation or I/O failure drops the clone.
    pub(super) fn edit(
        &mut self,
        mem: &Memory,
        key: &[u8],
        value: Option<&Value>,
        revision: u64,
    ) -> Result<()> {
        if let Some(b) = &mut self.base {
            let overlay = self.records.get(key).is_some();
            let visible = b.deleted.get(key).is_none();
            let from_disk = visible
                && (value.is_none() || !overlay)
                && b.directory.revision(mem, key)?.is_some();
            let exists = overlay || from_disk;
            if value.is_some() && !exists {
                if b.len >= mem.limits().max_collection_keys {
                    return Err(Error::Limit);
                }
                b.len += 1;
            }
            if value.is_none() && exists {
                b.len -= 1;
                if from_disk {
                    b.deleted = b.deleted.set_record(mem, key, ())?;
                }
            }
            if value.is_some() {
                b.deleted = b.deleted.remove(mem, key)?;
            }
        }
        self.records = match value {
            Some(value) => self.records.set_record(
                mem,
                key,
                Record {
                    revision,
                    value: value.clone(),
                },
            )?,
            None => self.records.remove(mem, key)?,
        };
        Ok(())
    }
    // Merge the already sorted disk pages with the usually small set of edited records.
    pub(crate) fn visit_paged(
        &self,
        mem: &Memory,
        mut visit: impl FnMut(&[u8], Row<'_>) -> Result<()>,
    ) -> Result<()> {
        let b = self.base.as_ref().ok_or(Error::Invalid)?;
        let mut edits = ChargedVec::new();
        mem.reserve(&mut edits, self.records.len())?;
        self.records.visit(&mut |k, v| {
            edits.push((k, v));
            Ok(())
        })?;
        edits.sort_unstable_by(|a, b| a.0.cmp(b.0));
        let mut edits = edits.as_slice().iter().copied().peekable();
        b.directory.visit(mem, |key, row| {
            while edits.peek().is_some_and(|(k, _)| *k < key) {
                let (k, v) = edits.next().unwrap();
                visit(k, Row::Memory(v))?;
            }
            if edits.peek().is_some_and(|(k, _)| *k == key) {
                let (_, v) = edits.next().unwrap();
                visit(key, Row::Memory(v))?;
            } else if b.deleted.get(key).is_none() {
                visit(key, row)?;
            }
            Ok(())
        })?;
        for (k, v) in edits {
            visit(k, Row::Memory(v))?;
        }
        Ok(())
    }
    pub(super) fn visit_values(
        &self,
        mem: &Memory,
        mut visit: impl FnMut(&[u8], &Value) -> Result<()>,
    ) -> Result<()> {
        if self.base.is_none() {
            for (k, r) in self
                .records
                .borrowed_entries(mem, mem.limits().max_transaction_bytes)?
            {
                visit(k, &r.value)?;
            }
            return Ok(());
        }
        // Consecutive aliases are common in directories. Keep one value alive
        // during traversal and release it before loading a different object.
        let mut last: Option<(u64, Value)> = None;
        self.visit_paged(mem, |key, row| match row {
            Row::Memory(r) => visit(key, &r.value),
            Row::Packed(r) => visit(key, &r.value),
            Row::Disk { graph, offset, .. } => {
                if let Some((old, v)) = &last
                    && *old == offset
                {
                    return visit(key, v);
                }
                drop(last.take());
                let v = graph.load(mem, offset)?;
                visit(key, &v)?;
                last = Some((offset, v));
                Ok(())
            }
        })
    }
    fn paged_rows<K>(
        &self,
        mem: &Memory,
        copy: impl Fn(&[u8]) -> Result<K>,
    ) -> Result<ChargedVec<(K, Value)>> {
        let limit = mem.limits().max_transaction_bytes;
        let mut used = self
            .len()
            .checked_mul(std::mem::size_of::<(Vec<u8>, Value)>())
            .ok_or(Error::Limit)?;
        if used > limit {
            return Err(Error::Limit);
        }
        self.visit_paged(mem, |k, _| {
            used = used
                .checked_add(k.len())
                .filter(|n| *n <= limit)
                .ok_or(Error::Limit)?;
            Ok(())
        })?;
        let mut out = ChargedVec::new();
        mem.reserve(&mut out, self.len())?;
        self.visit_values(mem, |k, value| {
            out.push((copy(k)?, value.clone()));
            Ok(())
        })?;
        Ok(out)
    }
    pub(super) fn rows_owned(&self, mem: &Memory) -> Result<OwnedRows> {
        if self.base.is_some() {
            self.paged_rows(mem, |k| mem.copy(k))
        } else {
            self.records.materialize_owned(mem, |r| r.value.clone())
        }
    }
    pub(super) fn rows(&self, mem: &Memory) -> Result<Rows> {
        if self.base.is_some() {
            self.paged_rows(mem, |k| mem.copy_external(k))?
                .into_external()
        } else {
            self.records.materialize(mem, |r| r.value.clone())
        }
    }
}

impl Database {
    /// Atomically replace one byte value from exactly `length` bytes of input.
    /// Large streams require format 4. Value and transaction size limits still
    /// apply to the logical length. The reader must not reenter the writer.
    /// Interrupted appends can leave unreachable space reclaimed by compaction.
    pub fn put_blob(
        &self,
        id: CollectionId,
        k: &[u8],
        length: u64,
        mut input: impl std::io::Read,
    ) -> Result<u64> {
        let len = usize::try_from(length).map_err(|_| Error::Limit)?;
        let weight = Value::bytes_weight(&self.mem, len)?;
        let mut tx = self.begin_with_validation(Validation::Records);
        tx.observe(id, k)?;
        if self.limits().max_writes == 0 {
            return Err(Error::Limit);
        }
        tx.charge(write_charge(k.len(), weight))?;
        if len <= crate::storage::codec::packed::LEAF_BYTES {
            let mut bytes = ChargedVec::new();
            self.mem.reserve(&mut bytes, len)?;
            bytes.resize(len, 0);
            input.read_exact(&mut bytes).map_err(|_| Error::Io)?;
            tx.put(id, k, &Value::owned_bytes(&self.mem, bytes)?)?;
            return tx.commit();
        }
        let mut publication = self.publication_state()?;
        let state = &publication.state;
        tx.validate(&state.head)?;
        let revision = state.head.revision.checked_add(1).ok_or(Error::Exhausted)?;
        let storage = publication
            .storage
            .as_mut()
            .ok_or(Error::UnsupportedFormat)?;
        let updated = storage.stage_blob(
            &self.mem,
            collection(&state.head, id)?,
            k,
            revision,
            len,
            &mut input,
        )?;
        let collections = state
            .head
            .collections
            .set(&self.mem, &id.id.to_le_bytes(), updated)?;
        let head = self.mem.shared(Head {
            revision,
            data_revision: revision,
            collections,
        })?;
        let next_collection = state.next_collection;
        publication.publish(head, next_collection, None)?;
        Ok(revision)
    }
}

impl Snapshot<'_> {
    /// Stream a byte value into a sink. Returns its length, or None for a
    /// missing key. Output is verified only on success: a failing sink or a
    /// corrupt object can leave a partial or unverified prefix in the sink.
    pub fn copy_blob(
        &self,
        id: CollectionId,
        k: &[u8],
        mut output: impl std::io::Write,
    ) -> Result<Option<u64>> {
        self.db.check_collection(id)?;
        key(self.db, k)?;
        let c = collection(&self.head, id)?;
        if let Some(b) = &c.base
            && let Backing::Packed(tree) = &b.directory
        {
            return tree.copy_blob(&self.db.mem, k, &mut output);
        }
        c.lookup(&self.db.mem, k)?
            .map(|v| {
                let bytes = v.as_bytes()?;
                output.write_all(bytes).map_err(|_| Error::Io)?;
                Ok(bytes.len() as u64)
            })
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::SimulatedDisk;

    fn reopened_rows(options: DatabaseOptions) -> (SimulatedDisk, Database, CollectionId, u64) {
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on_with_options(disk.clone(), [3; 16], options).unwrap();
        let id = db.create_collection().unwrap();
        let mut tx = db.begin();
        for (key, value) in [(b'b', 2), (b'd', 4), (b'f', 6), (b'h', 8)] {
            tx.put(id, &[key], &db.unsigned(value).unwrap()).unwrap();
        }
        let original = tx.commit().unwrap();
        drop(tx);
        drop(db);

        let db = Database::open_on_with_options(
            disk.clone(),
            DatabaseOptions::default().with_paged_reads(),
        )
        .unwrap();
        let id = db.collection_id(id.as_u64());
        (disk, db, id, original)
    }

    #[test]
    fn merged_rows_stop_at_each_visitor_error_and_preserve_the_backing() {
        for options in [
            DatabaseOptions::default().with_paged_reads(),
            DatabaseOptions::default().with_packed_pages(),
        ] {
            let (disk, db, id, original) = reopened_rows(options);
            let snapshot = db.snapshot();
            let base = collection(&snapshot.head, id).unwrap();
            let mut draft = base.clone();
            let revision = original + 1;
            for (key, value) in [(b'z', 26), (b'd', 40), (b'a', 1), (b'e', 5)] {
                draft
                    .edit(
                        &db.mem,
                        &[key],
                        Some(&db.unsigned(value).unwrap()),
                        revision,
                    )
                    .unwrap();
            }
            draft.edit(&db.mem, b"f", None, revision).unwrap();
            let expected = [
                (b'a', 1, revision),
                (b'b', 2, original),
                (b'd', 40, revision),
                (b'e', 5, revision),
                (b'h', 8, original),
                (b'z', 26, revision),
            ];
            assert_eq!(draft.len(), expected.len());
            let before = disk.durable_image().unwrap();
            let no_scratch = Memory::new(Limits {
                max_live_bytes: 0,
                ..Limits::default()
            })
            .unwrap();
            assert_eq!(
                draft.visit_paged(&no_scratch, |_, _| panic!("unexpected visit")),
                Err(Error::Limit)
            );
            let empty = Collection {
                base: None,
                records: Map::new(),
                revision: original,
            };
            assert_eq!(
                empty.visit_paged(&db.mem, |_, _| panic!("unexpected visit")),
                Err(Error::Invalid)
            );
            for stop in 1..=expected.len() + 1 {
                let mut seen = Vec::new();
                let outcome = draft.visit_paged(&db.mem, |key, row| {
                    assert_eq!(key.len(), 1);
                    seen.push((key[0], row.load(&db.mem)?.as_u64()?, row.revision()));
                    if seen.len() == stop {
                        return Err(Error::Conflict);
                    }
                    Ok(())
                });
                assert_eq!(seen, expected[..stop.min(expected.len())]);
                assert_eq!(
                    outcome,
                    if stop <= expected.len() {
                        Err(Error::Conflict)
                    } else {
                        Ok(())
                    }
                );
            }
            assert_eq!(base.len(), 4);
            assert_eq!(base.lookup(&db.mem, b"f").unwrap().unwrap().as_u64(), Ok(6));
            assert_eq!(disk.durable_image().unwrap(), before);
        }
    }
    #[test]
    fn edits_at_capacity_preserve_cardinality_values_and_record_revisions() {
        use std::collections::BTreeMap;
        let mem = Memory::new(Limits::default()).unwrap();
        let empty = Collection {
            records: Map::new(),
            base: None,
            revision: 1,
        };
        assert_eq!(empty.record_revision(&mem, b"a"), Ok(None));
        assert!(empty.lookup(&mem, b"a").unwrap().is_none());
        for options in [
            DatabaseOptions::default().with_paged_reads(),
            DatabaseOptions::default().with_packed_pages(),
        ] {
            let (disk, db, id, original) = reopened_rows(options);
            let snapshot = db.snapshot();
            let base = collection(&snapshot.head, id).unwrap();
            let mut draft = base.clone();
            let mem = Memory::new(Limits {
                max_collection_keys: 4,
                ..Limits::default()
            })
            .unwrap();
            let bytes = disk.durable_image().unwrap();
            let mut expected = BTreeMap::from([
                (b'b', (2, original)),
                (b'd', (4, original)),
                (b'f', (6, original)),
                (b'h', (8, original)),
            ]);
            for (n, (key, value)) in [
                (b'a', Some(1)),
                (b'b', Some(20)),
                (b'b', Some(21)),
                (b'b', None),
                (b'b', None),
                (b'b', Some(22)),
                (b'b', None),
                (b'x', None),
                (b'a', Some(1)),
                (b'a', Some(2)),
                (b'a', None),
                (b'z', Some(26)),
            ]
            .into_iter()
            .enumerate()
            {
                let revision = original + n as u64 + 1;
                let v = value.map(|v| db.unsigned(v).unwrap());
                let actual = draft.edit(&mem, &[key], v.as_ref(), revision);
                if let Some(v) = value {
                    if expected.len() == 4 && !expected.contains_key(&key) {
                        assert_eq!(actual, Err(Error::Limit));
                    } else {
                        actual.unwrap();
                        expected.insert(key, (v, revision));
                    }
                } else {
                    actual.unwrap();
                    expected.remove(&key);
                }
                assert_eq!(draft.len(), expected.len());
                for key in b"abdfhxz" {
                    let wanted = expected.get(key);
                    assert_eq!(
                        draft.record_revision(&mem, &[*key]).unwrap(),
                        wanted.map(|r| r.1)
                    );
                    assert_eq!(
                        draft
                            .lookup(&mem, &[*key])
                            .unwrap()
                            .map(|v| v.as_u64().unwrap()),
                        wanted.map(|r| r.0)
                    );
                }
                let mut visited = Vec::new();
                draft
                    .visit_paged(&mem, |key, row| {
                        visited.push((key[0], (row.load(&mem)?.as_u64()?, row.revision())));
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(
                    visited,
                    expected.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>()
                );
            }
            assert_eq!(disk.durable_image().unwrap(), bytes);
            assert_eq!(base.lookup(&db.mem, b"b").unwrap().unwrap().as_u64(), Ok(2));
        }
    }
    #[test]
    fn materialization_checks_the_total_before_copy_and_preserves_key_errors() {
        use std::cell::Cell;

        for options in [
            DatabaseOptions::default().with_paged_reads(),
            DatabaseOptions::default().with_packed_pages(),
        ] {
            let (disk, db, id, revision) = reopened_rows(options);
            let snapshot = db.snapshot();
            let base = collection(&snapshot.head, id).unwrap();
            let original = disk.durable_image().unwrap();
            let row_bytes = 4 * std::mem::size_of::<(Vec<u8>, Value)>();
            let budget = |max_transaction_bytes| {
                Memory::new(Limits {
                    max_transaction_bytes,
                    ..Limits::default()
                })
                .unwrap()
            };
            for limit in [row_bytes - 1, row_bytes, row_bytes + 3] {
                let mem = budget(limit);
                assert!(matches!(
                    base.paged_rows::<u8>(&mem, |_| panic!("copied before checking all keys")),
                    Err(Error::Limit)
                ));
                assert!(matches!(base.rows(&mem), Err(Error::Limit)));
                assert!(matches!(base.rows_owned(&mem), Err(Error::Limit)));
                assert_eq!(mem.usage().0, 0);
            }
            let mem = budget(row_bytes + 4);
            for rejected in 0..4 {
                let copied = Cell::new(0);
                let result = base.paged_rows(&mem, |k| {
                    let i = copied.get();
                    assert_eq!(k, &b"bdfh"[i..i + 1]);
                    copied.set(i + 1);
                    if i == rejected {
                        Err(Error::Closed)
                    } else {
                        Ok(k[0])
                    }
                });
                assert!(matches!(result, Err(Error::Closed)));
                assert_eq!(copied.get(), rejected + 1);
                assert_eq!(mem.usage().0, 0);
            }
            let expected = [(b'b', 2), (b'd', 4), (b'f', 6), (b'h', 8)];
            let owned = base.rows_owned(&mem).unwrap();
            let external = base.rows(&mem).unwrap();
            assert_eq!(owned.len(), expected.len());
            assert_eq!(external.len(), expected.len());
            for (((owned_key, owned_value), (key, value)), (k, v)) in
                owned.as_slice().iter().zip(&external).zip(expected)
            {
                assert_eq!(owned_key.as_slice(), &[k]);
                assert_eq!(key, &[k]);
                assert_eq!(owned_value.as_u64(), Ok(v));
                assert_eq!(value.as_u64(), Ok(v));
            }
            let mut plain = Collection {
                base: None,
                records: Map::new(),
                revision,
            };
            plain
                .edit(&db.mem, b"p", Some(&db.unsigned(17).unwrap()), revision)
                .unwrap();
            let plain_owned = plain.rows_owned(&db.mem).unwrap();
            let plain_external = plain.rows(&db.mem).unwrap();
            assert_eq!(plain_owned.len(), 1);
            assert_eq!(plain_owned[0].0.as_slice(), b"p");
            assert_eq!(plain_owned[0].1.as_u64(), Ok(17));
            assert_eq!(plain_external[0].0, b"p");
            assert_eq!(plain_external[0].1.as_u64(), Ok(17));
            let mut empty = base.clone();
            for key in b"bdfh" {
                empty.edit(&db.mem, &[*key], None, revision + 1).unwrap();
            }
            assert!(empty.rows(&budget(0)).unwrap().is_empty());
            assert_eq!(disk.durable_image().unwrap(), original);
        }
    }
    #[test]
    fn consecutive_disk_aliases_share_one_read_and_revisit_after_a_different_value() {
        use crate::storage::{Fault, IoKind};
        let disk = SimulatedDisk::new().unwrap();
        let db = Database::create_on(disk.clone(), [9; 16], Limits::default()).unwrap();
        let id = db.create_collection().unwrap();
        let a = db.unsigned(7).unwrap();
        let b = db.unsigned(8).unwrap();
        let mut tx = db.begin();
        for (key, value) in [(b'a', &a), (b'b', &a), (b'c', &b), (b'd', &a)] {
            tx.put(id, &[key], value).unwrap();
        }
        tx.commit().unwrap();
        drop(tx);
        let snapshot = db.snapshot();
        let eager = collection(&snapshot.head, id).unwrap();
        let mut count = 0;
        assert_eq!(
            eager.visit_values(&db.mem, |_, _| {
                count += 1;
                Err(Error::Closed)
            }),
            Err(Error::Closed)
        );
        assert_eq!(count, 1);
        let no_scan = Memory::new(Limits {
            max_transaction_bytes: 0,
            ..Limits::default()
        })
        .unwrap();
        assert_eq!(
            eager.visit_values(&no_scan, |_, _| panic!("visit after budget refusal")),
            Err(Error::Limit)
        );
        drop(snapshot);
        drop(db);
        let db = Database::open_on_with_options(
            disk.clone(),
            DatabaseOptions::default().with_paged_reads(),
        )
        .unwrap();
        let snapshot = db.snapshot();
        let c = collection(&snapshot.head, db.collection_id(id.as_u64())).unwrap();
        let offset = |key| match c.row(&db.mem, &[key]).unwrap().unwrap() {
            Row::Disk { offset, .. } => offset,
            _ => panic!("expected a legacy disk row"),
        };
        let a_offset = offset(b'a');
        let b_offset = offset(b'c');
        assert_ne!(a_offset, b_offset);
        assert_eq!(offset(b'b'), a_offset);
        assert_eq!(offset(b'd'), a_offset);

        let visit = || {
            let mut seen = Vec::new();
            let result = c.visit_values(&db.mem, |key, value| {
                seen.push((key[0], value.as_u64()?));
                Ok(())
            });
            (result, seen)
        };
        disk.arm(usize::MAX, Fault::Error);
        let expected = [(b'a', 7), (b'b', 7), (b'c', 8), (b'd', 7)];
        assert_eq!(visit(), (Ok(()), expected.to_vec()));
        let trace = disk.trace().unwrap();
        let reads: Vec<_> = trace
            .iter()
            .enumerate()
            .filter(|(_, event)| {
                event.kind == IoKind::Read && [a_offset, b_offset].contains(&event.offset)
            })
            .collect();
        assert_eq!(
            reads
                .iter()
                .map(|(_, event)| event.offset)
                .collect::<Vec<_>>(),
            [a_offset, b_offset, a_offset]
        );
        let before = disk.durable_image().unwrap();
        for ((step, _), prefix) in reads.into_iter().zip([0, 2, 3]) {
            disk.arm(step, Fault::Error);
            assert_eq!(visit(), (Err(Error::Io), expected[..prefix].to_vec()));
            disk.clear_fault();
        }
        let mut seen = Vec::new();
        assert_eq!(
            c.visit_values(&db.mem, |key, _| {
                seen.push(key[0]);
                Err(Error::Closed)
            }),
            Err(Error::Closed)
        );
        assert_eq!(seen, b"a");
        assert_eq!(visit(), (Ok(()), expected.to_vec()));
        assert_eq!(disk.durable_image().unwrap(), before);
    }
}

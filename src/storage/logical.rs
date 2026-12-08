//! Versioned logical snapshots, independent of physical offsets and value sharing.
use super::{ByteStore, FileFormat, MAX_IMAGE_BYTES, Storage, codec};
use crate::memory::ChargedVec;
use crate::{
    Error, Kind, Limits, Result, Value,
    engine::{Collection, Head, Record, Retained, Retention},
    memory::{Memory, Shared},
    tree::{List, Map},
};

const MAGIC: &[u8; 8] = b"WDBLOG01";
const VERSION: u64 = 1;
const MAX_NODES: usize = MAX_IMAGE_BYTES / super::REGION;
/// Expanded stream admission and the physical format to validate for restoration.
#[derive(Clone, Copy, Debug)]
pub struct LogicalOptions {
    pub limits: Limits,
    pub max_stream_bytes: usize,
    pub max_nodes: usize,
    pub restore_format: FileFormat,
}
impl From<Limits> for LogicalOptions {
    fn from(limits: Limits) -> Self {
        Self {
            limits,
            max_stream_bytes: MAX_IMAGE_BYTES,
            max_nodes: MAX_NODES,
            restore_format: FileFormat::V2,
        }
    }
}
impl Default for LogicalOptions {
    fn default() -> Self {
        Limits::default().into()
    }
}
trait Output {
    fn append(&mut self, mem: &Memory, limit: usize, bytes: &[u8]) -> Result<()>;
}
struct Writer<'a, W = ChargedVec<u8>> {
    bytes: W,
    mem: &'a Memory,
    options: LogicalOptions,
    nodes: usize,
}
impl Output for ChargedVec<u8> {
    fn append(&mut self, mem: &Memory, limit: usize, bytes: &[u8]) -> Result<()> {
        if self
            .len()
            .checked_add(bytes.len())
            .is_none_or(|n| n > limit)
        {
            return Err(Error::Limit);
        }
        mem.reserve_geometric(self, bytes.len(), limit)?;
        self.extend_from_slice(bytes);
        Ok(())
    }
}
impl<W: Output> Writer<'_, W> {
    fn bytes(&mut self, bytes: &[u8]) -> Result<()> {
        self.bytes
            .append(self.mem, self.options.max_stream_bytes, bytes)
    }
    fn int(&mut self, n: u64) -> Result<()> {
        self.bytes(&n.to_le_bytes())
    }
    fn blob(&mut self, bytes: &[u8]) -> Result<()> {
        self.int(bytes.len() as u64)?;
        self.bytes(bytes)
    }
    fn value(&mut self, value: &Value) -> Result<()> {
        self.nodes += 1;
        if self.nodes > self.options.max_nodes {
            return Err(Error::Limit);
        }
        self.bytes(&[value.kind() as u8])?;
        match value.kind() {
            Kind::None => self.int(0),
            Kind::Boolean => self.int(u64::from(value.as_bool()?)),
            Kind::Integer => self.int(value.as_i64()? as u64),
            Kind::Unsigned => self.int(value.as_u64()?),
            Kind::Float => self.int(value.as_f64()?.to_bits()),
            Kind::Bytes => self.blob(value.as_bytes()?),
            Kind::Map => {
                let entries = value.map_entries_for_encoding(self.mem)?;
                self.int(entries.len() as u64)?;
                for (key, child) in entries {
                    self.blob(key)?;
                    self.value(child)?;
                }
                Ok(())
            }
            Kind::List => {
                self.int(value.len()? as u64)?;
                for index in 0..value.len()? {
                    self.value(&value.list_get(index)?)?;
                }
                Ok(())
            }
        }
    }
    fn data(&mut self, head: &Head, next: u64) -> Result<()> {
        self.int(head.data_revision)?;
        self.int(next)?;
        let mut collections = ChargedVec::new();
        self.mem.reserve(&mut collections, head.collections.len())?;
        head.collections.visit(&mut |key, collection| {
            collections.push((
                u64::from_le_bytes(key.try_into().map_err(|_| Error::Corrupt)?),
                collection,
            ));
            Ok(())
        })?;
        collections.sort_unstable_by_key(|(id, _)| *id);
        self.int(collections.len() as u64)?;
        for (id, collection) in collections {
            self.int(id)?;
            self.int(collection.revision)?;
            if let Some(base) = &collection.base {
                self.int(collection.len() as u64)?;
                if let crate::engine::Backing::Packed(tree) = &base.directory {
                    tree.visit_logical(self.mem, |row_key, revision, entry| {
                        self.blob(row_key)?;
                        self.int(revision)?;
                        match entry {
                            codec::packed::LogicalValue::Inline(value) => self.value(&value),
                            codec::packed::LogicalValue::Blob(blob) => {
                                self.nodes += 1;
                                if self.nodes > self.options.max_nodes {
                                    return Err(Error::Limit);
                                }
                                self.bytes(&[Kind::Bytes as u8])?;
                                self.int(blob.len())?;
                                blob.copy(self.mem, |chunk| self.bytes(chunk))
                            }
                        }
                    })?;
                } else {
                    collection.visit_paged(self.mem, |row_key, row| {
                        self.blob(row_key)?;
                        self.int(row.revision())?;
                        self.value(&row.load(self.mem)?)
                    })?;
                }
                continue;
            }
            let mut records = ChargedVec::new();
            self.mem.reserve(&mut records, collection.records.len())?;
            collection.records.visit(&mut |key, record| {
                records.push((key, record));
                Ok(())
            })?;
            records.sort_unstable_by(|a, b| a.0.cmp(b.0));
            self.int(records.len() as u64)?;
            for (key, record) in records {
                self.blob(key)?;
                self.int(record.revision)?;
                self.value(&record.value)?;
            }
        }
        Ok(())
    }
}

/// Verify and export a quiescent source under an exclusive lease, without any
/// source write or sync. The result is bounded to 64 MiB of expanded values.
pub fn export_logical_on<B: ByteStore + 'static>(source: B, limits: Limits) -> Result<Vec<u8>> {
    export_logical_on_with_options(source, limits.into())
}
pub fn export_logical_on_with_options<B: ByteStore + 'static>(
    source: B,
    options: LogicalOptions,
) -> Result<Vec<u8>> {
    let mem = Memory::new(options.limits)?;
    let mut source = Storage::locked(source, &mem)?;
    let recovered = codec::recover(&mut *source.backend, &mem)?;
    let mut writer = Writer {
        bytes: ChargedVec::new(),
        mem: &mem,
        options,
        nodes: 0,
    };
    write_image(&mut writer, &recovered)?;
    writer.int(codec::crc(&writer.bytes))?;
    // Expansion of shared values can outgrow the physical format. Promise a
    // restorable export by checking the same resource envelope before return.
    drop(recovered);
    decode(&writer.bytes, &mem, options)?;
    writer.bytes.into_external()
}

fn write_image<W: Output>(writer: &mut Writer<'_, W>, recovered: &codec::Recovered) -> Result<()> {
    writer.bytes(MAGIC)?;
    writer.int(VERSION)?;
    writer.bytes(&recovered.identity)?;
    writer.int(recovered.head.revision)?;
    writer.int(recovered.head.data_revision)?;
    writer.int(recovered.retention.next_id)?;
    writer.int(recovered.retention.entries.len() as u64)?;
    let mut data = ChargedVec::new();
    writer
        .mem
        .reserve(&mut data, recovered.retention.entries.len() + 1)?;
    data.push((&*recovered.head, recovered.next_collection));
    for root in &recovered.retention.entries {
        writer.int(root.id)?;
        writer.int(root.head.revision)?;
        writer.int(root.head.data_revision)?;
        data.push((&*root.head, root.next_collection));
    }
    data.sort_unstable_by_key(|(head, _)| head.data_revision);
    data.dedup_by_key(|(head, _)| head.data_revision);
    writer.int(data.len() as u64)?;
    for (head, next) in data {
        writer.data(head, next)?;
    }
    Ok(())
}

trait Input: std::io::Read {
    fn remaining(&self) -> usize;
}
impl Input for &[u8] {
    fn remaining(&self) -> usize {
        self.len()
    }
}

struct Reader<'a, I = &'a [u8]> {
    bytes: I,
    mem: &'a Memory,
    options: LogicalOptions,
    nodes: usize,
}
impl<I: Input> Reader<'_, I> {
    fn fill(&mut self, buf: &mut [u8]) -> Result<()> {
        self.bytes.read_exact(buf).map_err(|e| {
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                Error::Corrupt
            } else {
                Error::Io
            }
        })
    }
    fn word<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut bytes = [0; N];
        self.fill(&mut bytes)?;
        Ok(bytes)
    }
    fn int(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.word()?))
    }
    fn count(&mut self, maximum: usize) -> Result<usize> {
        let n = usize::try_from(self.int()?).map_err(|_| Error::Limit)?;
        if n > maximum {
            Err(Error::Limit)
        } else {
            Ok(n)
        }
    }
    fn blob(&mut self) -> Result<ChargedVec<u8>> {
        let n = self.count(self.mem.limits().max_bytes)?;
        self.raw_bytes(n)
    }
    fn raw_bytes(&mut self, n: usize) -> Result<ChargedVec<u8>> {
        if n > self.bytes.remaining() {
            return Err(Error::Corrupt);
        }
        let mut buf = ChargedVec::new();
        self.mem.reserve(&mut buf, n)?;
        buf.resize(n, 0);
        self.fill(&mut buf)?;
        Ok(buf)
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        let tag = self.word::<1>()?[0];
        self.tagged_value(depth, tag)
    }
    fn tagged_value(&mut self, depth: usize, tag: u8) -> Result<Value> {
        self.nodes += 1;
        if depth > self.mem.limits().max_depth || self.nodes > self.options.max_nodes {
            return Err(Error::Limit);
        }
        match tag {
            0..=4 => {
                let kind = [
                    Kind::None,
                    Kind::Boolean,
                    Kind::Integer,
                    Kind::Unsigned,
                    Kind::Float,
                ][tag as usize];
                let bits = self.int()?;
                Value::scalar(self.mem, kind, bits).map_err(|e| {
                    if e == Error::Invalid {
                        Error::Corrupt
                    } else {
                        e
                    }
                })
            }
            5 => {
                let bytes = self.blob()?;
                Value::bytes_new(self.mem, &bytes)
            }
            6 => {
                let n = self.count(self.mem.limits().max_entries)?;
                let mut map = Map::new();
                let mut previous: Option<ChargedVec<u8>> = None;
                for _ in 0..n {
                    let key = self.blob()?;
                    if previous
                        .as_ref()
                        .is_some_and(|old| old.as_slice() >= key.as_slice())
                    {
                        return Err(Error::Corrupt);
                    }
                    let child = self.value(depth + 1)?;
                    map = map.set(self.mem, &key, child)?;
                    previous = Some(key);
                }
                Value::from_map(self.mem, map)
            }
            7 => {
                let n = self.count(self.mem.limits().max_entries)?;
                let mut list = List::new();
                for _ in 0..n {
                    let child = self.value(depth + 1)?;
                    list = list.push(self.mem, child)?;
                }
                Value::from_list(self.mem, list)
            }
            _ => Err(Error::Corrupt),
        }
    }
    fn read_data(
        &mut self,
        mut stage: Option<&mut codec::packed::LogicalStage>,
    ) -> Result<(Shared<Head>, u64)> {
        let revision = self.int()?;
        let next = self.int()?;
        if next == 0 {
            return Err(Error::Corrupt);
        }
        let n = self.count(self.mem.limits().max_entries)?;
        let mut collections = Map::new();
        let mut previous_id = 0;
        for _ in 0..n {
            let id = self.int()?;
            let content = self.int()?;
            if id <= previous_id || id >= next || content == 0 || content > revision {
                return Err(Error::Corrupt);
            }
            previous_id = id;
            let count = self.count(self.mem.limits().max_collection_keys)?;
            let mut records = Map::new();
            let mut previous: Option<ChargedVec<u8>> = None;
            let mem = self.mem;
            let mut next_row =
                |writer: Option<&mut codec::packed::LogicalRows<'_, '_>>| -> Result<()> {
                    let key = self.blob()?;
                    if previous
                        .as_ref()
                        .is_some_and(|old| old.as_slice() >= key.as_slice())
                    {
                        return Err(Error::Corrupt);
                    }
                    let written = self.int()?;
                    if written == 0 || written > content {
                        return Err(Error::Corrupt);
                    }
                    if let Some(writer) = writer {
                        let tag = self.word::<1>()?[0];
                        if tag == Kind::Bytes as u8 {
                            let n = self.count(self.mem.limits().max_bytes)?;
                            Value::bytes_weight(self.mem, n)?;
                            self.nodes += 1;
                            if self.nodes > self.options.max_nodes {
                                return Err(Error::Limit);
                            }
                            writer.blob(&key, written, n, |buf| self.fill(buf))?;
                        } else {
                            writer.value(&key, written, self.tagged_value(1, tag)?)?;
                        }
                    } else {
                        let value = self.value(1)?;
                        records = records.set_record(
                            self.mem,
                            &key,
                            Record {
                                revision: written,
                                value,
                            },
                        )?;
                    }
                    previous = Some(key);
                    Ok(())
                };
            let base = if let Some(stage) = stage.as_deref_mut() {
                Some(stage.collection(mem, content, count, |w| next_row(Some(w)))?)
            } else {
                for _ in 0..count {
                    next_row(None)?;
                }
                None
            };
            collections = collections.set(
                self.mem,
                &id.to_le_bytes(),
                Collection {
                    base,
                    revision: content,
                    records,
                },
            )?;
        }
        Ok((
            self.mem.shared(Head {
                revision,
                data_revision: revision,
                collections,
            })?,
            next,
        ))
    }
}
struct Image {
    identity: [u8; 16],
    head: Shared<Head>,
    next: u64,
    retention: Retention,
}
fn decode(bytes: &[u8], mem: &Memory, options: LogicalOptions) -> Result<Image> {
    if bytes.len() > options.max_stream_bytes {
        return Err(Error::Limit);
    }
    if bytes.len() < 80 {
        return Err(Error::Corrupt);
    }
    let (payload, crc) = bytes.split_at(bytes.len() - 8);
    if &payload[..8] != MAGIC || u64::from_le_bytes(payload[8..16].try_into().unwrap()) != VERSION {
        return Err(Error::UnsupportedFormat);
    }
    if codec::crc(payload) != u64::from_le_bytes(crc.try_into().unwrap()) {
        return Err(Error::Corrupt);
    }
    let mut reader = Reader {
        bytes: &payload[16..],
        mem,
        options,
        nodes: 0,
    };
    let identity = reader.word()?;
    let image = parse(&mut reader, identity, None)?;
    if !reader.bytes.is_empty() {
        return Err(Error::Corrupt);
    }
    preflight(&image, mem, options)?;
    Ok(image)
}
fn parse<I: Input>(
    reader: &mut Reader<'_, I>,
    identity: [u8; 16],
    mut stage: Option<&mut codec::packed::LogicalStage>,
) -> Result<Image> {
    let mem = reader.mem;
    if identity == [0; 16] {
        return Err(Error::Corrupt);
    }
    let revision = reader.int()?;
    let data_revision = reader.int()?;
    let next_id = reader.int()?;
    if data_revision > revision || next_id == 0 {
        return Err(Error::Corrupt);
    }
    let count = reader.count(reader.bytes.remaining().saturating_sub(8) / 24)?;
    let mut roots = ChargedVec::new();
    mem.reserve(&mut roots, count)?;
    let mut previous = 0;
    for _ in 0..count {
        let id = reader.int()?;
        let captured = reader.int()?;
        let data = reader.int()?;
        if id <= previous
            || id >= next_id
            || captured >= revision
            || data > captured
            || data > data_revision
        {
            return Err(Error::Corrupt);
        }
        roots.push((id, captured, data));
        previous = id;
    }
    let count = reader.count(reader.bytes.remaining().saturating_sub(8) / 24)?;
    if count > roots.len() + 1 {
        return Err(Error::Corrupt);
    }
    let mut data = ChargedVec::new();
    mem.reserve(&mut data, count)?;
    for index in 0..count {
        let (head, next) = reader.read_data(stage.as_deref_mut())?;
        if head.data_revision > data_revision
            || (index > 0
                && data.last().is_some_and(|(old, _): &(Shared<Head>, u64)| {
                    old.data_revision >= head.data_revision
                }))
        {
            return Err(Error::Corrupt);
        }
        data.push((head, next));
    }
    let mut referenced = ChargedVec::new();
    mem.reserve(&mut referenced, data.len())?;
    referenced.extend((0..data.len()).map(|_| false));
    let (current, next) = data
        .iter()
        .find(|(head, _)| head.data_revision == data_revision)
        .ok_or(Error::Corrupt)?;
    // Strictly sorted DATA revisions put the current root last.
    *referenced.last_mut().ok_or(Error::Corrupt)? = true;
    let head = mem.shared(Head {
        revision,
        data_revision,
        collections: current.collections.clone(),
    })?;
    let mut entries = crate::engine::catalog::Catalog::default();
    for (id, captured, revision) in roots {
        let i = data
            .binary_search_by_key(&revision, |(head, _)| head.data_revision)
            .map_err(|_| Error::Corrupt)?;
        referenced[i] = true;
        let (old, old_next) = &data[i];
        if old_next > next {
            return Err(Error::Corrupt);
        }
        entries.push(
            mem,
            Retained {
                id,
                next_collection: *old_next,
                head: mem.shared(Head {
                    revision: captured,
                    data_revision: revision,
                    collections: old.collections.clone(),
                })?,
            },
        )?;
    }
    if referenced.iter().any(|r| !*r) {
        return Err(Error::Corrupt);
    }
    Ok(Image {
        identity,
        head,
        next: *next,
        retention: Retention { next_id, entries },
    })
}
fn preflight(image: &Image, mem: &Memory, options: LogicalOptions) -> Result<()> {
    // Validate physical representability before a file destination is created.
    if options.restore_format == FileFormat::V2 {
        codec::encode_fresh(
            mem,
            &image.head,
            image.next,
            image.identity,
            &image.retention,
        )?;
    } else {
        Storage::create_format(
            Preflight,
            mem,
            &image.head,
            image.next,
            image.identity,
            &image.retention,
            options.restore_format,
        )?;
    }
    Ok(())
}
// A fresh packed image of fully decoded values has no source offsets. Run the
// real encoder to validate layout and capacity before creating a destination.
struct Preflight;
impl ByteStore for Preflight {
    fn lock(&mut self) -> Result<()> {
        Ok(())
    }
    fn unlock(&mut self) {}
    fn length(&mut self) -> Result<u64> {
        Ok(0)
    }
    fn read(&mut self, _: u64, _: &mut [u8]) -> Result<usize> {
        Err(Error::Io)
    }
    fn write(&mut self, _: u64, bytes: &[u8]) -> Result<usize> {
        Ok(bytes.len())
    }
    fn sync(&mut self) -> Result<()> {
        Ok(())
    }
}
fn install<B: ByteStore + 'static>(
    image: Image,
    destination: B,
    mem: &Memory,
    format: FileFormat,
) -> Result<()> {
    let (mut storage, _) = Storage::create_compact(
        destination,
        mem,
        &image.head,
        image.next,
        image.identity,
        &image.retention,
        format,
    )?;
    storage.verify(mem)
}
/// Validate a complete versioned logical stream before writing an empty target.
pub fn import_logical_on<B: ByteStore + 'static>(
    bytes: &[u8],
    destination: B,
    limits: Limits,
) -> Result<()> {
    import_logical_on_with_options(bytes, destination, limits.into())
}
pub fn import_logical_on_with_options<B: ByteStore + 'static>(
    bytes: &[u8],
    destination: B,
    options: LogicalOptions,
) -> Result<()> {
    let mem = Memory::new(options.limits)?;
    let image = decode(bytes, &mem, options)?;
    install(image, destination, &mem, options.restore_format)
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn export_logical_file(path: impl AsRef<std::path::Path>, limits: Limits) -> Result<Vec<u8>> {
    export_logical_file_with_options(path, limits.into())
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn export_logical_file_with_options(
    path: impl AsRef<std::path::Path>,
    options: LogicalOptions,
) -> Result<Vec<u8>> {
    export_logical_on_with_options(super::FileStore::open_read_only(path)?, options)
}
/// The destination is created only after full logical and physical validation.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn import_logical_file(
    bytes: &[u8],
    path: impl AsRef<std::path::Path>,
    limits: Limits,
) -> Result<()> {
    import_logical_file_with_options(bytes, path, limits.into())
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn import_logical_file_with_options(
    bytes: &[u8],
    path: impl AsRef<std::path::Path>,
    options: LogicalOptions,
) -> Result<()> {
    let mem = Memory::new(options.limits)?;
    let image = decode(bytes, &mem, options)?;
    install(
        image,
        super::FileStore::create(path)?,
        &mem,
        options.restore_format,
    )
}

#[cfg(test)]
mod decisions;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod stream;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use stream::{LogicalStreamStats, export_logical_stream, import_logical_stream};

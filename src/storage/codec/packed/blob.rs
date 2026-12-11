//! A format-4 leaf protects the offset, length and expected object CRC. Only
//! a witnessed read-only open may defer reading the referenced object's bytes.
use super::*;
pub(in crate::storage::codec) const BLOB: u32 = 6;
const TAG: u8 = 8;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::codec) struct Blob {
    pub offset: u64,
    len: u64,
    digest: u64,
}
impl Blob {
    pub fn parse(raw: &[u8]) -> Result<Option<Self>> {
        if raw.first() != Some(&TAG) {
            return Ok(None);
        }
        if raw.len() != 25 {
            return Err(Error::Corrupt);
        }
        Ok(Some(Self {
            offset: u64_at(raw, 1),
            len: u64_at(raw, 9),
            digest: u64_at(raw, 17),
        }))
    }
    pub fn bytes(self) -> [u8; 25] {
        let mut row = [0; 25];
        row[0] = TAG;
        put64(&mut row, 1, self.offset);
        put64(&mut row, 9, self.len);
        put64(&mut row, 17, self.digest);
        row
    }
    pub fn write(encoder: &mut Encoder<'_>, raw: &[u8], born: u64) -> Result<Self> {
        let (offset, _, digest) = encoder.object_with_crc(BLOB, raw, born)?;
        Ok(Self {
            offset,
            len: raw.len() as u64,
            digest,
        })
    }
    pub fn read(self, io: &mut dyn ByteStore, mem: &Memory) -> Result<(u64, ChargedVec<u8>)> {
        let len = usize::try_from(self.len).map_err(|_| Error::Limit)?;
        Value::bytes_weight(mem, len)?;
        let size = usize::try_from(align_to(
            self.len
                .checked_add(OBJECT_HEADER as u64)
                .ok_or(Error::Corrupt)?,
            i64::MAX as u64,
        )?)
        .map_err(|_| Error::Limit)?;
        let mut bytes = ChargedVec::new();
        mem.reserve(&mut bytes, size)?;
        bytes.resize(size, 0);
        read_all(io, self.offset, &mut bytes)?;
        if u32_at(&bytes, 8) != BLOB
            || u64_at(&bytes, 16) != self.len
            || u64_at(&bytes, 48) != self.digest
            || checksum(&bytes, 48) != self.digest
            || bytes[OBJECT_HEADER + len..].iter().any(|b| *b != 0)
        {
            return Err(Error::Corrupt);
        }
        let born = u64_at(&bytes, 24);
        bytes.copy_within(OBJECT_HEADER..OBJECT_HEADER + len, 0);
        bytes.truncate(len);
        Ok((born, bytes))
    }
}
impl Reader<'_> {
    pub(super) fn verify_blob(&mut self, blob: Blob, parent: u64, row_revision: u64) -> Result<()> {
        if !self.packed.extended() || blob.offset >= parent || blob.len <= LEAF_BYTES as u64 {
            return Err(Error::Corrupt);
        }
        let len = usize::try_from(blob.len).map_err(|_| Error::Limit)?;
        Value::bytes_weight(self.mem, len)?;
        if let Some((known, end, born)) = self.blobs.get(blob.offset) {
            return if *known == blob && *end <= parent && *born <= row_revision {
                Ok(())
            } else {
                Err(Error::Corrupt)
            };
        }
        let obj = self.object(blob.offset, BLOB, parent)?;
        if obj.payload_len != len
            || obj.digest != blob.digest
            || obj.born == 0
            || obj.born > row_revision
        {
            return Err(Error::Corrupt);
        }
        self.blobs
            .insert(self.mem, blob.offset, (blob, obj.end, obj.born))?;
        self.scratch = obj.payload;
        Ok(())
    }
}

const WINDOW: usize = 64 * 1024;

impl Blob {
    fn extent(len: u64, offset: u64, source: &Source) -> Result<u64> {
        let size = align_to(
            len.checked_add(OBJECT_HEADER as u64).ok_or(Error::Limit)?,
            source.3.capacity(),
        )?;
        offset
            .checked_add(size)
            .filter(|end| *end <= source.3.capacity())
            .ok_or(Error::Limit)
    }

    fn buffer(mem: &Memory, len: usize) -> Result<ChargedVec<u8>> {
        let mut bytes = ChargedVec::new();
        mem.reserve(&mut bytes, len)?;
        bytes.resize(len, 0);
        Ok(bytes)
    }

    pub(super) fn append_stream(
        mem: &Memory,
        dst: &Source,
        offset: u64,
        identity: [u8; 16],
        born: u64,
        length: usize,
        input: &mut dyn std::io::Read,
    ) -> Result<(Blob, u64)> {
        Self::append_chunks(mem, dst, offset, identity, born, length, |buf| {
            input.read_exact(buf).map_err(|_| Error::Io)
        })
    }

    pub(super) fn append_chunks(
        mem: &Memory,
        dst: &Source,
        offset: u64,
        identity: [u8; 16],
        born: u64,
        length: usize,
        mut fill: impl FnMut(&mut [u8]) -> Result<()>,
    ) -> Result<(Blob, u64)> {
        let len = length as u64;
        let end = Self::extent(len, offset, dst)?;
        let mut header = [0; OBJECT_HEADER];
        header[..8].copy_from_slice(b"WDBOBJ01");
        put32(&mut header, 8, BLOB);
        put32(&mut header, 12, VERSION);
        put64(&mut header, 16, len);
        put64(&mut header, 24, born);
        header[32..48].copy_from_slice(&identity);
        let mut digest = crc(&header);
        // Windows advertises larger write-through transfers. Fill up to the next
        // adapter boundary so write_all can issue a single positional write.
        let window = dst.write_window();
        let preferred = length.min(window.max(WINDOW));
        let mut bytes = match Self::buffer(mem, preferred) {
            Err(Error::Limit) if preferred > WINDOW => Self::buffer(mem, WINDOW)?,
            other => other?,
        };
        let mut pos = offset + OBJECT_HEADER as u64;
        let payload_end = pos + len;
        while pos < payload_end {
            let room = if bytes.len() > WINDOW {
                window - (pos % window as u64) as usize
            } else {
                bytes.len()
            };
            let n = (payload_end - pos).min(room.min(bytes.len()) as u64) as usize;
            fill(&mut bytes[..n])?;
            digest = update_crc(digest, &bytes[..n]);
            dst.access(|io| write_all(io, pos, &bytes[..n]))?;
            pos += n as u64;
        }
        let padding = &[0; REGION][..(end - pos) as usize];
        digest = update_crc(digest, padding);
        put64(&mut header, 48, digest);
        dst.access(|io| {
            write_all(io, pos, padding)?;
            write_all(io, offset, &header)
        })?;
        Ok((
            Blob {
                offset,
                len,
                digest,
            },
            end,
        ))
    }

    // Pass the header, payload and padding separately so a fresh copy can
    // reproduce the exact object while an application receives only payload.
    fn visit(
        self,
        source: &Source,
        mem: &Memory,
        mut part: impl FnMut(&[u8], bool) -> Result<()>,
    ) -> Result<()> {
        if self.len <= LEAF_BYTES as u64 {
            return Err(Error::Corrupt);
        }
        let end = Self::extent(self.len, self.offset, source).map_err(|_| Error::Corrupt)?;
        let length = usize::try_from(self.len).map_err(|_| Error::Limit)?;
        Value::bytes_weight(mem, length)?;
        let mut header = [0; OBJECT_HEADER];
        source.access(|io| read_all(io, self.offset, &mut header))?;
        if &header[..8] != b"WDBOBJ01"
            || u32_at(&header, 8) != BLOB
            || u32_at(&header, 12) != VERSION
            || u64_at(&header, 16) != self.len
            || u64_at(&header, 48) != self.digest
        {
            return Err(Error::Corrupt);
        }
        let mut digest = checksum(&header, 48);
        part(&header, false)?;
        let mut pos = self.offset + OBJECT_HEADER as u64;
        let payload_end = pos + self.len;
        let mut buf = Self::buffer(mem, length.min(WINDOW))?;
        while pos < end {
            let in_payload = pos < payload_end;
            let bound = if in_payload { payload_end } else { end };
            let n = (bound - pos).min(buf.len() as u64) as usize;
            let chunk = &mut buf[..n];
            source.access(|io| read_all(io, pos, chunk))?;
            if !in_payload && chunk.iter().any(|b| *b != 0) {
                return Err(Error::Corrupt);
            }
            digest = update_crc(digest, chunk);
            part(chunk, in_payload)?;
            pos += n as u64;
        }
        if digest != self.digest {
            return Err(Error::Corrupt);
        }
        Ok(())
    }

    pub(super) fn relocate(
        self,
        source: &Source,
        dst: &Source,
        mem: &Memory,
        offset: u64,
    ) -> Result<(Blob, u64)> {
        let end = Self::extent(self.len, offset, dst)?;
        let mut pos = offset;
        self.visit(source, mem, |chunk, _| {
            dst.access(|io| write_all(io, pos, chunk))?;
            pos += chunk.len() as u64;
            Ok(())
        })?;
        Ok((Blob { offset, ..self }, end))
    }
}

impl Tree {
    pub(crate) fn copy_blob(
        &self,
        mem: &Memory,
        key: &[u8],
        out: &mut dyn std::io::Write,
    ) -> Result<Option<u64>> {
        self.point(mem, key, |entry| {
            if let Some(blob) = Blob::parse(entry.value)? {
                blob.visit(&self.source, mem, |chunk, payload| {
                    if payload {
                        out.write_all(chunk).map_err(|_| Error::Io)?;
                    }
                    Ok(())
                })?;
                Ok(blob.len)
            } else {
                let value = decode(mem, entry.value)?;
                let bytes = value.as_bytes()?;
                out.write_all(bytes).map_err(|_| Error::Io)?;
                Ok(bytes.len() as u64)
            }
        })
    }
}

pub(crate) struct LogicalBlob<'a>(Blob, &'a Source);
impl LogicalBlob<'_> {
    pub(crate) fn len(&self) -> u64 {
        self.0.len
    }
    pub(crate) fn copy(&self, mem: &Memory, mut f: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
        self.0.visit(
            self.1,
            mem,
            |chunk, payload| if payload { f(chunk) } else { Ok(()) },
        )
    }
}
pub(crate) enum LogicalValue<'a> {
    Inline(Value),
    Blob(LogicalBlob<'a>),
}
impl Tree {
    pub(crate) fn visit_logical(
        &self,
        mem: &Memory,
        mut f: impl FnMut(&[u8], u64, LogicalValue<'_>) -> Result<()>,
    ) -> Result<()> {
        for branch in &self.branches {
            for leaf in &branch.leaves {
                let bytes = self.source.access(|io| leaf.read(io, mem))?;
                let mut c = Cursor::new(&bytes);
                while c.pos < bytes.len() {
                    let r = entry(mem, &mut c)?;
                    let value = match Blob::parse(r.value)? {
                        Some(b) => LogicalValue::Blob(LogicalBlob(b, &self.source)),
                        None => LogicalValue::Inline(decode(mem, r.value)?),
                    };
                    f(r.key, r.revision, value)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limits, storage::SimulatedDisk};

    #[test]
    fn visit_rejects_each_header_mismatch_before_delivering_bytes() {
        let mem = Memory::new(Limits::default()).unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let source = Source::acquire(disk, &mem).unwrap();
        let payload = [42; 8000];
        let (blob, end) = Blob::append_stream(
            &mem,
            &source,
            0,
            [9; 16],
            1,
            payload.len(),
            &mut &payload[..],
        )
        .unwrap();
        let mut clean = vec![0; end as usize];
        source.access(|io| read_all(io, 0, &mut clean)).unwrap();
        for changed in [None, Some(0), Some(8), Some(12), Some(16), Some(48)] {
            let mut image = clean.clone();
            if let Some(field) = changed {
                image[field] ^= 1;
            }
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let src = Source::acquire(disk, &mem).unwrap();
            let mut delivered = Vec::new();
            let mut payload_bytes = Vec::new();
            let result = blob.visit(&src, &mem, |chunk, is_payload| {
                delivered.extend_from_slice(chunk);
                if is_payload {
                    payload_bytes.extend_from_slice(chunk);
                }
                Ok(())
            });
            if changed.is_some() {
                assert_eq!(result, Err(Error::Corrupt));
                assert!(
                    delivered.is_empty(),
                    "delivered a header with changed byte {changed:?}"
                );
            } else {
                result.unwrap();
                assert_eq!(delivered, clean);
                assert_eq!(payload_bytes, payload);
            }
        }
    }
    #[test]
    fn visit_distinguishes_payload_padding_and_final_digest() {
        let mem = Memory::new(Limits::default()).unwrap();
        let source = Source::acquire(SimulatedDisk::new().unwrap(), &mem).unwrap();
        let payload = vec![0; WINDOW + 1];
        let (descriptor, end) = Blob::append_stream(
            &mem,
            &source,
            0,
            [4; 16],
            1,
            payload.len(),
            &mut &payload[..],
        )
        .unwrap();
        let mut clean = vec![0; end as usize];
        source.access(|io| read_all(io, 0, &mut clean)).unwrap();
        for (changed, reseal) in [
            (None, false),
            (Some(OBJECT_HEADER), true),
            (Some(OBJECT_HEADER + payload.len()), true),
            (Some(OBJECT_HEADER), false),
        ] {
            let mut blob = descriptor;
            let mut image = clean.clone();
            if let Some(offset) = changed {
                image[offset] = 1;
            }
            if reseal {
                blob.digest = checksum(&image, 48);
                put64(&mut image, 48, blob.digest);
            }
            let src = Source::acquire(SimulatedDisk::from_image(&image).unwrap(), &mem).unwrap();
            let mut delivered = 0;
            let result = blob.visit(&src, &mem, |chunk, _| {
                delivered += chunk.len();
                Ok(())
            });
            if changed == Some(OBJECT_HEADER + payload.len()) {
                assert_eq!(result, Err(Error::Corrupt));
                assert_eq!(delivered, OBJECT_HEADER + payload.len());
            } else {
                assert_eq!(delivered, image.len());
                assert_eq!(
                    result,
                    if changed.is_some() && !reseal {
                        Err(Error::Corrupt)
                    } else {
                        Ok(())
                    }
                );
            }
        }
    }

    #[test]
    fn blob_read_limits_and_io_preserve_error_and_delivery_order() {
        use crate::storage::Fault;
        let writer = Memory::new(Limits::default()).unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let mut src = Source::acquire(disk.clone(), &writer).unwrap();
        let payload = vec![7; WINDOW + 1];
        let (blob, end) = Blob::append_stream(
            &writer,
            &src,
            0,
            [4; 16],
            7,
            payload.len(),
            &mut &payload[..],
        )
        .unwrap();

        let limited = |max_bytes, max_live_bytes| {
            Memory::new(Limits {
                max_bytes,
                max_live_bytes,
                ..Limits::default()
            })
            .unwrap()
        };
        let too_long = limited(WINDOW, usize::MAX);
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(blob.read(&mut src, &too_long).err(), Some(Error::Limit));
        assert_eq!(
            blob.visit(&src, &too_long, |_, _| panic!("oversized value delivered")),
            Err(Error::Limit)
        );
        assert!(disk.trace().unwrap().is_empty());

        let too_little = limited(payload.len(), WINDOW - 1);
        let mut chunks = Vec::new();
        assert_eq!(
            blob.visit(&src, &too_little, |data, is_payload| {
                chunks.push((data.len(), is_payload));
                Ok(())
            }),
            Err(Error::Limit)
        );
        assert_eq!(chunks, [(OBJECT_HEADER, false)]);
        assert_eq!(disk.trace().unwrap().len(), 1);

        disk.arm(0, Fault::Error);
        assert_eq!(blob.read(&mut src, &writer).err(), Some(Error::Io));
        disk.clear_fault();
        let (born, actual) = blob.read(&mut src, &writer).unwrap();
        assert_eq!(born, 7);
        assert_eq!(actual.as_slice(), payload);

        chunks.clear();
        let exact = limited(payload.len(), WINDOW);
        blob.visit(&src, &exact, |data, is_payload| {
            chunks.push((data.len(), is_payload));
            if is_payload {
                assert!(data.iter().all(|&byte| byte == 7));
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(
            chunks,
            [
                (OBJECT_HEADER, false),
                (WINDOW, true),
                (1, true),
                (end as usize - OBJECT_HEADER - payload.len(), false)
            ]
        );
    }

    #[test]
    fn verify_blob_rechecks_descriptor_extent_and_revision_on_cache_hits() {
        use crate::storage::{Fault, FileCapacity};
        let mem = Memory::new(Limits::default()).unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let format = FileFormat::Extended(FileCapacity::MiB64);
        let mut src = Source::acquire(disk.clone(), &mem)
            .unwrap()
            .with_format(format);
        let payload = [31; 8000];
        let identity = [6; 16];
        let (blob, end) = Blob::append_stream(
            &mem,
            &src,
            APPEND_START as u64,
            identity,
            7,
            payload.len(),
            &mut &payload[..],
        )
        .unwrap();
        let mut reader = super::super::tests::strict_page_reader(&mem, &mut src, identity, end);

        disk.arm(0, Fault::Error);
        assert_eq!(reader.verify_blob(blob, end, 7), Err(Error::Io));
        assert!(reader.blobs.get(blob.offset).is_none());
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(reader.verify_blob(blob, end, 7), Ok(()));
        assert!(!disk.trace().unwrap().is_empty());

        disk.arm(0, Fault::Error);
        for (candidate, parent, revision, expected) in [
            (blob, end, 7, Ok(())),
            (
                Blob {
                    digest: blob.digest ^ 1,
                    ..blob
                },
                end,
                7,
                Err(Error::Corrupt),
            ),
            (blob, end - 1, 7, Err(Error::Corrupt)),
            (blob, end, 6, Err(Error::Corrupt)),
            (blob, end, 8, Ok(())),
        ] {
            assert_eq!(reader.verify_blob(candidate, parent, revision), expected);
            assert!(disk.trace().unwrap().is_empty());
        }

        // All three admission checks must run before charging the declared size.
        let tight = Memory::new(Limits {
            max_bytes: LEAF_BYTES - 1,
            ..Limits::default()
        })
        .unwrap();
        reader.mem = &tight;
        reader.packed = FileFormat::Packed;
        assert_eq!(reader.verify_blob(blob, end, 7), Err(Error::Corrupt));
        reader.packed = format;
        assert_eq!(
            reader.verify_blob(blob, blob.offset, 7),
            Err(Error::Corrupt)
        );
        assert_eq!(
            reader.verify_blob(
                Blob {
                    len: LEAF_BYTES as u64,
                    ..blob
                },
                end,
                7
            ),
            Err(Error::Corrupt)
        );
        assert_eq!(reader.verify_blob(blob, end, 7), Err(Error::Limit));
        assert!(disk.trace().unwrap().is_empty());
    }

    #[test]
    fn cold_blob_cache_releases_each_refused_allocation() {
        use crate::memory::test_allocator::TestAllocator;
        use crate::storage::FileCapacity;
        use std::sync::Arc;
        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(Limits::default());
        let mut src = Source::acquire(SimulatedDisk::new().unwrap(), &mem)
            .unwrap()
            .with_format(FileFormat::Extended(FileCapacity::MiB64));
        let identity = [11; 16];
        let payload = [61; 8000];
        let (blob, end) = Blob::append_stream(
            &mem,
            &src,
            APPEND_START as u64,
            identity,
            7,
            payload.len(),
            &mut &payload[..],
        )
        .unwrap();
        let live = mem.public_usage().live_bytes;
        let requests = {
            let mut reader = super::super::tests::strict_page_reader(&mem, &mut src, identity, end);
            let before = allocator.requests();
            reader.verify_blob(blob, end, 7).unwrap();
            allocator.requests() - before
        };
        assert!(requests > 0);
        for allowed in 0..=requests {
            let mut reader = super::super::tests::strict_page_reader(&mem, &mut src, identity, end);
            let result = allocator.with_refusal(allowed, || reader.verify_blob(blob, end, 7));
            if allowed == requests {
                assert_eq!(result, Ok(()));
                assert!(reader.blobs.get(blob.offset).is_some());
                assert_eq!(
                    allocator.with_refusal(0, || reader.verify_blob(blob, end, 7)),
                    Ok(())
                );
            } else {
                assert_eq!(result, Err(Error::OutOfMemory));
                assert!(reader.blobs.get(blob.offset).is_none());
            }
            drop(reader);
            assert_eq!(mem.public_usage().live_bytes, live);
        }
    }

    #[test]
    fn packed_copy_and_logical_visit_stop_at_the_first_invalid_row() {
        use crate::storage::Fault;
        fn row(key: u8, raw: &[u8]) -> Vec<u8> {
            let mut bytes = vec![1, 0, 0, 0, key];
            bytes.extend_from_slice(&7u64.to_le_bytes());
            bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
            bytes.extend_from_slice(raw);
            bytes
        }
        let mem = Memory::new(Limits::default()).unwrap();
        let valid = row(b'a', &[5, 1, 0, 0, 0, 42]);
        for (second, expected) in [
            (row(b'b', &[5, 1, 0, 0, 0, 43]), Ok(())),
            (vec![1, 0, 0], Err(Error::Corrupt)),
            (row(b'b', &[TAG]), Err(Error::Corrupt)),
            (row(b'b', &[1, 2]), Err(Error::Corrupt)),
        ] {
            // Seal the leaf payload so malformed rows reach the row decoder.
            let payload = [valid.as_slice(), second.as_slice()].concat();
            let mut image = vec![0; OBJECT_HEADER];
            image.extend_from_slice(&payload);
            let disk = SimulatedDisk::from_image(&image).unwrap();
            let source = Source::acquire(disk.clone(), &mem).unwrap();
            let end = image.len() as u64;
            let leaf = mem
                .shared(Leaf {
                    first: mem.copy(b"a").unwrap(),
                    last: mem.copy(b"b").unwrap(),
                    offset: 0,
                    end,
                    len: payload.len(),
                    digest: crc(&payload),
                    count: 2,
                    max_revision: 7,
                    born: 7,
                })
                .unwrap();
            let mut leaves = ChargedVec::new();
            mem.reserve(&mut leaves, 1).unwrap();
            leaves.push(leaf);
            let mut branches = ChargedVec::new();
            mem.reserve(&mut branches, 1).unwrap();
            branches.push(
                mem.shared(Branch {
                    offset: end,
                    end,
                    born: 7,
                    leaves,
                })
                .unwrap(),
            );
            let tree = Tree { source, branches };
            let mut rows = Vec::new();
            disk.arm(0, Fault::Error);
            assert_eq!(
                tree.visit_logical(&mem, |_, _, _| panic!("failed leaf delivered")),
                Err(Error::Io)
            );
            disk.clear_fault();
            let result = tree.visit_logical(&mem, |key, revision, value| {
                let LogicalValue::Inline(value) = value else {
                    panic!("unexpected BLOB")
                };
                rows.push((key.to_vec(), revision, value.as_bytes()?.to_vec()));
                Ok(())
            });
            assert_eq!(result, expected);
            let mut wanted = vec![(b"a".to_vec(), 7, vec![42])];
            if expected.is_ok() {
                wanted.push((b"b".to_vec(), 7, vec![43]));
            }
            assert_eq!(rows, wanted);
            rows.clear();
            let result = tree.visit(&mem, |key, record| {
                rows.push((
                    key.to_vec(),
                    record.revision,
                    record.value.as_bytes()?.to_vec(),
                ));
                Ok(())
            });
            assert_eq!(result, expected);
            assert_eq!(rows, wanted);
            let found = tree.find(&mem, b"b").map(|row| {
                let value = row.unwrap().value;
                value.as_bytes().unwrap().to_vec()
            });
            assert_eq!(found, expected.map(|()| vec![43]));
            let mut out = vec![17];
            assert_eq!(
                tree.copy_blob(&mem, b"b", &mut out),
                expected.map(|()| Some(1))
            );
            if expected.is_ok() {
                assert_eq!(out, [17, 43]);
            } else {
                assert_eq!(out, [17]);
            }
            // A changed leaf must be rejected before even its first valid row is exposed.
            tree.source
                .access(|io| write_all(io, (OBJECT_HEADER + valid.len() - 1) as u64, &[43]))
                .unwrap();
            assert_eq!(tree.find(&mem, b"a").err(), Some(Error::Corrupt));
            assert_eq!(
                tree.visit(&mem, |_, _| panic!("changed leaf delivered")),
                Err(Error::Corrupt)
            );
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn materialized_blob_checks_signed_extent_before_allocation() {
        use crate::memory::test_allocator::TestAllocator;
        use crate::storage::Fault;
        use std::sync::Arc;
        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(Limits {
            max_bytes: isize::MAX as usize,
            max_value_bytes: isize::MAX as usize,
            ..Limits::default()
        });
        let disk = SimulatedDisk::new().unwrap();
        let mut src = Source::acquire(disk.clone(), &mem).unwrap();
        disk.arm(0, Fault::Error);
        let last = (i64::MAX as u64 / REGION as u64) * REGION as u64;
        for (len, error, requests) in [
            (last - OBJECT_HEADER as u64, Error::OutOfMemory, 1),
            (last - OBJECT_HEADER as u64 + 1, Error::Limit, 0),
            (u64::MAX, Error::Limit, 0),
        ] {
            let descriptor = Blob {
                offset: 0,
                len,
                digest: 0,
            };
            let (result, attempts) =
                allocator.count_with_refusal(0, || descriptor.read(&mut src, &mem));
            assert_eq!(result.err(), Some(error));
            assert_eq!(attempts, requests);
            assert!(disk.trace().unwrap().is_empty());
        }
    }

    #[test]
    fn packed_descriptor_tag_and_exact_length() {
        let blob = Blob {
            offset: 0x1020,
            len: 8192,
            digest: u64::MAX - 3,
        };
        let bytes = blob.bytes();
        assert!(Blob::parse(&bytes).unwrap() == Some(blob));
        for inline in [&[][..], &[TAG - 1][..]] {
            assert!(Blob::parse(inline).unwrap().is_none());
        }
        for malformed in [&bytes[..24], &[TAG; 26][..]] {
            assert!(matches!(Blob::parse(malformed), Err(Error::Corrupt)));
        }
    }

    #[test]
    fn packed_extent_bounds_and_rejection_before_io() {
        use crate::storage::Fault;
        let mem = Memory::new(Limits::default()).unwrap();
        let disk = SimulatedDisk::new().unwrap();
        let src = Source::acquire(disk.clone(), &mem).unwrap();
        let dst = Source::acquire(SimulatedDisk::new().unwrap(), &mem).unwrap();
        let capacity = dst.3.capacity();
        let len = REGION as u64 - OBJECT_HEADER as u64;
        let last = capacity - REGION as u64;
        assert_eq!(Blob::extent(len, last, &dst), Ok(capacity));
        for (n, offset) in [
            (len, last + 1),
            (len + 1, last),
            (len, u64::MAX),
            (u64::MAX, 0),
            (capacity, 0),
        ] {
            assert_eq!(Blob::extent(n, offset, &dst), Err(Error::Limit));
        }
        disk.arm(usize::MAX, Fault::Error);
        let mut blob = Blob {
            len: LEAF_BYTES as u64,
            offset: 0,
            digest: 0,
        };
        assert_eq!(
            blob.visit(&src, &mem, |_, _| panic!("invalid length delivered")),
            Err(Error::Corrupt)
        );
        assert!(disk.trace().unwrap().is_empty());
        blob.len += 1;
        blob.offset = capacity;
        assert_eq!(
            blob.visit(&src, &mem, |_, _| panic!("invalid extent delivered")),
            Err(Error::Corrupt)
        );
        assert!(matches!(
            blob.relocate(&src, &dst, &mem, capacity),
            Err(Error::Limit)
        ));
        assert!(disk.trace().unwrap().is_empty());
    }

    #[test]
    fn materialized_blob_checks_each_field_before_returning_payload() {
        let mem = Memory::new(Limits::default()).unwrap();
        let src = Source::acquire(SimulatedDisk::new().unwrap(), &mem).unwrap();
        let payload = [37; 8000];
        let (descriptor, end) =
            Blob::append_stream(&mem, &src, 0, [4; 16], 7, payload.len(), &mut &payload[..])
                .unwrap();
        let mut clean = vec![0; end as usize];
        src.access(|io| read_all(io, 0, &mut clean)).unwrap();
        // Reseal kind, length and padding changes to isolate them from CRC.
        // The stored digest is excluded from the checksum calculation.
        for (field, reseal) in [
            (None, false),
            (Some(8), true),
            (Some(16), true),
            (Some(48), false),
            (Some(OBJECT_HEADER), false),
            (Some(OBJECT_HEADER + payload.len()), true),
        ] {
            let mut image = clean.clone();
            let mut blob = descriptor;
            if let Some(offset) = field {
                image[offset] ^= 1;
                if reseal {
                    blob.digest = checksum(&image, 48);
                    put64(&mut image, 48, blob.digest);
                }
            }
            let mut store =
                Source::acquire(SimulatedDisk::from_image(&image).unwrap(), &mem).unwrap();
            let result = blob.read(&mut store, &mem);
            if field.is_some() {
                assert_eq!(
                    result.err(),
                    Some(Error::Corrupt),
                    "changed offset {field:?}"
                );
            } else {
                let (born, data) = result.unwrap();
                assert_eq!(born, 7);
                assert_eq!(data.as_slice(), payload);
            }
        }
    }
}

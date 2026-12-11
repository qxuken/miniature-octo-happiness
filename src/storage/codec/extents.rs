//! Sorted blocks of reachable offsets. File holes consume no index entries.
use super::{ChargedVec, Error, Memory, Result};

const BLOCK: usize = 128;
pub(super) struct Offsets<T>(ChargedVec<ChargedVec<(u64, T)>>);
impl<T: Clone> Offsets<T> {
    pub(super) fn new() -> Self {
        Self(ChargedVec::new())
    }
    fn position(&self, off: u64) -> (usize, usize) {
        let b = self
            .0
            .partition_point(|block| block[0].0 <= off)
            .saturating_sub(1);
        let i = self
            .0
            .get(b)
            .map_or(0, |block| block.partition_point(|(start, _)| *start < off));
        (b, i)
    }
    pub(super) fn get(&self, off: u64) -> Option<&T> {
        let (b, i) = self.position(off);
        self.0
            .get(b)?
            .get(i)
            .filter(|(o, _)| *o == off)
            .map(|(_, v)| v)
    }
    pub(super) fn insert(&mut self, mem: &Memory, off: u64, v: T) -> Result<()> {
        let (mut b, mut i) = self.position(off);
        if self.0.is_empty() {
            let mut first = ChargedVec::new();
            mem.reserve_geometric(&mut first, 1, BLOCK)?;
            first.push((off, v));
            mem.reserve_geometric(&mut self.0, 1, usize::MAX)?;
            self.0.push(first);
            return Ok(());
        }
        if self.0[b].get(i).is_some_and(|x| x.0 == off) {
            return Err(Error::Corrupt);
        }
        if self.0[b].len() == BLOCK {
            let half = BLOCK / 2;
            let mut next = ChargedVec::new();
            mem.reserve(&mut next, half + 1)?;
            next.extend_from_slice(&self.0[b][half..]);
            mem.reserve_geometric(&mut self.0, 1, usize::MAX)?;
            self.0[b].truncate(half);
            self.0.push(next);
            self.0[b + 1..].rotate_right(1);
            if i >= half {
                b += 1;
                i -= half;
            }
        }
        let block = &mut self.0[b];
        mem.reserve_geometric(block, 1, BLOCK)?;
        block.push((off, v));
        block[i..].rotate_right(1);
        Ok(())
    }
}
impl Offsets<u64> {
    pub(super) fn check_free(&self, start: u64, end: u64) -> Result<()> {
        let (b, i) = self.position(start);
        let Some(block) = self.0.get(b) else {
            return Ok(());
        };
        let prev = if i > 0 {
            block.get(i - 1)
        } else {
            b.checked_sub(1).map(|p| self.0[p].last().unwrap())
        };
        let next = block.get(i).or_else(|| self.0.get(b + 1).map(|p| &p[0]));
        if prev.is_some_and(|p| p.1 > start) || next.is_some_and(|n| end > n.0) {
            return Err(Error::Corrupt);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_and_free_ranges_match_an_independent_interval_list() {
        let mem = Memory::new(crate::Limits::default()).unwrap();
        let mut index = Offsets::new();
        assert_eq!(index.get(0), None);
        assert_eq!(index.check_free(0, u64::MAX), Ok(()));

        // Insertion order crosses block boundaries in both directions.
        let count = 3 * BLOCK + 1;
        let ranges: Vec<_> = (0..count as u64)
            .map(|n| {
                let start = 3 + 8 * n;
                (start, start + 1 + n % 4)
            })
            .collect();
        for i in 0..count {
            let (start, end) = ranges[i * 193 % count];
            index.insert(&mem, start, end).unwrap();
        }
        for start in 0..ranges.last().unwrap().1 + 2 {
            let expected = ranges.iter().find(|r| r.0 == start).map(|r| &r.1);
            assert_eq!(index.get(start), expected, "lookup at {start}");
            for length in [1, 2, 7, 17] {
                let end = start + length;
                let occupied = ranges.iter().any(|r| r.0 < end && start < r.1);
                assert_eq!(
                    index.check_free(start, end),
                    if occupied {
                        Err(Error::Corrupt)
                    } else {
                        Ok(())
                    },
                    "range [{start}, {end})"
                );
            }
        }
    }

    #[test]
    fn allocation_refusal_leaves_offset_index_searchable_and_retryable() {
        use crate::memory::test_allocator::TestAllocator;
        use std::sync::Arc;
        let allocator = Arc::new(TestAllocator::default());
        let mem = allocator.memory(crate::Limits::default());
        // Insert before and after the midpoint of a full block, and into an empty index.
        for (entries, candidate) in [(0, 8), (1, 4), (BLOCK, 5), (BLOCK, 4 * BLOCK as u64)] {
            let seed = || {
                let mut index = Offsets::new();
                for i in 0..entries as u64 {
                    index.insert(&mem, 4 * i, 4 * i + 1).unwrap();
                }
                index
            };
            let cost = {
                let mut index = seed();
                let before = allocator.requests();
                index.insert(&mem, candidate, candidate + 1).unwrap();
                allocator.requests() - before
            };
            assert!(cost > 0);
            for allowed in 0..cost {
                let mut index = seed();
                assert_eq!(
                    allocator.with_refusal(allowed, || index.insert(
                        &mem,
                        candidate,
                        candidate + 1
                    )),
                    Err(Error::OutOfMemory)
                );
                assert_eq!(index.get(candidate), None);
                assert_eq!(index.check_free(candidate, candidate + 1), Ok(()));
                for i in 0..entries as u64 {
                    assert_eq!(index.get(4 * i), Some(&(4 * i + 1)));
                }
                index.insert(&mem, candidate, candidate + 1).unwrap();
                assert_eq!(index.get(candidate), Some(&(candidate + 1)));
                assert_eq!(
                    index.check_free(candidate, candidate + 1),
                    Err(Error::Corrupt)
                );
                assert_eq!(
                    index.insert(&mem, candidate, candidate + 2),
                    Err(Error::Corrupt)
                );
            }
            assert_eq!(mem.public_usage().live_bytes, 0);
        }
    }
    #[test]
    fn split_blocks_reject_overlaps_from_both_neighbors() {
        let mem = Memory::new(crate::Limits::default()).unwrap();
        let mut ix = Offsets::new();
        for j in 0..512u64 {
            let i = (j * 193) % 512;
            let start = (1u64 << 36) + i * 16;
            ix.check_free(start, start + 8).unwrap();
            ix.insert(&mem, start, start + 8).unwrap();
        }
        for i in 0..512 {
            let off = (1u64 << 36) + i * 16;
            assert_eq!(ix.get(off), Some(&(off + 8)));
            assert_eq!(ix.check_free(off - 1, off + 1), Err(Error::Corrupt));
            assert_eq!(ix.check_free(off + 7, off + 10), Err(Error::Corrupt));
            assert_eq!(ix.check_free(off, off + 8), Err(Error::Corrupt));
            assert_eq!(ix.check_free(off + 8, off + 16), Ok(()));
        }
    }
}

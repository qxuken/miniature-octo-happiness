//! Immutable bookmark pages. COMMIT protects the count and root offset. All
//! child pages and DATA objects precede the page that references them.
use super::*;
use crate::engine::catalog::{FANOUT, Link, Page};

pub(super) const CATALOG: u32 = 7;

impl Encoder<'_> {
    pub(super) fn catalog_page(&mut self, link: &Link, reuse: bool) -> Result<Link> {
        if reuse && link.offset != 0 {
            return Ok(link.clone());
        }
        let mut payload = Writer::new(self.mem);
        payload.int(u64::from(link.shift()))?;
        let page = match &*link.page {
            Page::Leaf(rows) => {
                payload.int(rows.len() as u64)?;
                for row in rows {
                    let data = self.data(&row.head, row.next_collection)?;
                    payload.int(row.id)?;
                    payload.int(row.head.revision)?;
                    payload.int(data)?;
                    payload.int(row.head.data_revision)?;
                }
                link.page.clone()
            }
            Page::Branch { shift, children } => {
                payload.int(children.len() as u64)?;
                let mut encoded = ChargedVec::new();
                self.mem.reserve(&mut encoded, children.len())?;
                for child in children {
                    let child = self.catalog_page(child, reuse)?;
                    payload.int(child.offset)?;
                    encoded.push(child);
                }
                self.mem.shared(Page::Branch {
                    shift: *shift,
                    children: encoded,
                })?
            }
        };
        let (offset, _) = self.object(CATALOG, &payload.bytes)?;
        Ok(Link { page, offset })
    }
}

pub(super) struct Bounds {
    pub next_id: u64,
    pub current_data: u64,
    pub next_collection: u64,
    pub remaining: usize,
}

impl Reader<'_> {
    pub(super) fn catalog_page(
        &mut self,
        offset: u64,
        bound: u64,
        parent_born: u64,
        parent_shift: u32,
        catalog: &mut Bounds,
    ) -> Result<Link> {
        let object = self.object(offset, CATALOG, bound)?;
        let mut c = Cursor::new(&object.payload);
        let shift = u32::try_from(c.int()?).map_err(|_| Error::Corrupt)?;
        let count = c.count(FANOUT)?;
        if count == 0
            || shift >= parent_shift
            || shift > 60
            || !shift.is_multiple_of(5)
            || object.born > parent_born
        {
            return Err(Error::Corrupt);
        }
        let page = if shift == 0 {
            catalog.remaining = catalog.remaining.checked_sub(count).ok_or(Error::Corrupt)?;
            let mut rows = ChargedVec::new();
            self.mem.reserve(&mut rows, count)?;
            let mut previous = 0;
            for _ in 0..count {
                let id = c.int()?;
                let revision = c.int()?;
                let data = c.int()?;
                let data_revision = c.int()?;
                if id <= previous
                    || id >= catalog.next_id
                    || (previous != 0 && previous >> 5 != id >> 5)
                    || revision >= object.born
                    || data_revision > revision
                    || data_revision > catalog.current_data
                {
                    return Err(Error::Corrupt);
                }
                previous = id;
                let (collections, next) = self.data(data, offset, data_revision)?;
                if next > catalog.next_collection {
                    return Err(Error::Corrupt);
                }
                rows.push(Retained {
                    id,
                    next_collection: next,
                    head: self.mem.shared(Head {
                        revision,
                        data_revision,
                        collections,
                    })?,
                });
            }
            Page::Leaf(rows)
        } else {
            if count < 2 {
                return Err(Error::Corrupt);
            }
            let mut children = ChargedVec::new();
            self.mem.reserve(&mut children, count)?;
            let mut previous = None;
            for _ in 0..count {
                let child = self.catalog_page(c.int()?, offset, object.born, shift, catalog)?;
                let group = child.first() >> shift;
                if previous.is_some_and(|old| old >= group || old >> 5 != group >> 5) {
                    return Err(Error::Corrupt);
                }
                previous = Some(group);
                children.push(child);
            }
            Page::Branch { shift, children }
        };
        c.done()?;
        Link::new(self.mem, page, offset)
    }
}

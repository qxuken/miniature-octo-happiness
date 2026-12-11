//! Persistent radix tree over monotonically assigned u64 bookmark IDs.
//! Five bits per level bound both the copied path and the verifier's recursion.
use super::*;

pub(crate) const FANOUT: usize = 32;

#[derive(Clone, Default)]
pub(crate) struct Catalog {
    pub root: Option<Link>,
    pub count: usize,
}

#[derive(Clone)]
pub(crate) struct Link {
    pub page: Shared<Page>,
    // Valid only in the image from which this catalog was published or recovered.
    // Fresh-image encoding always relocates the entire catalog.
    pub offset: u64,
}

pub(crate) enum Page {
    Leaf(ChargedVec<Retained>),
    Branch {
        shift: u32,
        children: ChargedVec<Link>,
    },
}

fn copy_items<T: Clone>(mem: &Memory, items: &[T], extra: usize) -> Result<ChargedVec<T>> {
    let mut out = ChargedVec::new();
    mem.reserve(&mut out, items.len() + extra)?;
    out.extend_from_slice(items);
    Ok(out)
}

impl Link {
    pub fn new(mem: &Memory, page: Page, offset: u64) -> Result<Self> {
        Ok(Self {
            page: mem.shared(page)?,
            offset,
        })
    }
    pub fn first(&self) -> u64 {
        match &*self.page {
            Page::Leaf(rows) => rows[0].id,
            Page::Branch { children, .. } => children[0].first(),
        }
    }
    pub fn shift(&self) -> u32 {
        match &*self.page {
            Page::Leaf(_) => 0,
            Page::Branch { shift, .. } => *shift,
        }
    }
    fn singleton(mem: &Memory, row: Retained) -> Result<Self> {
        Self::new(
            mem,
            Page::Leaf(copy_items(mem, std::slice::from_ref(&row), 0)?),
            0,
        )
    }
    fn append(&self, mem: &Memory, row: Retained) -> Result<Self> {
        let difference = self.first() ^ row.id;
        let shift = (63 - difference.leading_zeros()) / 5 * 5;
        if shift > self.shift() {
            let mut children = copy_items(mem, std::slice::from_ref(self), 1)?;
            children.push(Self::singleton(mem, row)?);
            return Self::new(mem, Page::Branch { shift, children }, 0);
        }
        let page = match &*self.page {
            Page::Leaf(old) => {
                let mut rows = copy_items(mem, old, 1)?;
                rows.push(row);
                Page::Leaf(rows)
            }
            Page::Branch { shift, children } => {
                let last = children.last().unwrap();
                let same = last.first() >> shift == row.id >> shift;
                let mut copy = copy_items(mem, children, usize::from(!same))?;
                if same {
                    *copy.last_mut().unwrap() = last.append(mem, row)?;
                } else {
                    copy.push(Self::singleton(mem, row)?);
                }
                Page::Branch {
                    shift: *shift,
                    children: copy,
                }
            }
        };
        Self::new(mem, page, 0)
    }
    fn child(children: &[Link], shift: u32, id: u64) -> Result<usize> {
        children
            .binary_search_by_key(&(id >> shift), |c| c.first() >> shift)
            .map_err(|_| Error::NotFound)
    }
    fn remove(&self, mem: &Memory, id: u64) -> Result<Option<Self>> {
        let page = match &*self.page {
            Page::Leaf(old) => {
                let i = old
                    .binary_search_by_key(&id, |r| r.id)
                    .map_err(|_| Error::NotFound)?;
                if old.len() == 1 {
                    return Ok(None);
                }
                let mut rows = copy_items(mem, old, 0)?;
                rows.remove(i);
                Page::Leaf(rows)
            }
            Page::Branch { shift, children } => {
                let i = Self::child(children, *shift, id)?;
                let child = children[i].remove(mem, id)?;
                if child.is_none() && children.len() == 2 {
                    return Ok(Some(children[1 - i].clone()));
                }
                let mut copy = copy_items(mem, children, 0)?;
                match child {
                    Some(c) => copy[i] = c,
                    None => {
                        copy.remove(i);
                    }
                }
                Page::Branch {
                    shift: *shift,
                    children: copy,
                }
            }
        };
        Ok(Some(Self::new(mem, page, 0)?))
    }
}
impl Catalog {
    pub fn len(&self) -> usize {
        self.count
    }
    pub fn get(&self, id: u64) -> Option<&Retained> {
        let mut link = self.root.as_ref()?;
        loop {
            match &*link.page {
                Page::Leaf(rows) => {
                    return rows
                        .binary_search_by_key(&id, |r| r.id)
                        .ok()
                        .map(|i| &rows[i]);
                }
                Page::Branch { shift, children } => {
                    link = &children[Link::child(children, *shift, id).ok()?]
                }
            }
        }
    }
    pub fn push(&mut self, mem: &Memory, row: Retained) -> Result<()> {
        let root = match &self.root {
            None => Link::singleton(mem, row)?,
            Some(root) => root.append(mem, row)?,
        };
        self.root = Some(root);
        self.count += 1;
        Ok(())
    }
    pub fn remove(&mut self, mem: &Memory, id: u64) -> Result<()> {
        self.root = self.root.as_ref().ok_or(Error::NotFound)?.remove(mem, id)?;
        self.count -= 1;
        Ok(())
    }
    pub fn iter(&self) -> Iter<'_> {
        self.into_iter()
    }
}
pub(crate) struct Iter<'a> {
    rows: std::slice::Iter<'a, Retained>,
    branches: [std::slice::Iter<'a, Link>; 13],
    depth: usize,
}
impl<'a> Iter<'a> {
    fn descend(&mut self, mut link: &'a Link) {
        loop {
            match &*link.page {
                Page::Leaf(rows) => {
                    self.rows = rows.iter();
                    return;
                }
                Page::Branch { children, .. } => {
                    self.branches[self.depth] = children[1..].iter();
                    self.depth += 1;
                    link = &children[0];
                }
            }
        }
    }
}
impl<'a> Iterator for Iter<'a> {
    type Item = &'a Retained;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(row) = self.rows.next() {
                return Some(row);
            }
            let i = self.depth.checked_sub(1)?;
            if let Some(link) = self.branches[i].next() {
                self.descend(link)
            } else {
                self.depth = i
            }
        }
    }
}
impl<'a> IntoIterator for &'a Catalog {
    type Item = &'a Retained;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        let mut iter = Iter {
            rows: [].iter(),
            branches: std::array::from_fn(|_| [].iter()),
            depth: 0,
        };
        if let Some(root) = &self.root {
            iter.descend(root)
        }
        iter
    }
}

#[cfg(test)]
mod tests;

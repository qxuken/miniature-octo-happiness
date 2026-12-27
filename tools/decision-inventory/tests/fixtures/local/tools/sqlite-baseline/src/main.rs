// Probe the real seed before publication. Later batches can overwrite every
// key in the seed. Also check every lookup before reducing the scan to a hash.
#[cfg(test)]
trait InitialRows {
    fn submit(&mut self, db: &Database, work: Work);
}
#[cfg(test)]
impl InitialRows for weekend_db::Transaction<'_> {
    fn submit(&mut self, db: &Database, work: Work) {
        assert_eq!(self.count(db.collection_id(1)), Ok(work.keys as usize));
        assert_eq!(self.commit(), Ok(2));
    }
}

#[cfg(test)]
trait Scanned {
    fn claim(&mut self, key: &u64) -> Option<Vec<u8>>;
}
#[cfg(test)]
impl Scanned for std::collections::BTreeMap<u64, Vec<u8>> {
    fn claim(&mut self, key: &u64) -> Option<Vec<u8>> {
        let row = self.remove(key);
        assert!(row.is_some(), "missing scanned key {key}");
        row
    }
}

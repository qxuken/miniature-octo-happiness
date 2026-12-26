// Keep the original argument contract for the full native example.
fn lifecycle_argument() -> std::ffi::OsString {
    std::env::args_os()
        .nth(1)
        .expect("provide a new output directory")
}

#[cfg(test)]
mod tests_local {
    use weekend_db::{Database, Limits, Result, storage::SimulatedDisk};
    pub(super) fn run(verify: fn(&Database, u64, &[(u64, u64)]) -> Result<()>) -> Result<()> {
        let db = Database::create_on(
            SimulatedDisk::new()?,
            *b"lifecycle-verify",
            Limits::default(),
        )?;
        let collection = db.create_collection()?;
        let mut history = vec![];
        for n in [11_u64, 27, 31] {
            let mut bytes = vec![n as u8; 256 * 1024];
            bytes[..8].copy_from_slice(&n.to_le_bytes());
            let mut tx = db.begin();
            tx.put(collection, b"checkpoint", &db.bytes(&bytes)?)?;
            tx.commit()?;
            if n != 31 {
                history.push((db.retain_snapshot(&db.snapshot())?, n));
            }
        }
        verify(&db, 31, &history)
    }
    #[test]
    fn current_and_retained_payloads() {
        let checks = super::v::collect(|| assert_eq!(super::main(), Ok(())));
        checks.expect("bytes.len(),PAYLOAD", 3);
        checks.expect("&bytes[..8]", 3);
        checks.expect("bytes[8..].iter()", 3);
    }
}

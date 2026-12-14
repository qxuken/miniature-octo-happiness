//! Shared by the maintenance and snapshot CLIs. Input is always operator supplied.
use std::ffi::OsString;
use weekend_db::{Error, Limits, Result};

pub fn parse(args: &[OsString]) -> Result<(Option<Limits>, &[OsString])> {
    if !args.first().is_some_and(|flag| flag == "--db-limits") {
        return Ok((None, args));
    }
    let raw = args.get(1).and_then(|v| v.to_str()).ok_or(Error::Invalid)?;
    let mut limits = Limits::default();
    let mut seen = 0u16;
    for pair in raw.split(',') {
        let (key, value) = pair.split_once('=').ok_or(Error::Invalid)?;
        let (bit, field) = match key {
            "max_bytes" => (1, &mut limits.max_bytes),
            "max_value_bytes" => (2, &mut limits.max_value_bytes),
            "max_collection_keys" => (4, &mut limits.max_collection_keys),
            "max_entries" => (8, &mut limits.max_entries),
            "max_live_bytes" => (16, &mut limits.max_live_bytes),
            "max_depth" => (32, &mut limits.max_depth),
            "max_writes" => (64, &mut limits.max_writes),
            "max_observations" => (128, &mut limits.max_observations),
            "max_transaction_bytes" => (256, &mut limits.max_transaction_bytes),
            _ => return Err(Error::Invalid),
        };
        if seen & bit != 0 {
            return Err(Error::Invalid);
        }
        seen |= bit;
        *field = value.parse().map_err(|_| Error::Invalid)?;
    }
    Ok((Some(limits.validate()?), &args[2..]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_is_explicit_and_unambiguous() {
        assert!(parse(&["check".into()]).unwrap().0.is_none());
        for invalid in [
            "",
            "max_bytes",
            "max_bytes=1,max_bytes=2",
            "max_live_bytes=-1",
            "unknown=9",
            "max_depth=65",
        ] {
            assert!(matches!(
                parse(&["--db-limits".into(), invalid.into()]),
                Err(Error::Invalid)
            ));
        }
        let args = [
            "--db-limits".into(),
            "max_bytes=2097152,max_collection_keys=4097".into(),
            "capture".into(),
        ];
        let (Some(limits), tail) = parse(&args).unwrap() else {
            panic!()
        };
        assert_eq!(limits.max_bytes, 2 << 20);
        assert_eq!(limits.max_collection_keys, 4097);
        assert_eq!(limits.max_entries, 4096);
        assert_eq!(tail, &args[2..]);
    }
}

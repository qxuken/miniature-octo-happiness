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
    fn each_limit_has_a_distinct_slot_and_duplicate_bit() {
        assert_eq!(parse(&[]), Ok((None, &[][..])));
        assert_eq!(parse(&["--db-limits".into()]), Err(Error::Invalid));
        let fields = [
            "max_bytes=11",
            "max_value_bytes=12",
            "max_collection_keys=13",
            "max_entries=14",
            "max_live_bytes=15",
            "max_depth=16",
            "max_writes=17",
            "max_observations=18",
            "max_transaction_bytes=19",
        ];
        let profile = fields.join(",");
        let args = ["--db-limits".into(), profile.clone().into(), "check".into()];
        let expected = Limits {
            max_bytes: 11,
            max_value_bytes: 12,
            max_collection_keys: 13,
            max_entries: 14,
            max_live_bytes: 15,
            max_depth: 16,
            max_writes: 17,
            max_observations: 18,
            max_transaction_bytes: 19,
        };
        assert_eq!(parse(&args), Ok((Some(expected), &args[2..])));
        for field in fields {
            let repeated = format!("{profile},{field}");
            assert_eq!(
                parse(&["--db-limits".into(), repeated.into()]),
                Err(Error::Invalid),
                "{field}"
            );
        }
    }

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

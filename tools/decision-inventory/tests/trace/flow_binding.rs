//! The exit prefix pins a substitution after the original error conversion.
pub fn valid(name: &str) -> bool {
    let op = name.strip_prefix("exit-").unwrap_or(name);
    op == "propagate"
        || op.strip_prefix("later-").is_some_and(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
}

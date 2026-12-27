const TOKEN_QUERY: u32 = 8;
const TOKEN_ADJUST_DEFAULT: u32 = 128;
thread_local! {
    static DENY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn assign(sid: [u32; 17]) -> i32 {
    ATTEMPTS.set(ATTEMPTS.get() + 1);
    i32::from(sid == [3; 17] && !DENY.get())
}
pub(super) fn attempts() -> usize {
    ATTEMPTS.take()
}
#[cfg(test)]
mod tests_local {
    use super::*;
    use identity::Reply;

    #[test]
    fn offline_owner_assignment_stops_at_the_first_failed_call() {
        for (response, deny, reason, count) in [
            (Reply::Length(68), false, None, 1),
            (Reply::OpenDenied, false, Some("token unavailable"), 0),
            (Reply::QueryDenied, false, Some("user unavailable"), 0),
            (Reply::Length(68), true, Some("assignment refused"), 1),
        ] {
            identity::script(response);
            DENY.set(deny);
            let result = set_copy_owner();
            assert_eq!(result.err().map(|e| e.to_string()).as_deref(), reason);
            assert_eq!(attempts(), count);
        }
    }
}

fn denied() -> io::Error {
    io::Error::other("assignment refused")
}

// A typed transcript shared by the two private consumers. It contains no
// native token, process identifier, pointer or raw memory access.
#[derive(Clone, Copy)]
pub(super) enum Reply {
    OpenDenied,
    QueryDenied,
    Length(usize),
}
pub(crate) struct OwnedHandle(u32);
thread_local! {
    static RESPONSE: std::cell::Cell<Reply> = const {std::cell::Cell::new(Reply::Length(68))};
}
pub(super) fn script(response: Reply) {
    RESPONSE.set(response);
}
fn open_token(access: u32) -> i32 {
    i32::from(matches!(access, 8 | 136) && !matches!(RESPONSE.get(), Reply::OpenDenied))
}
fn query_token(token: &OwnedHandle) -> i32 {
    i32::from(matches!(token.0, 8 | 136) && !matches!(RESPONSE.get(), Reply::QueryDenied))
}
fn sid_length() -> usize {
    match RESPONSE.get() {
        Reply::Length(n) => n,
        _ => 68,
    }
}

fn copy_sid(sid: &mut [u32; 17], length: usize) {
    for word in sid.iter_mut().take(length / size_of::<u32>()) {
        *word = 3;
    }
}

#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn offline_identity() {
        script(Reply::OpenDenied);
        assert_eq!(
            process_token(8).err().map(|e| e.to_string()).as_deref(),
            Some("token unavailable")
        );
        script(Reply::QueryDenied);
        let token = process_token(8);
        assert!(token.is_ok());
        let token = token.unwrap();
        assert_eq!(
            token_user(&token).err().map(|e| e.to_string()).as_deref(),
            Some("user unavailable")
        );
        for n in [0, 69] {
            script(Reply::Length(n));
            assert_eq!(
                token_user(&token).err().map(|e| e.kind()),
                Some(io::ErrorKind::InvalidData)
            );
        }
        script(Reply::Length(8));
        let mut short = [0; 17];
        short[..2].fill(3);
        assert_eq!(token_user(&token).ok(), Some(short));
        script(Reply::Length(68));
        assert_eq!(token_user(&token).ok(), Some([3; 17]));
    }
}

fn open_error() -> io::Error {
    io::Error::other(if matches!(RESPONSE.get(), Reply::OpenDenied) {
        "token unavailable"
    } else {
        "user unavailable"
    })
}

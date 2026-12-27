// Disposable example binaries only. Preserve the actual socket calls and
// query both timeouts. Verify the connected pair BEFORE entering thread::scope
// so omitting an endpoint cannot launch a worker without a deadline.
mod socket_checks {
    use std::{
        cell::RefCell,
        io,
        net::{SocketAddr, TcpStream},
        time::Duration,
    };
    type Endpoints = (SocketAddr, SocketAddr);
    thread_local! {
        static PAIR: RefCell<Vec<Endpoints>> = const {RefCell::new(Vec::new())};
    }
    pub(super) trait Settings {
        fn log_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()>;
    }
    impl Settings for TcpStream {
        fn log_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
            self.set_write_timeout(timeout)?;
            let expected = Some(Duration::from_secs(5));
            assert_eq!(self.read_timeout()?, expected);
            assert_eq!(self.write_timeout()?, expected);
            let endpoints = (self.local_addr()?, self.peer_addr()?);
            PAIR.with_borrow_mut(|pair| pair.push(endpoints));
            Ok(())
        }
    }
    pub(super) fn ready() {
        let pair = PAIR.take();
        assert_eq!(pair.len(), 2);
        assert_eq!(pair[0], (pair[1].1, pair[1].0));
    }
}
// Four bytes of indentation before the scope expression keep source offsets.
use socket_checks::{Settings, ready as v};

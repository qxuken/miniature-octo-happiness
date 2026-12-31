// These shims live only in the disposable test copy. Existing native tests keep
// their normal system inputs. A transcript is installed before the first call
// to any instrumented function and cannot be changed by a decision mutation.
use std::{cell::RefCell, collections::VecDeque, process::ExitStatus};
type Rows = BTreeMap<i32, Identity>;

#[derive(Default)]
struct Transcript {
    now: Option<Instant>,
    sleeps: usize,
    status: i32,
    no_spawn: bool,
    session_failed: bool,
    limit_failed: bool,
    sessions: usize,
    limits: Vec<(u64, u64)>,
    setup_result: Option<Result<(), i32>>,
    simulated_child: bool,
    cwd: Option<PathBuf>,
    env: BTreeMap<String, String>,
    stream: VecDeque<io::Result<Vec<u8>>>,
    table_reads: usize,
    cancelled: bool,
    running: usize,
    polls: usize,
    samples: usize,
    poll_error: bool,
    rss_error: bool,
    group_error: Option<i32>,
    signal_error: bool,
    registration_error: Option<i32>,
    os_error: Option<i32>,
    apple: Option<bool>,
    reaped_error: bool,
    wait_error: bool,
    reap_error: bool,
    reap_timeout: bool,
    events: Vec<(i32, i32)>,
    tables: VecDeque<Option<Rows>>,
    last: Rows,
    #[cfg(not(target_os = "linux"))]
    response: Option<String>,
    #[cfg(not(target_os = "linux"))]
    reads: VecDeque<io::Result<Vec<u8>>>,
    #[cfg(not(target_os = "linux"))]
    killed: bool,
}
thread_local! {
    static TAPE: RefCell<Option<Transcript>> = const { RefCell::new(None) };
}
// A simulated launch has no OS child producing output. A concurrent fork
// can briefly inherit a writer until exec, long enough to exhaust the
// virtual cleanup clock. Model EOF only for that simulated child. Direct
// pipe tests and actual children still read the nonblocking descriptor.
trait DrainRead {
    fn pull(&mut self, buf: &mut [u8]) -> io::Result<usize>;
}
impl DrainRead for PipeReader {
    fn pull(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if scripted() {
            let (next, simulated) = script(|t| (t.stream.pop_front(), t.simulated_child));
            if let Some(read) = next {
                let bytes = read?;
                buf[..bytes.len()].copy_from_slice(&bytes);
                return Ok(bytes.len());
            }
            if simulated {
                return Ok(0);
            }
        }
        self.read(buf)
    }
}

fn scripted() -> bool {
    TAPE.with_borrow(Option::is_some)
}

// The transcript never leaves the test thread. Only the original,
// uninstrumented pre_exec registration may reach a native child.
fn setup_call(command: &mut Command, limit: Option<u64>, check: impl FnOnce() -> io::Result<()>) {
    if scripted() {
        let result = check().map_err(|e| e.raw_os_error().unwrap());
        script(|t| t.setup_result = Some(result));
    } else {
        native_setup(command, limit);
    }
}

mod tape {
    use super::*;
    pub(super) fn setsid() -> i32 {
        script(|t| {
            t.sessions += 1;
            if t.session_failed { -1 } else { 123 }
        })
    }
    pub(super) fn setrlimit(_: impl Copy, limit: &libc::rlimit) -> i32 {
        script(|t| {
            t.limits.push((limit.rlim_cur, limit.rlim_max));
            if t.limit_failed { -1 } else { 0 }
        })
    }
    pub(super) fn error() -> io::Error {
        io::Error::from_raw_os_error(script(|t| {
            if t.session_failed {
                libc::EPERM
            } else {
                libc::EINVAL
            }
        }))
    }
}

// Hook identities stay local to this test thread. Native observations keep
// using real registrations. No mock identifier can reach unregister().
use actions::result as os;
mod actions {
    use super::*;
    pub(super) enum Slot {
        Native(signal_hook::SigId),
        Mock(i32),
    }
    pub(super) fn register(sig: i32, flag: Arc<AtomicBool>) -> io::Result<Slot> {
        if !scripted() {
            return signal_hook::flag::register(sig, flag).map(Slot::Native);
        }
        script(|t| {
            t.events.push((1, sig));
            if t.registration_error == Some(sig) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            if sig == libc::SIGTERM {
                flag.store(true, Ordering::Relaxed);
            }
            Ok(Slot::Mock(sig))
        })
    }
    pub(super) fn remove(id: Slot) {
        match id {
            Slot::Native(id) => {
                signal_hook::low_level::unregister(id);
            }
            Slot::Mock(sig) => script(|t| t.events.push((-1, sig))),
        }
    }
    pub(super) fn result(native: impl FnOnce() -> i32) -> i32 {
        if scripted() {
            script(|t| if t.os_error.is_none() { 0 } else { -1 })
        } else {
            native()
        }
    }
    pub(super) fn error() -> io::Error {
        if scripted() {
            io::Error::from_raw_os_error(script(|t| t.os_error.unwrap_or(libc::EIO)))
        } else {
            io::Error::last_os_error()
        }
    }
    pub(super) fn apple() -> bool {
        TAPE.with_borrow(|t| t.as_ref().and_then(|t| t.apple))
            .unwrap_or(cfg!(target_os = "macos"))
    }
}
fn script<T>(f: impl FnOnce(&mut Transcript) -> T) -> T {
    TAPE.with_borrow_mut(|state| f(state.as_mut().expect("missing supervisor transcript")))
}
fn sample_clock() -> Instant {
    if scripted() {
        script(|t| *t.now.get_or_insert_with(Instant::now))
    } else {
        Instant::now()
    }
}
fn scripted_wait(d: Duration) {
    if scripted() {
        let next = sample_clock() + d;
        script(|t| {
            t.sleeps += 1;
            if t.sleeps > 1000 {
                panic!("non-terminating transcript")
            }
            t.now = Some(next);
        });
    } else {
        thread::sleep(d)
    }
}
fn duration(started: Instant) -> Duration {
    sample_clock().duration_since(started)
}
fn fake_signals() -> Result<Signals> {
    if !scripted() {
        return Signals::new();
    }
    Ok(Signals {
        ids: vec![],
        cancelled: Arc::new(AtomicBool::new(script(|t| t.cancelled))),
    })
}
fn host_variable(key: &str) -> std::result::Result<String, std::env::VarError> {
    if scripted() {
        Err(std::env::VarError::NotPresent)
    } else {
        std::env::var(key)
    }
}
fn notice(pid: i32, sig: i32) -> Result<()> {
    if !scripted() {
        return signal(pid, sig);
    }
    script(|t| {
        t.events.push((pid, sig));
        ensure!(!t.signal_error, "unavailable signal");
        Ok(())
    })
}
fn finish(pid: u32) -> Result<bool> {
    if !scripted() {
        return exited(pid);
    }
    script(|t| {
        ensure!(!t.reap_error, "unavailable exit");
        Ok(!t.reap_timeout)
    })
}
#[cfg(not(target_os = "linux"))]
fn reply(args: &[&str]) -> Result<String> {
    if !scripted() {
        return probe(args);
    }
    script(|t| t.response.clone()).context("unavailable observer")
}
fn group_mem(group: i32) -> Result<Option<GroupRssSample>> {
    if !scripted() {
        return group_rss(group);
    }
    Ok(Some(GroupRssSample {
        leader_kib: 25,
        group_kib: 42,
        members: 2,
    }))
}

// Preserve calls from existing tests with a real Child. An offline launch
// returns a different child with no process handle and no runnable command.
trait C {
    fn id(&self) -> u32;
    fn wait(&mut self) -> io::Result<ExitStatus>;
}
impl C for Child {
    fn id(&self) -> u32 {
        Child::id(self)
    }
    fn wait(&mut self) -> io::Result<ExitStatus> {
        Child::wait(self)
    }
}
struct Launch(Option<Child>);
impl C for Launch {
    fn id(&self) -> u32 {
        self.0.as_ref().map_or(80_000_001, Child::id)
    }
    fn wait(&mut self) -> io::Result<ExitStatus> {
        if let Some(c) = self.0.as_mut() {
            return c.wait();
        }
        script(|t| {
            t.events.push((80_000_001, 0));
            if t.wait_error {
                Err(io::Error::other("unavailable status"))
            } else {
                Ok(ExitStatus::from_raw(t.status))
            }
        })
    }
}
trait Start {
    fn start(&mut self) -> io::Result<Launch>;
}
impl Start for Command {
    fn start(&mut self) -> io::Result<Launch> {
        if !scripted() {
            return self.spawn().map(Some).map(Launch);
        }
        if script(|t| t.no_spawn) {
            return Err(io::Error::other("no worker"));
        }
        script(|t| {
            t.simulated_child = true;
            t.cwd = self.get_current_dir().map(PathBuf::from);
            t.env = self
                .get_envs()
                .map(|(k, v)| {
                    (
                        k.to_str().unwrap().into(),
                        v.unwrap().to_str().unwrap().into(),
                    )
                })
                .collect();
        });
        Ok(Launch(None))
    }
}
#[cfg(not(target_os = "linux"))]
use probe_child::Watch;
#[cfg(not(target_os = "linux"))]
mod probe_child {
    use super::*;
    pub(super) enum Output {
        Native(std::process::ChildStdout),
        Private(PipeReader),
    }
    impl AsRawFd for Output {
        fn as_raw_fd(&self) -> i32 {
            match self {
                Self::Native(p) => p.as_raw_fd(),
                Self::Private(p) => p.as_raw_fd(),
            }
        }
    }
    impl Read for Output {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if let Self::Native(pipe) = self {
                return pipe.read(buf);
            }
            let Some(read) = script(|t| t.reads.pop_front()) else {
                return Ok(0);
            };
            let bytes = read?;
            buf[..bytes.len()].copy_from_slice(&bytes);
            Ok(bytes.len())
        }
    }
    pub(super) struct Process {
        pub(super) stdout: Option<Output>,
        native: Option<Child>,
    }
    impl Process {
        pub(super) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
            if let Some(c) = self.native.as_mut() {
                return c.try_wait();
            }
            script(|t| {
                t.polls += 1;
                if (!t.killed && t.poll_error) || (t.killed && t.reap_error) {
                    return Err(io::Error::other("unavailable watch"));
                }
                let exited = if t.killed {
                    !t.reap_timeout
                } else {
                    t.polls > t.running
                };
                Ok(exited.then(|| ExitStatus::from_raw(t.status)))
            })
        }
        pub(super) fn kill(&mut self) -> io::Result<()> {
            if let Some(c) = self.native.as_mut() {
                return c.kill();
            }
            script(|t| t.killed = true);
            Ok(())
        }
    }
    pub(super) trait Watch {
        fn watch(&mut self) -> io::Result<Process>;
    }
    impl Watch for Command {
        fn watch(&mut self) -> io::Result<Process> {
            if !scripted() {
                let mut native = self.spawn()?;
                return Ok(Process {
                    stdout: native.stdout.take().map(Output::Native),
                    native: Some(native),
                });
            }
            if script(|t| t.no_spawn) {
                return Err(io::Error::other("no observer"));
            }
            let (pipe, _writer) = io::pipe()?;
            Ok(Process {
                stdout: Some(Output::Private(pipe)),
                native: None,
            })
        }
    }
}
struct Observer;
impl Inspect for Observer {
    fn table(&mut self) -> Result<Rows> {
        script(|t| {
            t.table_reads += 1;
            t.tables.pop_front().unwrap_or_else(|| Some(t.last.clone()))
        })
        .context("unavailable inventory")
    }
    fn exited(&mut self, _pid: u32) -> Result<bool> {
        script(|t| {
            t.polls += 1;
            ensure!(!t.poll_error, "unavailable poll");
            Ok(t.polls > t.running)
        })
    }
    fn kill_group(&mut self, pid: i32) -> Result<()> {
        script(|t| {
            t.events.push((-pid, libc::SIGKILL));
            if let Some(n) = t.group_error {
                return Err(io::Error::from_raw_os_error(n).into());
            }
            Ok(())
        })
    }
    fn reaped(&mut self) -> Result<()> {
        ensure!(!script(|t| t.reaped_error), "still owned");
        Ok(())
    }
    fn rss(&mut self, _pid: u32) -> Result<Option<u64>> {
        script(|t| {
            ensure!(!t.rss_error, "unavailable sample");
            t.samples += 1;
            Ok(match t.samples {
                1 => Some(19),
                2 => None,
                _ => Some(11),
            })
        })
    }
}
pub(super) fn harness(
    request: &Request,
    stdout: File,
    stderr: File,
    report: &mut Report,
    execution: Execution<'_>,
) -> Result<()> {
    // A ready_process worker runs on a fresh thread. Reserve a non-OS argv
    // for this exchange so it cannot fall through to a native spawn.
    if request.argv.first().is_some_and(|a| a == "\0ready-fixture") {
        let stop = execution.stop.context("missing client stop flag")?;
        let mut output = stdout;
        output.write_all(b"ready\n")?;
        let started = Instant::now();
        while !stop.load(Ordering::Relaxed) {
            ensure!(
                started.elapsed() < Duration::from_secs(3),
                "worker stop missing"
            );
            thread::sleep(Duration::from_millis(1));
        }
        report.stopped = true;
        report.returncode = Some(-libc::SIGKILL);
        if request.argv[1] == "both" {
            report.failure = Some("fixture exit".into());
        }
        return Ok(());
    }
    if !scripted() {
        return execute(request, stdout, stderr, report, execution);
    }
    execute_with(request, stdout, stderr, report, execution, &mut Observer)
}
#[cfg(target_os = "macos")]
use proc_rows::read_stat;
#[cfg(target_os = "macos")]
mod proc_rows {
    use super::*;
    use std::{
        ffi::OsString,
        path::{Path, PathBuf},
    };
    pub(super) struct Entry(String);
    impl Entry {
        pub(super) fn file_name(&self) -> OsString {
            self.0.clone().into()
        }
        pub(super) fn path(&self) -> PathBuf {
            PathBuf::from(&self.0)
        }
    }
    thread_local! {
        static ROWS:RefCell<Vec<(String,io::Result<Vec<u8>>)>>=const {RefCell::new(Vec::new())};
    }
    thread_local! {
        static STATUS:RefCell<Option<(u32,io::Result<String>)>>=const {RefCell::new(None)};
    }
    pub(super) fn set_status(pid: u32, row: io::Result<String>) {
        assert!(STATUS.replace(Some((pid, row))).is_none());
    }
    pub(super) fn active() -> bool {
        STATUS.with_borrow(Option::is_some)
    }
    pub(super) fn status(pid: u32) -> io::Result<String> {
        let (owner, result) = STATUS.take().expect("unrequested status");
        assert_eq!(owner, pid);
        result
    }

    pub(super) fn install(rows: Vec<(String, io::Result<Vec<u8>>)>) {
        ROWS.set(rows)
    }
    pub(super) fn entries() -> io::Result<Vec<io::Result<Entry>>> {
        ROWS.with_borrow(|rows| Ok(rows.iter().map(|(n, _)| Ok(Entry(n.clone()))).collect()))
    }
    pub(super) fn read_stat(path: &Path) -> io::Result<io::Cursor<Vec<u8>>> {
        ROWS.with_borrow(|rows| {
            let (_, bytes) = rows
                .iter()
                .find(|(n, _)| Path::new(n).join("stat") == path)
                .expect("unknown stat file");
            match bytes {
                Ok(b) => Ok(io::Cursor::new(b.clone())),
                Err(e) => Err(io::Error::from_raw_os_error(e.raw_os_error().unwrap())),
            }
        })
    }
}

#[cfg(test)]
mod tests_local {
    #[cfg(target_os = "macos")]
    fn stat_row(
        pid: i32,
        state: &str,
        parent: i32,
        group: i32,
        pages: &str,
    ) -> (String, io::Result<Vec<u8>>) {
        (
            pid.to_string(),
            Ok(format!(
                "{pid} (nested (name)) {state} {parent} {group} {}77 0 {pages}\n",
                "0 ".repeat(16)
            )
            .into_bytes()),
        )
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn linux_rows_account_for_disappearing_processes_and_live_group_pages() {
        let me = std::process::id() as i32;
        proc_rows::install(vec![
            ("self".into(), Ok(vec![])),
            stat_row(me, "S", 1, me, "3"),
            stat_row(me + 1, "D", me, me, "2"),
            stat_row(me + 2, "Z", me, me, "18"),
            stat_row(me + 3, "R", 1, me + 3, "27"),
            stat_row(me + 4, "R", 0, -1, "91"),
            ((me + 5).to_string(), Ok(vec![])),
            (
                (me + 6).to_string(),
                Err(io::Error::from_raw_os_error(libc::ENOENT)),
            ),
            (
                (me + 7).to_string(),
                Err(io::Error::from_raw_os_error(libc::ESRCH)),
            ),
        ]);
        let table = linux();
        assert!(table.is_ok(), "{table:?}");
        let rows = table.unwrap();
        assert_eq!(
            rows.keys().copied().collect::<Vec<_>>(),
            [me, me + 1, me + 2, me + 3]
        );
        assert_eq!(rows[&(me + 1)].parent, me);
        assert_eq!(rows[&me].start, "77");
        assert_eq!(rows[&(me + 2)].state, "Z");
        let sample = linux_rss(me);
        assert!(matches!(sample, Ok(Some(_))), "{sample:?}");
        let sample = sample.unwrap().unwrap();
        // SAFETY: sysconf only queries the host's constant page size.
        let kib = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64 / 1024;
        assert_eq!(
            (sample.members, sample.leader_kib, sample.group_kib),
            (2, 3 * kib, 5 * kib)
        );
        assert!(matches!(linux_rss(me + 6), Ok(None)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn linux_rss_rejects_a_malformed_member_even_after_a_valid_leader() {
        let me = std::process::id() as i32;
        proc_rows::install(vec![
            stat_row(me, "S", 1, me, "2"),
            ((me + 1).to_string(), Ok(b"malformed".to_vec())),
        ]);
        let result = linux_rss(me);
        assert_eq!(
            result.err().map(|e| format!("{e:#}")),
            Some(format!("process {} stat: missing comm", me + 1))
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn linux_status_separates_a_retired_process_from_an_unreadable_one() {
        let pid = 451;
        for (text, expected) in [
            ("Name:\tdemo\nVmRSS:\t217 kB\nRssFile:\t80 kB", Some(217)),
            ("RssFile:\t80 kB", None),
            ("VmRSS:\tbad kB", None),
        ] {
            proc_rows::set_status(pid, Ok(text.to_owned()));
            assert_eq!(System.rss(pid).ok(), Some(expected));
        }
        proc_rows::set_status(pid, Err(io::ErrorKind::NotFound.into()));
        assert_eq!(System.rss(pid).ok(), Some(None));
        proc_rows::set_status(pid, Err(io::ErrorKind::PermissionDenied.into()));
        let observed = System.rss(pid);
        assert_eq!(
            observed
                .err()
                .and_then(|e| e.downcast::<io::Error>().ok())
                .map(|e| e.kind()),
            Some(io::ErrorKind::PermissionDenied)
        );
        assert!(!proc_rows::active());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn linux_rows_reject_bad_identity_io_and_rss_independently() {
        let me = std::process::id() as i32;
        for (bad, why) in [
            (Ok(b"malformed".to_vec()), "missing comm"),
            (
                Err(io::Error::from_raw_os_error(libc::EACCES)),
                "read process",
            ),
            (Ok(vec![0; 4097]), "process stat length limit"),
        ] {
            proc_rows::install(vec![
                stat_row(me, "R", 1, me, "1"),
                ((me + 1).to_string(), bad),
            ]);
            let result = linux();
            assert!(result.is_err());
            assert!(format!("{:#}", result.unwrap_err()).contains(why));
        }
        for pages in ["", "not-a-number", "18446744073709551615"] {
            proc_rows::install(vec![stat_row(me, "S", 1, me, pages)]);
            assert!(linux().is_ok());
            assert!(linux_rss(me).is_err());
        }
        for invalid in [b"42 (x) R -1 1 ".as_slice(), b"42 (x) R 1 -2 "] {
            let mut bytes = invalid.to_vec();
            bytes.extend("0 ".repeat(17).bytes());
            assert!(proc_identity(&bytes, 42).is_err());
        }
    }

    use super::*;
    use crate::support::Scratch;
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            TAPE.take();
        }
    }
    fn setup(t: Transcript) -> (Reset, Scratch, Request) {
        assert!(TAPE.replace(Some(t)).is_none());
        let (dir, mut r) = super::super::tests::fixture("");
        r.argv = vec![dir.path().join("missing-worker").display().to_string()];
        (Reset, dir, r)
    }
    fn row(pid: i32, parent: i32, group: i32) -> Identity {
        Identity {
            pid,
            parent,
            group,
            start: format!("start-{pid}"),
            state: "R".into(),
        }
    }
    fn map(rows: impl IntoIterator<Item = Identity>) -> Rows {
        rows.into_iter().map(|r| (r.pid, r)).collect()
    }
    const ROOT: i32 = 80_000_001;

    #[test]
    fn setup_transcript_preserves_session_and_limit_order() {
        for (limit, session_failed, limit_failed, error, bounds) in [
            (None, false, false, None, vec![]),
            (Some(32), true, false, Some(libc::EPERM), vec![]),
            (Some(64), false, false, None, vec![(64, 64)]),
            (Some(128), false, true, Some(libc::EINVAL), vec![(128, 128)]),
        ] {
            let (_scope, _dir, mut request) = setup(Transcript {
                no_spawn: true,
                session_failed,
                limit_failed,
                ..Transcript::default()
            });
            request.file_limit = limit;
            let report = run(&request).unwrap();
            assert_eq!(report.failure.as_deref(), Some("spawn child: no worker"));
            assert!(report.pid.is_none() && report.cleanup_verified);
            script(|t| {
                assert_eq!(t.sessions, 1);
                assert_eq!(t.limits, bounds);
                assert_eq!(t.setup_result, Some(error.map_or(Ok(()), Err)));
            });
        }
    }

    #[test]
    fn offline_signal_registration_and_status() {
        let (_scope, _dir, _request) = setup(Transcript::default());
        assert!(matches!(exited(ROOT as u32), Ok(false)));
        assert!(signal(ROOT, 0).is_ok());
        for code in [libc::ESRCH, libc::EPERM] {
            script(|t| t.os_error = Some(code));
            assert_eq!(
                exited(ROOT as u32)
                    .err()
                    .and_then(|e| e.downcast::<io::Error>().ok())
                    .and_then(|e| e.raw_os_error()),
                Some(code)
            );
            assert_eq!(signal(ROOT, 0).is_ok(), code == libc::ESRCH);
        }
        let hooks = Signals::new();
        assert!(hooks.is_ok_and(|s| s.requested()));
        let (first, second) = (libc::SIGINT, libc::SIGTERM);
        assert_eq!(
            script(|t| std::mem::take(&mut t.events)),
            [(1, first), (1, second), (-1, first), (-1, second)]
        );
        script(|t| t.registration_error = Some(second));
        assert!(Signals::new().is_err());
        assert_eq!(
            script(|t| std::mem::take(&mut t.events)),
            [(1, first), (1, second), (-1, first)]
        );
        let cancellation = super::super::Cancellation::new();
        assert!(cancellation.is_err());
        script(|t| t.registration_error = None);
        let cancellation = super::super::Cancellation::new();
        assert!(cancellation.is_ok_and(|c| c.requested()));
    }
    #[test]
    fn descendants_require_ancestry_or_unreused_group() {
        let groups = map([
            row(ROOT, 1, ROOT),
            row(2, ROOT, 9),
            row(3, 2, 3),
            row(4, 1, 3),
            row(5, 1, ROOT),
            row(6, 1, 2),
            row(7, 1, 7),
            row(8, 7, 7),
        ]);
        let mut owned = Rows::new();
        descendants(&groups, Some(ROOT), &mut owned);
        assert_eq!(owned.keys().copied().collect::<Vec<_>>(), [2, 3, 4, 5]);
        for (present, leader, reused, children) in [
            (true, true, false, vec![2, 3, 4]),
            (true, false, false, vec![2, 3]),
            (true, true, true, vec![2]),
            (false, true, false, vec![2, 4]),
            (false, false, false, vec![2]),
        ] {
            let mut known = row(2, 1, if leader { 2 } else { 1 });
            let mut table = map([row(3, 2, 9), row(4, 1, 2)]);
            if present {
                table.insert(2, known.clone());
            }
            if reused {
                known.start = "earlier".into();
            }
            let mut owned = map([known]);
            descendants(&table, None, &mut owned);
            assert_eq!(owned.keys().copied().collect::<Vec<_>>(), children);
        }
    }
    #[test]
    fn journal_rejects_bad_identity_but_keeps_valid_rows() {
        let (_scope, dir, mut r) = setup(Transcript::default());
        let path = dir.path().join("journal");
        let mut owned = Rows::new();
        assert!(journal(&r, &mut owned, true).is_ok());
        fs::write(&path, []).unwrap();
        r.journal = Some(path.join("under-a-file"));
        let error = journal(&r, &mut owned, true).err();
        assert_eq!(
            error
                .as_ref()
                .and_then(|e| e.downcast_ref::<io::Error>())
                .and_then(io::Error::raw_os_error),
            Some(libc::ENOTDIR)
        );
        fs::remove_file(&path).unwrap();
        r.journal = Some(path.clone());
        assert!(journal(&r, &mut owned, true).is_ok());
        let mut empty = row(7, 1, 7);
        empty.start.clear();
        for invalid in [
            row(1, 1, 7),
            row(7, 1, 0),
            empty,
            row(std::process::id() as i32, 1, 7),
        ] {
            let lines = [row(ROOT, 1, ROOT), invalid, row(ROOT + 1, 1, ROOT)];
            let text = lines
                .iter()
                .map(|i| serde_json::to_string(i).unwrap() + "\n")
                .collect::<String>();
            fs::write(&path, text).unwrap();
            let mut actual = Rows::new();
            let result = journal(&r, &mut actual, true);
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some("unverifiable process journal")
            );
            assert_eq!(actual.keys().copied().collect::<Vec<_>>(), [ROOT, ROOT + 1]);
        }
        fs::write(&path, serde_json::to_vec(&row(ROOT, 1, ROOT)).unwrap()).unwrap();
        assert!(journal(&r, &mut owned, false).is_ok());
        assert!(owned.is_empty());
        assert!(journal(&r, &mut owned, true).is_ok());
        assert_eq!(owned[&ROOT].group, ROOT);
        fs::write(&path, b"{").unwrap();
        assert!(journal(&r, &mut owned, false).is_ok());
        assert!(journal(&r, &mut owned, true).is_err());
        fs::write(&path, b"{\n").unwrap();
        assert!(journal(&r, &mut owned, false).is_err());
        r.journal = Some(dir.path().into());
        assert!(journal(&r, &mut owned, true).is_err());
    }
    #[test]
    fn simulated_child_stream_finishes_even_if_a_writer_is_inherited() {
        let (_scope, _dir, _) = setup(Transcript::default());
        let (mut pipe, writer) = io::pipe().unwrap();
        nonblocking(pipe.as_raw_fd()).unwrap();
        let inherited = writer.try_clone().unwrap();
        drop(writer);
        let mut buf = [0; 8];
        assert_eq!(
            pipe.pull(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        script(|t| {
            t.stream = [Err(io::ErrorKind::WouldBlock.into()), Ok(b"tail".to_vec())].into();
        });
        let worker = Command::new("scripted").start().unwrap();
        assert!(worker.0.is_none());
        assert_eq!(
            pipe.pull(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(pipe.pull(&mut buf).unwrap(), 4);
        assert_eq!(&buf[..4], b"tail");
        assert_eq!(pipe.pull(&mut buf).unwrap(), 0);
        // Direct descriptor reads still see the open writer.
        assert_eq!(
            pipe.read(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        drop(inherited);
    }
    #[test]
    fn drain_tracks_partial_buffers_cap_and_eof() {
        for (cap, exclusive, valid, prefix) in [
            (4, false, true, "abcd"),
            (4, true, false, "abcd"),
            (5, true, true, "abcd"),
            (3, false, false, "abc"),
        ] {
            let (_scope, _dir, r) = setup(Transcript::default());
            let (pipe, mut writer) = io::pipe().unwrap();
            nonblocking(pipe.as_raw_fd()).unwrap();
            let mut stream = Stream {
                pipe,
                file: new_file(&r.stdout).unwrap(),
                count: 0,
                eof: false,
            };
            assert!(stream.drain(cap, exclusive).is_ok());
            assert!(!stream.eof);
            writer.write_all(b"ab").unwrap();
            assert!(stream.drain(cap, exclusive).is_ok());
            assert_eq!(stream.count, 2);
            // Reproduce a descriptor still held by another process before
            // exec. An empty pipe with a live writer must not report EOF.
            let last_writer = writer.try_clone().unwrap();
            writer.write_all(b"cd").unwrap();
            drop(writer);
            assert_eq!(stream.drain(cap, exclusive).is_ok(), valid);
            assert!(!stream.eof);
            drop(last_writer);
            if valid {
                assert!(stream.drain(cap, exclusive).is_ok());
            }
            assert_eq!(stream.eof, valid);
            assert_eq!(stream.count, prefix.len() as u64);
            assert_eq!(fs::read(&r.stdout).unwrap(), prefix.as_bytes());
        }
    }
    #[test]
    fn rss_members_count_leader_and_check_overflow() {
        let mut sample = GroupRssSample::default();
        assert!(add_group_member(&mut sample, true, 15).is_ok());
        assert!(add_group_member(&mut sample, false, 4).is_ok());
        assert_eq!(
            (sample.leader_kib, sample.group_kib, sample.members),
            (15, 19, 2)
        );
        sample.members = u32::MAX;
        assert!(add_group_member(&mut sample, false, 1).is_err());
        sample.members = 0;
        assert!(add_group_member(&mut sample, false, u64::MAX).is_err());
    }
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn parse_observer_rows_and_sample_group() {
        let (_scope, _dir, _r) = setup(Transcript::default());
        let observer = std::process::id() as i32;
        let set = |text: String| script(|t| t.response = Some(text));
        assert_eq!(table().unwrap_err().to_string(), "unavailable observer");
        for (s, why) in [
            ("", "process inventory omits observer"),
            ("123", "invalid process identity"),
            ("bad 1 2 Mon Jan 1 00:00:00 2020 R", "invalid process ID"),
            (
                "2 bad 2 Mon Jan 1 00:00:00 2020 R",
                "invalid parent process ID",
            ),
            (
                "2 1 bad Mon Jan 1 00:00:00 2020 R",
                "invalid process group ID",
            ),
        ] {
            set(s.into());
            assert_eq!(table().unwrap_err().to_string(), why);
        }
        let sibling = observer + 1;
        set(format!(
            "{observer} 1 2 Mon Jan 1 00:00:00 2020 R\n{sibling} {observer} 3 Tue Feb 2 10:00:00 2021 S"
        ));
        let inventory = table();
        assert!(inventory.is_ok());
        let inventory = inventory.unwrap();
        assert_eq!(inventory.len(), 2);
        assert_eq!(inventory[&observer].start, "Mon Jan 1 00:00:00 2020");
        assert_eq!(inventory[&sibling].parent, observer);
        for bad in [
            "\n",
            "bad",
            "2",
            "2 b",
            "2 1",
            "2 1 b",
            "2 1 12",
            "2 1 12 R x",
        ] {
            set(bad.into());
            assert!(group_rss(4).is_err(), "{bad:?}");
        }
        for omitted in ["", "4 4 0 S", "5 4 10 R", "4 4 3 Z", "4 9 1 R"] {
            set(omitted.into());
            assert!(matches!(group_rss(4), Ok(None)));
        }
        set("4 4 10 S\n5 4 11 R\n6 4 12 Z+\n8 7 13 S".into());
        let got = group_rss(4);
        assert!(matches!(
            got,
            Ok(Some(GroupRssSample {
                leader_kib: 10,
                group_kib: 21,
                members: 2
            }))
        ));
        set(format!("4 4 1 R\n5 4 {} R", u64::MAX));
        assert_eq!(
            group_rss(4).unwrap_err().to_string(),
            "RSS group total overflow"
        );
    }
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn sample_absence_and_probe_errors() {
        let (_scope, _dir, _r) = setup(Transcript::default());
        let rss = || System.rss(ROOT as u32);
        assert!(matches!(rss(), Ok(None)));
        script(|t| t.reap_timeout = true);
        assert_eq!(
            rss().err().map(|e| e.to_string()).as_deref(),
            Some("unavailable observer")
        );
        script(|t| t.reap_error = true);
        assert_eq!(
            rss().err().map(|e| e.to_string()).as_deref(),
            Some("unavailable exit")
        );
        script(|t| t.response = Some(" \n".into()));
        assert!(matches!(rss(), Ok(None)));
        script(|t| t.response = Some(" 124\n".into()));
        assert!(matches!(rss(), Ok(Some(124))));
        script(|t| t.response = Some("bad".into()));
        assert!(rss().is_err());
    }
    const GROUP: (i32, i32) = (-ROOT, libc::SIGKILL);
    const REAP: (i32, i32) = (ROOT, 0);
    fn cleanup(r: &Request, report: &mut Report) -> Result<()> {
        assert!(scripted());
        retire(
            &mut Launch(None),
            r,
            report,
            &mut Rows::new(),
            &mut Observer,
        )
    }

    #[test]
    fn cleanup_reports_the_failed_stage_without_skipping_group_retirement_or_wait() {
        // With just one fault, another failure cannot conceal a missing
        // diagnostic. Both observations still bracket the scripted wait.
        for ((before, waited, after), expected) in [
            (
                (true, false, true),
                "wait after observed exit: unavailable status",
            ),
            (
                (false, true, true),
                "ownership inspection: unavailable inventory",
            ),
            (
                (true, true, false),
                "cleanup inspection: unavailable inventory",
            ),
        ] {
            let member = ROOT + 1;
            let (_scope, _dir, r) = setup(Transcript {
                tables: [
                    before.then(|| map([row(member, ROOT, ROOT)])),
                    after.then(|| map([row(member, 1, ROOT)])),
                ]
                .into(),
                wait_error: !waited,
                status: 7 << 8,
                ..Transcript::default()
            });
            let mut report = Report::default();
            let result = cleanup(&r, &mut report);
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some(expected)
            );
            assert_eq!(report.returncode, waited.then_some(7));
            assert!(!report.cleanup_verified);
            assert_eq!(report.owned_descendants.len(), usize::from(before));
            assert_eq!(
                report.owned_descendants.first().map(|r| r.pid),
                before.then_some(member)
            );
            // A reparented child needs both an original ownership record
            // and a current match. A wait error must not prevent its cleanup.
            let mut events = vec![GROUP, REAP];
            if before && after {
                events.push((member, libc::SIGKILL));
            }
            assert_eq!(script(|t| t.table_reads), 2 + usize::from(before && after));
            assert_eq!(script(|t| t.events.clone()), events);
        }
    }

    #[test]
    fn retire_attests_identity_before_signalling_survivors() {
        let (_scope, dir, mut r) = setup(Transcript {
            running: 2,
            ..Transcript::default()
        });
        let path = dir.path().join("journal");
        r.journal = Some(path.clone());
        fs::write(path, serde_json::to_vec(&row(ROOT + 6, 1, ROOT)).unwrap()).unwrap();
        let mut stale = row(ROOT + 3, 1, ROOT);
        stale.start = "reused".into();
        let mut zombie = row(ROOT + 4, 1, ROOT);
        zombie.state = "Z+".into();
        let before = map((1..=4).map(|n| row(ROOT + n, ROOT, ROOT)));
        let after = map([
            row(ROOT + 1, 1, ROOT),
            row(ROOT + 2, 1, ROOT),
            stale,
            zombie,
            row(ROOT + 5, ROOT, ROOT),
            row(ROOT + 6, 1, ROOT),
        ]);
        script(|t| t.tables = [Some(before), Some(after)].into());
        let mut report = Report::default();
        let result = cleanup(&r, &mut report);
        assert!(result.is_ok(), "{result:?}");
        assert!(report.success());
        assert_eq!(script(|t| t.polls), 3);
        assert_eq!(
            report
                .owned_descendants
                .iter()
                .map(|i| i.pid - ROOT)
                .collect::<Vec<_>>(),
            [1, 2, 3, 4, 6]
        );
        assert_eq!(
            script(|t| t.events.clone()),
            [
                (ROOT, libc::SIGTERM),
                GROUP,
                REAP,
                (ROOT + 1, libc::SIGKILL),
                (ROOT + 2, libc::SIGKILL),
                (ROOT + 6, libc::SIGKILL)
            ]
        );
    }
    #[test]
    fn retire_reports_denied_group_and_observer_failure() {
        for apple in [cfg!(target_os = "macos"), !cfg!(target_os = "macos")] {
            for os_error in [libc::EPERM, libc::EACCES] {
                for state in [Some("Z+"), Some("R"), None] {
                    let (_scope, _dir, r) = setup(Transcript {
                        group_error: Some(os_error),
                        apple: Some(apple),
                        ..Transcript::default()
                    });
                    let table = state.map(|s| {
                        let mut member = row(ROOT, 1, ROOT);
                        member.state = s.into();
                        map([row(5, 1, 5), member])
                    });
                    script(|t| t.tables = [Some(Rows::new()), table].into());
                    let mut report = Report::default();
                    let result = cleanup(&r, &mut report);
                    let pending = apple && os_error == libc::EPERM;
                    assert_eq!(report.success(), pending && state == Some("Z+"));
                    assert_eq!(result.is_ok(), report.success());
                    if let Err(e) = result {
                        let msg = e.to_string();
                        assert!(msg.contains("retire process group:"));
                        assert_eq!(
                            msg.contains("retirement inspection:"),
                            state.is_none() && pending
                        );
                        assert_eq!(
                            msg.contains("cleanup inspection:"),
                            state.is_none() && !pending
                        );
                    }
                    assert_eq!(script(|t| t.events.clone()), [GROUP, REAP]);
                }
            }
        }
    }
    #[test]
    fn retire_keeps_independent_failures_and_deadlines() {
        let (_scope, dir, mut r) = setup(Transcript {
            poll_error: true,
            wait_error: true,
            reaped_error: true,
            ..Transcript::default()
        });
        let path = dir.path().join("journal");
        fs::write(&path, b"bad\n").unwrap();
        r.journal = Some(path);
        script(|t| t.tables = [None, None].into());
        let mut report = Report::default();
        let msg = cleanup(&r, &mut report).unwrap_err().to_string();
        assert_eq!(
            msg,
            "ownership inspection: unavailable inventory; unverifiable process journal; wait: unavailable poll; wait after observed exit: unavailable status; reap verification: still owned; unverifiable process journal; cleanup inspection: unavailable inventory"
        );
        assert!(!report.cleanup_verified);
        assert_eq!(
            script(|t| t.events.clone()),
            [(ROOT, libc::SIGTERM), GROUP, REAP]
        );
        r.journal = None;
        for (error, expected) in [
            (true, "reap: unavailable exit"),
            (false, "worker reap deadline"),
        ] {
            script(|t| {
                *t = Transcript {
                    reap_error: error,
                    reap_timeout: !error,
                    ..Transcript::default()
                }
            });
            assert_eq!(cleanup(&r, &mut report).unwrap_err().to_string(), expected);
            assert_eq!(script(|t| t.events.clone()), [GROUP]);
        }
        script(|t| {
            *t = Transcript {
                signal_error: true,
                tables: [
                    Some(map([row(4, ROOT, ROOT)])),
                    Some(map([row(4, 1, ROOT)])),
                ]
                .into(),
                ..Transcript::default()
            }
        });
        assert_eq!(
            cleanup(&r, &mut report).err().map(|e| e.to_string()),
            Some("descendant kill: unavailable signal".to_owned())
        );
        script(|t| {
            *t = Transcript {
                last: map([row(4, ROOT, ROOT)]),
                ..Transcript::default()
            }
        });
        assert_eq!(
            cleanup(&r, &mut report).unwrap_err().to_string(),
            "owned descendant remains running"
        );
        assert_eq!(script(|t| t.events.len()), 203);
    }
    #[test]
    fn retirement_keeps_group_failure_when_the_reap_deadline_expires() {
        let (_scope, dir, mut r) = setup(Transcript {
            running: 100,
            group_error: Some(libc::EPERM),
            reap_timeout: true,
            ..Transcript::default()
        });
        r.journal = Some(dir.path().join("absent"));
        let mut report = Report::default();
        let failure = cleanup(&r, &mut report).err().map(|e| e.to_string());
        let group = format!(
            "retire process group: {}",
            io::Error::from_raw_os_error(libc::EPERM)
        );
        let message = if cfg!(target_os = "macos") {
            format!("worker reap deadline; {group}")
        } else {
            format!("{group}; worker reap deadline")
        };
        assert_eq!(failure, Some(message));
        assert_eq!(script(|t| (t.polls, t.sleeps)), (30, 530));
        assert_eq!(script(|t| t.events.clone()), [(ROOT, libc::SIGTERM), GROUP]);
        assert!(!report.cleanup_verified);
    }

    #[test]
    fn delayed_output_is_drained_after_reaping_and_errors_are_reported() {
        use io::ErrorKind::{Interrupted, WouldBlock};
        for (errors, expected, bytes) in [
            (vec![Interrupted], None, b"late".as_slice()),
            (
                vec![io::ErrorKind::BrokenPipe],
                Some("pipe failure"),
                b"".as_slice(),
            ),
            (
                vec![WouldBlock; 402],
                Some("output pipe did not close after retirement"),
                b"".as_slice(),
            ),
        ] {
            let mut stream = VecDeque::from([Err(io::Error::from(WouldBlock)), Ok(Vec::new())]);
            stream.extend(
                errors
                    .into_iter()
                    .map(|e| Err(io::Error::new(e, "pipe failure"))),
            );
            stream.push_back(Ok(b"late".to_vec()));
            let (_scope, _dir, r) = setup(Transcript {
                stream,
                ..Transcript::default()
            });
            let result = run(&r);
            assert!(result.is_ok());
            let report = result.unwrap();
            assert_eq!(report.failure.as_deref(), expected);
            assert_eq!(report.returncode, Some(0));
            assert!(report.cleanup_verified);
            assert_eq!(report.stdout_bytes, bytes.len() as u64);
            assert_eq!(report.stderr_bytes, 0);
            assert_eq!(fs::read(&r.stdout).unwrap(), bytes);
            assert_eq!(script(|t| t.stream.len()), usize::from(expected.is_some()));
        }
    }

    #[test]
    fn observation_schedule_samples_ownership_only_once_per_interval() {
        let (_scope, dir, mut r) = setup(Transcript {
            running: 11,
            tables: (1..=3)
                .map(|n| Some(map([row(ROOT + n, ROOT, ROOT)])))
                .collect(),
            ..Transcript::default()
        });
        r.journal = Some(dir.path().join("workers"));
        let result = run(&r);
        assert!(result.is_ok());
        let report = result.unwrap();
        assert!(report.success());
        assert_eq!(script(|t| t.table_reads), 5);
        assert_eq!(
            report
                .owned_descendants
                .iter()
                .map(|i| i.pid)
                .collect::<Vec<_>>(),
            [ROOT + 1, ROOT + 2, ROOT + 3]
        );
    }

    #[test]
    fn only_peak_sampling_admits_the_extended_deadline() {
        for mode in [Sampling::Full, Sampling::Peak, Sampling::Group] {
            let (_scope, _dir, mut r) = setup(Transcript::default());
            r.timeout_seconds = 86_520.;
            let outcome = run_controlled(
                &r,
                Execution {
                    sampling: mode,
                    ..Execution::default()
                },
            );
            let peak = matches!(mode, Sampling::Peak);
            assert_eq!(outcome.as_ref().is_ok_and(|report| report.success()), peak);
            assert_eq!(
                outcome.err().map(|e| e.to_string()),
                (!peak).then(|| "invalid deadline".into())
            );
            assert_eq!(r.stdout.exists(), peak);
        }
    }

    fn saved(r: &Request) -> Report {
        serde_json::from_slice(&fs::read(r.report.as_ref().unwrap()).unwrap()).unwrap()
    }
    #[test]
    fn sample_schedule_distinguishes_peak_group_and_no_samples() {
        for (mode, ticks, enabled) in [
            (Sampling::Full, 11, true),
            (Sampling::Peak, 41, true),
            (Sampling::Group, 11, true),
            (Sampling::Full, 11, false),
        ] {
            let (_scope, dir, mut r) = setup(Transcript {
                running: ticks,
                ..Transcript::default()
            });
            r.sample_rss = enabled;
            r.cwd = Some(dir.path().into());
            r.env = Some(BTreeMap::from([("OFFLINE_CASE".into(), "sampling".into())]));
            if !enabled {
                r.stderr = r.stdout.clone();
            }
            let result = run_controlled(
                &r,
                Execution {
                    sampling: mode,
                    ..Execution::default()
                },
            );
            assert!(result.is_ok());
            let report = result.unwrap();
            assert!(report.success(), "{report:?}");
            assert!(saved(&r).success());
            assert_eq!(script(|t| t.polls), ticks + 1);
            assert_eq!(script(|t| t.cwd.clone()), r.cwd);
            assert_eq!(script(|t| t.env.clone()), *r.env.as_ref().unwrap());
            assert_eq!(script(|t| t.table_reads), 2);
            assert_eq!(script(|t| t.events.clone()), [GROUP, REAP]);
            assert_eq!(report.pid, Some(ROOT as u32));
            assert!(r.stdout.exists() && r.stderr.exists());
            let group = matches!(mode, Sampling::Group);
            assert_eq!(
                report.rss_sample_count,
                if !enabled {
                    0
                } else if group {
                    3
                } else {
                    2
                }
            );
            assert_eq!(
                report.sampled_peak_rss_kib,
                if !enabled {
                    0
                } else if group {
                    25
                } else {
                    19
                }
            );
            assert_eq!(report.group_rss_samples.len(), if group { 3 } else { 0 });
            assert_eq!(
                report.rss_samples_kib,
                if group {
                    vec![25; 3]
                } else if enabled && matches!(mode, Sampling::Full) {
                    vec![19, 11]
                } else {
                    vec![]
                }
            );
        }
    }
    #[test]
    fn outer_journal_records_child_and_inner_journal_tracks_ownership() {
        for same in [false, true] {
            let (_scope, dir, mut r) = setup(Transcript {
                running: 2,
                ..Transcript::default()
            });
            let inner = dir.path().join("inner");
            let outer = if same {
                inner.clone()
            } else {
                dir.path().join("outer")
            };
            r.env = Some(BTreeMap::from([(
                "HELPER_PROCESS_JOURNAL".into(),
                outer.display().to_string(),
            )]));
            r.journal = Some(inner);
            script(|t| {
                if !same {
                    t.tables.push_back(Some(map([row(ROOT, 1, ROOT)])))
                }
                t.tables.push_back(Some(map([row(3, ROOT, ROOT)])));
            });
            let result = run(&r);
            assert!(result.is_ok());
            let report = result.unwrap();
            assert!(report.success(), "{report:?}");
            assert_eq!(report.owned_descendants.len(), 1);
            assert_eq!(report.owned_descendants[0].pid, 3);
            if same {
                assert!(!outer.exists())
            } else {
                assert!(outer.is_file());
                let bytes = fs::read(outer).unwrap();
                assert!(bytes.ends_with(b"\n"));
                assert_eq!(
                    serde_json::from_slice::<Identity>(&bytes).unwrap().pid,
                    ROOT
                );
            }
        }
    }
    #[test]
    fn report_retains_primary_failure_and_cleanup_result() {
        for (t, why) in [
            (
                Transcript {
                    cancelled: true,
                    status: 7 << 8,
                    ..Transcript::default()
                },
                "supervisor cancelled",
            ),
            (
                Transcript {
                    poll_error: true,
                    ..Transcript::default()
                },
                "unavailable poll",
            ),
            (
                Transcript {
                    running: 2,
                    rss_error: true,
                    ..Transcript::default()
                },
                "unavailable sample",
            ),
            (
                Transcript {
                    running: 6,
                    ..Transcript::default()
                },
                "command deadline",
            ),
            (
                Transcript {
                    status: 9 << 8,
                    ..Transcript::default()
                },
                "child exit Some(9)",
            ),
            (
                Transcript {
                    no_spawn: true,
                    ..Transcript::default()
                },
                "spawn child: no worker",
            ),
        ] {
            let (_scope, _dir, mut r) = setup(t);
            r.sample_rss = true;
            r.timeout_seconds = 0.05;
            let result = run(&r);
            assert!(result.is_ok());
            let report = result.unwrap();
            assert_eq!(report.failure.as_deref(), Some(why));
            assert_eq!(saved(&r).failure, report.failure);
            assert!(report.cleanup_verified);
            assert_eq!(report.timed_out, why == "command deadline");
            assert_eq!(report.cancelled, why == "supervisor cancelled");
            assert_eq!(report.pid.is_some(), !why.starts_with("spawn"));
        }
    }
    #[test]
    fn stopped_requires_clean_retirement_and_expected_status() {
        for (status, error, clean) in [
            (libc::SIGKILL, false, true),
            (libc::SIGKILL, true, false),
            (libc::SIGTERM, false, false),
        ] {
            let (_scope, _dir, mut r) = setup(Transcript {
                running: 1,
                status,
                reaped_error: error,
                ..Transcript::default()
            });
            r.report = None;
            let result = run_stoppable(&r, &AtomicBool::new(true));
            assert!(result.is_ok());
            let report = result.unwrap();
            assert!(report.stopped);
            assert_eq!(report.returncode, Some(-status));
            assert_eq!(report.stopped_cleanly(), clean);
            assert_eq!(report.cleanup_failure.is_some(), error);
            assert_eq!(report.failure.is_none(), clean);
        }
    }
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn probe_waits_for_both_exit_and_complete_output() {
        let (_scope, _dir, _r) = setup(Transcript {
            reads: [
                Err(io::ErrorKind::Interrupted.into()),
                Ok(b"first".to_vec()),
                Err(io::ErrorKind::WouldBlock.into()),
                Ok(b" second".to_vec()),
            ]
            .into(),
            ..Transcript::default()
        });
        let result = probe(&[]);
        assert!(matches!(result.as_deref(), Ok("first second")));
        assert_eq!(script(|t| t.polls), 2);
        assert!(!script(|t| t.killed));
        script(|t| {
            *t = Transcript {
                running: 2,
                reads: (0..17).map(|_| Ok(vec![b'a'])).collect(),
                ..Transcript::default()
            }
        });
        assert_eq!(probe(&[]).ok(), Some("a".repeat(17)));
        assert_eq!(script(|t| t.polls), 3);
        assert!(!script(|t| t.killed));
    }
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn probe_failures_preserve_final_status_and_deadline() {
        for (t, expected) in [
            (
                Transcript {
                    no_spawn: true,
                    ..Transcript::default()
                },
                "no observer",
            ),
            (
                Transcript {
                    reads: [Err(io::Error::other("bad read"))].into(),
                    ..Transcript::default()
                },
                "bad read",
            ),
            (
                Transcript {
                    status: 1 << 8,
                    ..Transcript::default()
                },
                "process probe failed",
            ),
            (
                Transcript {
                    running: 1000,
                    ..Transcript::default()
                },
                "process probe deadline",
            ),
            (
                Transcript {
                    poll_error: true,
                    ..Transcript::default()
                },
                "unavailable watch",
            ),
            (
                Transcript {
                    status: 1 << 8,
                    reap_error: true,
                    ..Transcript::default()
                },
                "unavailable watch",
            ),
            (
                Transcript {
                    status: 1 << 8,
                    reap_timeout: true,
                    ..Transcript::default()
                },
                "process probe could not be reaped",
            ),
        ] {
            let (_scope, _dir, _r) = setup(t);
            let result = probe(&[]);
            assert!(result.is_err());
            assert_eq!(result.unwrap_err().to_string(), expected);
            assert_eq!(script(|t| t.killed), expected != "no observer");
        }
        let (_scope, _dir, _r) = setup(Transcript {
            reads: [Ok(vec![0xff])].into(),
            ..Transcript::default()
        });
        assert!(probe(&[]).unwrap_err().is::<std::string::FromUtf8Error>());
        assert!(script(|t| t.killed));
    }

    #[test]
    fn completed_journal_preserves_both_members() {
        let (_scope, dir, mut r) = setup(Transcript::default());
        let file = dir.path().join("members");
        let mut lines = Vec::new();
        for item in [row(ROOT, 1, ROOT), row(ROOT + 1, ROOT, ROOT)] {
            serde_json::to_writer(&mut lines, &item).unwrap();
            lines.push(b'\n');
        }
        fs::write(&file, lines).unwrap();
        r.journal = Some(file);
        let mut owned = Rows::new();
        assert!(journal(&r, &mut owned, true).is_ok());
        assert_eq!(owned.keys().copied().collect::<Vec<_>>(), [ROOT, ROOT + 1]);
        assert_eq!(owned[&(ROOT + 1)].parent, ROOT);
    }

    #[test]
    fn drain_yields_at_sixteen_reads_and_resumes_without_loss() {
        let (_scope, _dir, r) = setup(Transcript {
            stream: (0..17).map(|n| Ok(vec![n])).collect(),
            ..Transcript::default()
        });
        let (pipe, writer) = io::pipe().unwrap();
        drop(writer);
        let mut stream = Stream {
            pipe,
            file: new_file(&r.stdout).unwrap(),
            count: 0,
            eof: false,
        };
        for (size, done) in [(16u8, false), (17, true)] {
            assert!(stream.drain(17, false).is_ok());
            assert_eq!((stream.count, stream.eof), (size as u64, done));
            assert_eq!(fs::read(&r.stdout).unwrap(), (0..size).collect::<Vec<_>>());
        }
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn probe_checks_exit_between_full_turns_including_the_eof_read() {
        let (_scope, _dir, _r) = setup(Transcript {
            reads: (0..31).map(|_| Ok(vec![b'p'])).collect(),
            ..Transcript::default()
        });
        assert_eq!(probe(&[]).ok(), Some("p".repeat(31)));
        assert_eq!(script(|t| (t.polls, t.sleeps)), (2, 1));
    }

    #[test]
    fn delayed_stderr_is_drained_after_stdout_closes() {
        let (_scope, _dir, r) = setup(Transcript {
            stream: [
                Ok(vec![]),
                Err(io::ErrorKind::WouldBlock.into()),
                Ok(vec![]),
                Ok(b"tail".to_vec()),
            ]
            .into(),
            ..Transcript::default()
        });
        let result = run(&r);
        assert!(result.is_ok());
        let report = result.unwrap();
        assert!(report.success());
        assert_eq!((report.stdout_bytes, report.stderr_bytes), (0, 4));
        assert_eq!(fs::read(&r.stderr).unwrap(), b"tail");
    }
}

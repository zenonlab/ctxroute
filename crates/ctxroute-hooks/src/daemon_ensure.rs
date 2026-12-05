//! Port of `src/hooks/daemon-ensure.js` (SessionStart and every prompt): asks the OS supervisor
//! to start the daemon, and tells the USER, once, only when three facts hold.
//! WARNING: THE START IS ASKED OF THE OS SUPERVISOR, NEVER DONE BY A HOOK: a hook spawning the
//! daemon would leave an orphan the harness can kill, with nobody to restart it.
//! WARNING: the notice needs the request FAILED, the task DISABLED (the scheduler's XML), and the
//! KERNEL REFUSING a connection; a disabled task under a live daemon is routine and stays silent.
//! Never infer "dead" from anything but the kernel's answer.
//! WARNING: it never reads stdin and never prints plain text (on both events plain stdout becomes
//! context): its one output is a `{systemMessage}` line. Fail-open, exit 0 always.
//! WARNING: the runner and the probe are INJECTED, so a test drives `ensure` with scripted
//! answers and never touches the real scheduled task.

use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use ctxroute_daemon_model::lifecycle::{ensure_command, ensure_notice, supervisor_query, supervisor_verdict};
use ctxroute_journal::Writer;
use ctxroute_jsvalue::{JsValue, object, quote};
use ctxroute_paths::runtime::{Host, http_endpoint};

/// Node's `PROBE_BOUND_MS`: above the measured 2,042 ms the Windows adapter takes to refuse.
pub const PROBE_BOUND_MS: u64 = 5000;
/// `spawnSync`'s `timeout` for both scheduler commands.
pub const RUN_BOUND_MS: u32 = 5000;

/// What a finished command answered: its exit status (None when killed or never started) and,
/// when captured, its stdout.
pub struct Answer {
    pub status: Option<i64>,
    pub stdout: Option<String>,
}

/// The command runner: `(file, args, capture stdout)`; `Err` where `spawnSync` would throw.
pub type Run<'a> = dyn FnMut(&str, &[String], bool) -> Result<Answer, ()> + 'a;
/// The kernel probe: `Some(true)` refused, `Some(false)` accepted, `None` undecided; `Err` where
/// Node's probe throws.
pub type Probe<'a> = dyn FnMut() -> Result<Option<bool>, ()> + 'a;

/// `{ asked, notice }`.
#[derive(Debug, PartialEq)]
pub struct Ensured {
    pub asked: Option<(&'static str, Vec<String>)>,
    pub notice: Option<String>,
}

/// `ensure(platform, run, refused)`.
pub fn ensure(platform: &str, run: &mut Run, refused: &mut Probe) -> Ensured {
    let Some(ask) = ensure_command(platform) else { return Ensured { asked: None, notice: None } };
    let status = run(ask.0, &ask.1, false).ok().and_then(|a| a.status);
    if status == Some(0) {
        return Ensured { asked: Some(ask), notice: None };
    }
    let task_xml = supervisor_query(platform).and_then(|q| run(q.0, &q.1, true).ok()).filter(|a| a.status == Some(0)).and_then(|a| a.stdout);
    let supervisor = supervisor_verdict(platform, task_xml.as_deref());
    if supervisor.verdict != "disarmed" {
        return Ensured { asked: Some(ask), notice: None };
    }
    let daemon_refused = refused().ok().flatten() == Some(true);
    // A status that never came (killed, not started) is a failed request, like Node's null.
    let notice = ensure_notice(status.unwrap_or(-1), &supervisor, daemon_refused);
    Ensured { asked: Some(ask), notice }
}

/// `kernelRefuses(endpoint)`: a TCP connect bounded by `PROBE_BOUND_MS`; refused by the kernel
/// on every address => `Some(true)`, accepted => `Some(false)`, anything else => `None`.
pub fn kernel_refuses(host: &str, port: u16) -> Option<bool> {
    let addresses: Vec<_> = (host, port).to_socket_addrs().ok()?.collect();
    let mut all_refused = !addresses.is_empty();
    for a in addresses {
        match TcpStream::connect_timeout(&a, Duration::from_millis(PROBE_BOUND_MS)) {
            Ok(_) => return Some(false),
            Err(e) => all_refused &= e.kind() == std::io::ErrorKind::ConnectionRefused,
        }
    }
    all_refused.then_some(true)
}

/// `spawnSync(file, args, { windowsHide, timeout })`: the kernel bounds the wait; past it the
/// child is killed and the status is None, as Node's is null.
#[cfg(windows)]
fn run_system(file: &str, args: &[String], capture: bool) -> Result<Answer, ()> {
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = if capture { Stdio::piped() } else { Stdio::null() };
    let Ok(mut child) = Command::new(file).args(args).stdin(Stdio::null()).stdout(out).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW).spawn() else {
        return Ok(Answer { status: None, stdout: None });
    };
    let reader = child.stdout.take().map(|mut s| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = s.read_to_end(&mut bytes);
            String::from_utf8_lossy(&bytes).into_owned()
        })
    });
    let exited = ctxroute_sys::wait_child(&child, RUN_BOUND_MS);
    if !exited {
        let _ = child.kill();
    }
    let status = child.wait().ok().filter(|_| exited).and_then(|s| s.code()).map(i64::from);
    let stdout = reader.and_then(|r| r.join().ok());
    Ok(Answer { status, stdout })
}

/// Only Windows asks a supervisor (`ensure_command` answers None elsewhere), so nothing runs.
#[cfg(not(windows))]
fn run_system(_file: &str, _args: &[String], _capture: bool) -> Result<Answer, ()> {
    Err(())
}

/// The shell: ask, and print the notice when there is one.
pub fn daemon_ensure(h: &Host, _writer: &Writer, _data: &JsValue) -> Option<String> {
    let mut run = run_system;
    let mut probe = || {
        let e = http_endpoint(h).map_err(|_| ())?;
        let port = u16::try_from(e.port as i64).map_err(|_| ())?;
        Ok(kernel_refuses(&e.host.to_utf8_lossy(), port))
    };
    let platform = h.platform.to_utf8_lossy();
    let done = ensure(&platform, &mut run, &mut probe);
    done.notice.map(|n| quote(&object(vec![("systemMessage", JsValue::from(n.as_str()))])))
}

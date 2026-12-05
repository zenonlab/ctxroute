//! The cross-process lock over `state/` (port of `src/lock.js`): a lock is a DIRECTORY created
//! atomically (`mkdir` fails with "already exists" when taken), holding a `holder` file with the
//! holder's pid. Same directories, same file, same timeouts as Node, so both can contend.
//! WARNING: FAIL-OPEN. On timeout the caller gets `None` and goes on without the lock; a hook is
//! never blocked by contention. The parent chain is created first (a fresh checkout has no
//! `state/`, the bug of 2026-07-15).
//! Death of a holder is ASKED OF THE KERNEL, never inferred (decision D29): the recorded pid goes
//! to `ctxroute_sys::pid_is_dead`, libuv's `uv_kill(pid, 0)` verdicts, so a dead holder is freed
//! at once and a pid that exists is NEVER forced, whatever the clock says (a forced lock lets a
//! second writer in beside a descheduled one: the lost update `StateStaleForcing` exhibits).
//! The two-syscall window (directory made, pid not yet written) keeps the ONE clock,
//! `UNIDENTIFIED_HOLDER_MS`, exactly as Node does. A holder that cannot record itself RELEASES,
//! so "no record" keeps meaning "died in the window". Declared residuals, the same as Node's: pid
//! reuse, and a check-then-remove by path racing a release and a new acquisition.
#![forbid(unsafe_code)]

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use ctxroute_jsops::to_number;
use ctxroute_jsvalue::JsValue;

pub const RETRY_DELAY_MS: u64 = 10;
pub const DEFAULT_TIMEOUT_MS: u64 = 2000;
pub const UNIDENTIFIED_HOLDER_MS: u64 = 5000;
pub const HOLDER_FILE: &str = "holder";
/// Reserved for tests, like Node's: concurrency tests raise it to prove atomicity under load.
pub const TIMEOUT_ENV: &str = "CTXROUTE_LOCK_TIMEOUT_MS";

/// `Number(env) || 2000`: unset, empty, zero or not a number all mean the default.
pub fn default_timeout_ms() -> u64 {
    std::env::var(TIMEOUT_ENV).ok().map(|v| to_number(&JsValue::from(v.as_str()))).filter(|n| n.is_finite() && *n > 0.0).map_or(DEFAULT_TIMEOUT_MS, |n| n as u64)
}

pub struct Options {
    pub timeout_ms: u64,
    /// The two-syscall window's clock; only tests shorten it.
    pub unidentified_ms: u64,
}

impl Default for Options {
    fn default() -> Options {
        Options { timeout_ms: default_timeout_ms(), unidentified_ms: UNIDENTIFIED_HOLDER_MS }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Holder {
    /// The kernel says no process carries the recorded pid.
    Dead,
    /// A holder is recorded and nothing proves it gone: never forced.
    Alive,
    /// No valid pid: the holder may have died between `mkdir` and the pid write.
    Unidentified,
}

/// `holderStatus` of `src/lock.js`, verdict for verdict.
fn holder_status(lock_dir: &Path) -> Holder {
    let text = match fs::read(lock_dir.join(HOLDER_FILE)) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) if e.kind() == ErrorKind::NotFound => return Holder::Unidentified,
        Err(_) => return Holder::Alive,
    };
    let n = to_number(&JsValue::from(text.trim()));
    if !n.is_finite() || n.fract() != 0.0 || n <= 0.0 {
        return Holder::Unidentified;
    }
    match u32::try_from(n as u64) {
        Ok(pid) if ctxroute_sys::pid_is_dead(pid) => Holder::Dead,
        _ => Holder::Alive,
    }
}

fn force_release(lock_dir: &Path) {
    let _ = fs::remove_dir_all(lock_dir);
}

fn transient(kind: ErrorKind) -> bool {
    matches!(kind, ErrorKind::PermissionDenied | ErrorKind::NotFound | ErrorKind::ResourceBusy | ErrorKind::DirectoryNotEmpty)
}

fn older_than(lock_dir: &Path, ms: u64) -> bool {
    fs::metadata(lock_dir).and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|age| age > Duration::from_millis(ms))
}

/// Runs `f` under the lock at `lock_dir`, or returns `None` (fail-open) when the lock could not
/// be taken before the deadline or the disk refuses it.
pub fn with_lock<T>(lock_dir: &Path, f: impl FnOnce() -> T, opts: &Options) -> Option<T> {
    if let Some(parent) = lock_dir.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let deadline = Instant::now() + Duration::from_millis(opts.timeout_ms);
    let mut acquired = false;
    while Instant::now() < deadline {
        match fs::create_dir(lock_dir) {
            Ok(()) => {
                if fs::write(lock_dir.join(HOLDER_FILE), std::process::id().to_string()).is_ok() {
                    acquired = true;
                } else {
                    force_release(lock_dir);
                }
                break;
            }
            Err(e) if transient(e.kind()) => std::thread::sleep(Duration::from_millis(RETRY_DELAY_MS)),
            Err(e) if e.kind() != ErrorKind::AlreadyExists => break,
            Err(_) => match holder_status(lock_dir) {
                Holder::Dead => force_release(lock_dir),
                Holder::Unidentified if older_than(lock_dir, opts.unidentified_ms) => force_release(lock_dir),
                _ => std::thread::sleep(Duration::from_millis(RETRY_DELAY_MS)),
            },
        }
    }
    if !acquired {
        return None;
    }
    // Released on every exit of `f`, a panic included (Node's `finally`).
    struct Release<'p>(&'p Path);
    impl Drop for Release<'_> {
        fn drop(&mut self) {
            force_release(self.0);
        }
    }
    let _release = Release(lock_dir);
    Some(f())
}

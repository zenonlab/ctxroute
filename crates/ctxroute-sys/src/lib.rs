//! The ONLY crate allowed to hold `unsafe` and `extern` (gate G7). Every OS fact the port needs is
//! asked here, behind a safe function, with one module per OS. Declarations are written by hand
//! from the official headers (zero external crate, decision D1); each one is proven by running it.
//! WARNING: an OS never executed is `unknown`, never assumed: the CI (G13) runs this crate's
//! tests on Windows, Linux and macOS.

pub mod alloc;
pub mod dir;
pub mod ifaddr;
pub mod watch;

#[cfg(unix)]
mod net_unix;
#[cfg(windows)]
mod net_windows;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

/// The daemon's listening ends and its stop signals (Node's `server.listen` with a backlog, the
/// rendezvous, `process.on('SIGTERM'|'SIGINT')`).
pub mod net {
    #[cfg(unix)]
    pub use crate::net_unix::{inherited_tcp, on_signals, os_version, tcp_listen};
    #[cfg(windows)]
    pub use crate::net_windows::{PipeServer, on_signals, os_version, tcp_listen};
}

/// `process.kill(pid, 0)` failing with ESRCH, the lock's ONLY proof that a holder is dead.
/// Same verdicts as Node (libuv): a process we may not touch (EPERM) is NOT dead.
pub fn pid_is_dead(pid: u32) -> bool {
    #[cfg(windows)]
    return windows::pid_is_dead(pid);
    #[cfg(unix)]
    return unix::pid_is_dead(pid);
}

/// Peak memory of THIS process, in bytes: (peak committed private memory, peak working set).
/// None where the OS fact is not wired yet (said, never guessed).
pub fn own_peak_memory() -> Option<(u64, u64)> {
    #[cfg(windows)]
    return windows::own_peak_memory();
    #[cfg(target_os = "linux")]
    return unix::linux_peak_memory();
    #[cfg(all(unix, not(target_os = "linux")))]
    return None;
}

/// What a process cost: its peak resident memory (working set), its peak committed private
/// memory, and the CPU time it used (kernel + user), in bytes and milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    pub peak_working_set: u64,
    /// The resident memory at the moment of the reading.
    pub working_set: u64,
    pub peak_private: u64,
    pub cpu_ms: u64,
}

/// The `Usage` of a LIVE child (read it before the child exits). None where the OS fact is not
/// wired (macOS today: said, never guessed).
pub fn child_usage(child: &std::process::Child) -> Option<Usage> {
    #[cfg(windows)]
    return windows::child_usage(child);
    #[cfg(target_os = "linux")]
    return unix::linux_child_usage(child.id());
    #[cfg(all(unix, not(target_os = "linux")))]
    return {
        let _ = child;
        None
    };
}

/// A client end of a Windows named pipe (`\\.\pipe\...`), opened as libuv opens it (a busy pipe
/// is waited for through the kernel, never a timer of ours).
#[cfg(windows)]
pub fn connect_pipe(name: &str) -> std::io::Result<std::fs::File> {
    windows::connect_pipe(name)
}
/// Waits for a child to exit, bounded, through the kernel (Windows: the process handle).
#[cfg(windows)]
pub fn wait_child(child: &std::process::Child, ms: u32) -> bool {
    windows::wait_child(child, ms)
}

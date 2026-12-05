//! Linux and macOS: the daemon's listening ends, libc declared by hand (sys/socket.h,
//! signal.h, unistd.h). Node (libuv) takes the same facts: the TCP backlog, a Unix socket
//! (abstract on Linux), SIGTERM and SIGINT.

use std::io;
use std::net::{SocketAddr, TcpListener};
use std::os::fd::{AsRawFd, FromRawFd};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, Ordering};

const SIGINT: i32 = 2;
const SIGTERM: i32 = 15;

unsafe extern "C" {
    fn listen(fd: i32, backlog: i32) -> i32;
    fn signal(sig: i32, handler: usize) -> usize;
    fn pipe(fds: *mut i32) -> i32;
    // WARNING: the C runtime's own signatures (`void *`), as std declares them: rustc flags any other
    // pointer type (measured on macOS 2026-11-27), and watch.rs declares `read` the same way.
    fn write(fd: i32, buf: *const std::ffi::c_void, n: usize) -> isize;
    fn read(fd: i32, buf: *mut std::ffi::c_void, n: usize) -> isize;
}

/// `server.listen(port, host, backlog)`: std binds (SO_REUSEADDR, as libuv) and listens with
/// 128; Linux and macOS take a second `listen` as the new backlog.
pub fn tcp_listen(addr: &SocketAddr, backlog: i32) -> io::Result<TcpListener> {
    let l = TcpListener::bind(addr)?;
    // SAFETY: the descriptor is the listener's own, alive for the call.
    if unsafe { listen(l.as_raw_fd(), backlog) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(l)
}

/// A listening socket the supervisor handed this process (`LISTEN_FDS`, from fd 3).
pub fn inherited_tcp(fd: i32) -> TcpListener {
    // SAFETY: the supervisor's contract: `fd` is a listening socket that this process owns.
    unsafe { TcpListener::from_raw_fd(fd) }
}

unsafe extern "C" {
    fn uname(buf: *mut u8) -> i32;
}

/// Node's `os.version()` (libuv `uv_os_uname`): the kernel's `version` field of uname(2).
/// struct utsname: Linux six fields of 65 bytes, macOS five of 256; `version` is the fourth.
pub fn os_version() -> String {
    let field = if cfg!(target_os = "linux") { 65 } else { 256 };
    let mut buf = vec![0u8; field * 6];
    // SAFETY: the buffer is larger than struct utsname on both kernels.
    if unsafe { uname(buf.as_mut_ptr()) } != 0 {
        return String::new();
    }
    let version = &buf[field * 3..field * 4];
    let end = version.iter().position(|b| *b == 0).unwrap_or(version.len());
    String::from_utf8_lossy(&version[..end]).into_owned()
}

static WAKE_FD: AtomicI32 = AtomicI32::new(-1);
static ON_SIGNAL: OnceLock<Box<dyn Fn(&'static str) + Send + Sync>> = OnceLock::new();

extern "C" fn handler(sig: i32) {
    let fd = WAKE_FD.load(Ordering::Relaxed);
    let byte = sig as u8;
    // SAFETY: write(2) is async-signal-safe; one byte to our own pipe.
    unsafe { write(fd, (&raw const byte).cast(), 1) };
}

/// Calls `f` with Node's signal name on SIGTERM and SIGINT, from a thread of ours (the handler
/// itself only writes one byte to a pipe: nothing else is safe inside a signal handler).
pub fn on_signals(f: Box<dyn Fn(&'static str) + Send + Sync>) -> io::Result<()> {
    let _ = ON_SIGNAL.set(f);
    let mut fds = [0i32; 2];
    // SAFETY: `fds` holds the two descriptors pipe(2) writes.
    if unsafe { pipe(fds.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    WAKE_FD.store(fds[1], Ordering::Relaxed);
    let reader = fds[0];
    std::thread::spawn(move || {
        let mut byte = 0u8;
        // SAFETY: a blocking one-byte read of our own pipe.
        while unsafe { read(reader, (&raw mut byte).cast(), 1) } == 1 {
            let name = if i32::from(byte) == SIGTERM { "SIGTERM" } else { "SIGINT" };
            if let Some(f) = ON_SIGNAL.get() {
                f(name);
            }
        }
    });
    for sig in [SIGTERM, SIGINT] {
        // SAFETY: installs a handler that lives for the whole process.
        unsafe { signal(sig, handler as *const () as usize) };
    }
    Ok(())
}

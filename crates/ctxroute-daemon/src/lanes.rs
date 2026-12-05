//! The daemon's listening ends: the TCP port lane(s) and the kernel rendezvous (port of
//! `listenOn`, the extra endpoints and the `bind(createServer(...), endpoint())` of
//! `src/hooks/http-server.js`). Each accepted connection gets its own thread; the engine is the
//! only owner of the memory, so connections never share anything but the lane's counters.
//! WARNING: a quiet kept-alive TCP connection is closed after Node's keep-alive bound (5 s): the
//! kernel's read timeout ends it, never a timer of ours.

use std::net::{SocketAddr, TcpListener, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use ctxroute_jsvalue::JsValue;

use crate::conn::{Lane, serve};

/// Node's `LISTEN_BACKLOG`.
pub const LISTEN_BACKLOG: i32 = 65535;
/// systemd's first inherited descriptor (`SD_LISTEN_FDS_START`).
pub const SD_LISTEN_FDS_START: i32 = 3;

fn whole(v: Option<String>) -> Option<u64> {
    v.filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).and_then(|s| s.parse().ok())
}

/// `inheritedFdCount(env, pid)`: the sockets the supervisor handed THIS process (0 = none).
pub fn inherited_fd_count(env: &dyn Fn(&str) -> Option<String>, pid: u32) -> u64 {
    match whole(env("LISTEN_PID")) {
        Some(owner) if owner == u64::from(pid) => whole(env("LISTEN_FDS")).filter(|n| *n >= 1).unwrap_or(0),
        _ => 0,
    }
}

/// `server.listen(port, host, LISTEN_BACKLOG)`.
pub fn listen_tcp(host: &str, port: u16) -> std::io::Result<TcpListener> {
    let addr: SocketAddr = (host, port).to_socket_addrs()?.next().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::AddrNotAvailable))?;
    ctxroute_sys::net::tcp_listen(&addr, LISTEN_BACKLOG)
}

/// Accepts for ever on a TCP lane, one thread per connection.
pub fn serve_tcp(listener: TcpListener, lane: Arc<Lane>) {
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(ctxroute_http::server::KEEP_ALIVE_TIMEOUT_S)));
            let local = stream.local_addr().map_or(JsValue::Undefined, |a| JsValue::Number(f64::from(a.port())));
            let remote = stream.peer_addr().map_or(JsValue::Undefined, |a| JsValue::Number(f64::from(a.port())));
            let lane = lane.clone();
            std::thread::spawn(move || serve(&lane, stream, (local, remote)));
        }
    });
}

/// The rendezvous listener of this kernel.
#[cfg(windows)]
pub type Rendezvous = ctxroute_sys::net::PipeServer;
#[cfg(unix)]
pub type Rendezvous = std::os::unix::net::UnixListener;

/// Takes the rendezvous at its kernel address (a pipe name, a socket file, or a Linux abstract
/// name when it starts with NUL).
pub fn listen_rendezvous(kernel_address: &str) -> std::io::Result<Rendezvous> {
    #[cfg(windows)]
    return ctxroute_sys::net::PipeServer::bind(kernel_address);
    #[cfg(target_os = "linux")]
    if let Some(name) = kernel_address.strip_prefix('\0') {
        use std::os::linux::net::SocketAddrExt;
        let addr = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())?;
        return std::os::unix::net::UnixListener::bind_addr(&addr);
    }
    #[cfg(unix)]
    return std::os::unix::net::UnixListener::bind(kernel_address);
}

/// Accepts for ever on the rendezvous, one thread per connection.
pub fn serve_rendezvous(listener: Rendezvous, lane: Arc<Lane>) {
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            let mut listener = listener;
            while let Ok(file) = listener.accept() {
                let lane = lane.clone();
                std::thread::spawn(move || serve(&lane, file, (JsValue::Undefined, JsValue::Undefined)));
            }
        }
        #[cfg(unix)]
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let lane = lane.clone();
            std::thread::spawn(move || serve(&lane, stream, (JsValue::Undefined, JsValue::Undefined)));
        }
    });
}

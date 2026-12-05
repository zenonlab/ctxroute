//! Windows: the daemon's listening ends, declared by hand from winsock2.h, namedpipeapi.h and
//! consoleapi.h. Node (libuv) takes the same three facts: a TCP socket listening with the
//! daemon's backlog, a named pipe whose FIRST instance is exclusive, the console's Ctrl+C.

use std::ffi::c_void;
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::os::windows::io::{FromRawHandle, FromRawSocket, RawHandle};
use std::sync::OnceLock;

type Socket = usize;
type Handle = *mut c_void;

const INVALID_SOCKET: Socket = !0;
const AF_INET: u16 = 2;
const AF_INET6: u16 = 23;
const SOCK_STREAM: i32 = 1;
const IPPROTO_TCP: i32 = 6;
const WSA_FLAG_OVERLAPPED: u32 = 0x01;
const WSA_FLAG_NO_HANDLE_INHERIT: u32 = 0x80;
const PIPE_ACCESS_DUPLEX: u32 = 0x3;
const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x8;
const PIPE_UNLIMITED_INSTANCES: u32 = 255;
const PIPE_BUFFER: u32 = 64 * 1024;
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_PIPE_CONNECTED: i32 = 535;
const WSAEADDRINUSE: i32 = 10048;

#[repr(C)]
struct WsaData {
    version: u16,
    high_version: u16,
    // The rest of WSADATA (descriptions, limits, vendor pointer); never read.
    rest: [u8; 400],
}

#[link(name = "ws2_32")]
unsafe extern "system" {
    fn WSAStartup(version: u16, data: *mut WsaData) -> i32;
    fn WSASocketW(af: i32, kind: i32, protocol: i32, info: *mut c_void, group: u32, flags: u32) -> Socket;
    fn bind(s: Socket, name: *const u8, len: i32) -> i32;
    fn listen(s: Socket, backlog: i32) -> i32;
    fn closesocket(s: Socket) -> i32;
    fn WSAGetLastError() -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(name: *const u16, open: u32, mode: u32, instances: u32, out: u32, inp: u32, timeout: u32, security: *mut c_void) -> Handle;
    fn ConnectNamedPipe(pipe: Handle, overlapped: *mut c_void) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn GetLastError() -> u32;
    fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
}

fn wsa_error() -> io::Error {
    // SAFETY: reads the calling thread's last winsock error.
    io::Error::from_raw_os_error(unsafe { WSAGetLastError() })
}

/// The socket address as winsock's `sockaddr_in` / `sockaddr_in6` bytes.
fn sockaddr(addr: &SocketAddr) -> Vec<u8> {
    let mut out = Vec::new();
    match addr {
        SocketAddr::V4(a) => {
            out.extend_from_slice(&AF_INET.to_le_bytes());
            out.extend_from_slice(&a.port().to_be_bytes());
            out.extend_from_slice(&a.ip().octets());
            out.extend_from_slice(&[0; 8]);
        }
        SocketAddr::V6(a) => {
            out.extend_from_slice(&AF_INET6.to_le_bytes());
            out.extend_from_slice(&a.port().to_be_bytes());
            out.extend_from_slice(&a.flowinfo().to_be_bytes());
            out.extend_from_slice(&a.ip().octets());
            out.extend_from_slice(&a.scope_id().to_le_bytes());
        }
    }
    out
}

/// `server.listen(port, host, backlog)`: a TCP socket bound to `addr`, listening with `backlog`
/// (std's own `bind` listens with 128 and Windows ignores a second `listen` on a live socket).
pub fn tcp_listen(addr: &SocketAddr, backlog: i32) -> io::Result<TcpListener> {
    let mut data = WsaData { version: 0, high_version: 0, rest: [0; 400] };
    // SAFETY: WSAStartup is reference-counted; the struct is larger than WSADATA on both widths.
    let rc = unsafe { WSAStartup(0x0202, &mut data) };
    if rc != 0 {
        return Err(io::Error::from_raw_os_error(rc));
    }
    let af = if addr.is_ipv4() { i32::from(AF_INET) } else { i32::from(AF_INET6) };
    // SAFETY: plain socket creation; no pointer is passed.
    let s = unsafe { WSASocketW(af, SOCK_STREAM, IPPROTO_TCP, std::ptr::null_mut(), 0, WSA_FLAG_OVERLAPPED | WSA_FLAG_NO_HANDLE_INHERIT) };
    if s == INVALID_SOCKET {
        return Err(wsa_error());
    }
    let name = sockaddr(addr);
    // SAFETY: `name` is a sockaddr of exactly its length, alive for the call.
    // WARNING: a plain backlog above 200 is CAPPED at 200 by Windows (measured on this fleet:
    // depth = min(backlog, 200), Node gets 232 only through libuv's 32 pre-posted AcceptEx).
    // SOMAXCONN_HINT(N) = -N is the documented way to ask for N, "adjusted to be within the range
    // (200, 65535)" (winsock2 `listen`, Microsoft Learn), honoured end to end (measured): the
    // queue is never shallower than Node's. Decision D52.
    let hinted = if backlog > 200 { -backlog } else { backlog };
    if unsafe { bind(s, name.as_ptr(), name.len() as i32) } != 0 || unsafe { listen(s, hinted) } != 0 {
        let e = wsa_error();
        // SAFETY: the socket is ours and not yet handed to std.
        unsafe { closesocket(s) };
        return Err(if e.raw_os_error() == Some(WSAEADDRINUSE) { io::Error::new(io::ErrorKind::AddrInUse, e) } else { e });
    }
    // SAFETY: `s` is a valid listening socket that nothing else owns.
    Ok(unsafe { TcpListener::from_raw_socket(s as u64) })
}

/// A named pipe server, libuv's way: the FIRST instance is created exclusive, so a second daemon
/// on the same name is refused (EADDRINUSE) instead of silently sharing it.
pub struct PipeServer {
    wide: Vec<u16>,
    next: Option<Handle>,
}

// SAFETY: the pending instance handle is only ever used by the thread that owns the server.
unsafe impl Send for PipeServer {}

fn create_instance(wide: &[u16], first: bool) -> io::Result<Handle> {
    let open = PIPE_ACCESS_DUPLEX | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
    // SAFETY: `wide` is NUL-terminated UTF-16 and outlives the call.
    let h = unsafe { CreateNamedPipeW(wide.as_ptr(), open, PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES, PIPE_BUFFER, PIPE_BUFFER, 0, std::ptr::null_mut()) };
    if h as isize == -1 {
        let e = io::Error::last_os_error();
        return Err(if first && e.raw_os_error() == Some(ERROR_ACCESS_DENIED) { io::Error::new(io::ErrorKind::AddrInUse, e) } else { e });
    }
    Ok(h)
}

impl PipeServer {
    pub fn bind(name: &str) -> io::Result<PipeServer> {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let first = create_instance(&wide, true)?;
        Ok(PipeServer { wide, next: Some(first) })
    }

    /// Blocks until a client connects; the connected instance as a file. The next instance is
    /// created before returning, so a client never meets a name with no instance.
    pub fn accept(&mut self) -> io::Result<std::fs::File> {
        let h = match self.next.take() {
            Some(h) => h,
            None => create_instance(&self.wide, false)?,
        };
        // SAFETY: `h` is a pipe instance we created; a null overlapped means a blocking wait.
        let ok = unsafe { ConnectNamedPipe(h, std::ptr::null_mut()) } != 0;
        if !ok && io::Error::last_os_error().raw_os_error() != Some(ERROR_PIPE_CONNECTED) {
            let e = io::Error::last_os_error();
            // SAFETY: the instance is ours and failed to connect.
            unsafe { CloseHandle(h) };
            return Err(e);
        }
        self.next = create_instance(&self.wide, false).ok();
        // SAFETY: `h` is a connected pipe instance owned by nobody else from here on.
        Ok(unsafe { std::fs::File::from_raw_handle(h as RawHandle) })
    }
}

impl Drop for PipeServer {
    fn drop(&mut self) {
        if let Some(h) = self.next.take() {
            // SAFETY: the pending instance is ours.
            unsafe { CloseHandle(h) };
        }
    }
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(key: isize, sub_key: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut u16, size: *mut u32) -> i32;
}

const HKEY_LOCAL_MACHINE: isize = 0x8000_0002u32 as i32 as isize;
const RRF_RT_REG_SZ: u32 = 0x2;

fn registry_text(value: &str) -> Option<String> {
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (key, name) = (wide("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), wide(value));
    let mut buf = [0u16; 256];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: NUL-terminated names; the buffer and its byte size are passed together.
    let rc = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr(), &mut size) };
    if rc != 0 {
        return None;
    }
    let len = (size as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// Node's `os.version()` (libuv `uv_os_uname`): the registry's product name, with "Windows 10"
/// read as "Windows 11" from build 22000 on (the registry was never updated, libuv says so).
pub fn os_version() -> String {
    let Some(name) = registry_text("ProductName") else { return String::new() };
    let build: u32 = registry_text("CurrentBuildNumber").and_then(|b| b.trim().parse().ok()).unwrap_or(0);
    match name.strip_prefix("Windows 10") {
        Some(rest) if build >= 22000 => format!("Windows 11{rest}"),
        _ => name,
    }
}

static ON_SIGNAL: OnceLock<Box<dyn Fn(&'static str) + Send + Sync>> = OnceLock::new();

unsafe extern "system" fn console_handler(event: u32) -> i32 {
    // WARNING: only Ctrl+C (SIGINT): the daemon listens to SIGTERM and SIGINT, as Node does, and
    // Windows delivers only the second. Ctrl+Break and closing the console keep their default
    // action (0 = not handled), exactly as Node's unhandled SIGBREAK and SIGHUP.
    let name = match event {
        0 => "SIGINT",
        _ => return 0,
    };
    if let Some(f) = ON_SIGNAL.get() {
        f(name);
    }
    1
}

/// Calls `f` with Node's signal name on Ctrl+C (`SIGINT`); the only one the daemon listens to
/// that Windows delivers (`SIGTERM` never arrives on Windows, as in Node).
pub fn on_signals(f: Box<dyn Fn(&'static str) + Send + Sync>) -> io::Result<()> {
    let _ = ON_SIGNAL.set(f);
    // SAFETY: the handler is a plain function that lives for the whole process.
    if unsafe { SetConsoleCtrlHandler(Some(console_handler), 1) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let _ = GetLastError;
    Ok(())
}

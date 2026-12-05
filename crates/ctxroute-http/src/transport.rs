//! The client end of a kernel rendezvous, as Node's `http.request({ socketPath })` opens it.
//! WARNING: the address is the KERNEL form (`ctxroute_endpoint::kernel_address`): a leading NUL
//! is a Linux abstract name, anything else a pipe name (Windows) or a socket file (POSIX).

use std::io::{self, Read, Write};

/// A connected stream, read and written by the HTTP client.
pub trait Stream: Read + Write {}

impl<T: Read + Write> Stream for T {}

/// Connects to `address`; the error is the kernel's own (ENOENT, ECONNREFUSED, ...).
pub fn connect(address: &str) -> io::Result<Box<dyn Stream>> {
    #[cfg(windows)]
    return Ok(Box::new(ctxroute_sys::connect_pipe(address)?));
    #[cfg(unix)]
    return unix(address);
}

#[cfg(target_os = "linux")]
fn unix(address: &str) -> io::Result<Box<dyn Stream>> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixStream};
    match address.strip_prefix('\u{0}') {
        Some(name) => Ok(Box::new(UnixStream::connect_addr(&SocketAddr::from_abstract_name(name.as_bytes())?)?)),
        None => Ok(Box::new(UnixStream::connect(address)?)),
    }
}

#[cfg(all(unix, not(target_os = "linux")))]
fn unix(address: &str) -> io::Result<Box<dyn Stream>> {
    Ok(Box::new(std::os::unix::net::UnixStream::connect(address)?))
}

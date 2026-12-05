//! Taking the rendezvous address on a kernel that leaves traces (port of `src/kernel-bind.js`).
//! macOS leaves a real socket FILE behind a killed daemon, and the next one meets `EADDRINUSE`
//! for ever on a machine where nothing listens. WARNING: the dead entry is NEVER removed on a
//! guess ("the file exists so it is stale" would delete a LIVING daemon's socket and leave every
//! client knocking on an address nobody owns). The KERNEL answers: a connect that succeeds means
//! an owner is alive and the refusal stands; a refused connect means the entry is dead, so it is
//! unlinked and the bind retried once. Any other failure is returned as-is.
//! The probe, the unlink and the listen are injected: the decision is only ever TAKEN on macOS,
//! and injection makes it provable on all three kernels.

use std::io;

use crate::{kernel_address, leaves_filesystem_entry};

/// Which branch produced a refusal (Node annotates the kernel's own error with it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rendezvous {
    OwnerAlive,
    /// The re-bind after the cleanup failed; `unlink_code` is what the unlink met (None = it
    /// succeeded, "unknown" when the error carried no code).
    RebindFailed { unlink_code: Option<String> },
}

#[derive(Debug)]
pub struct BindError {
    pub error: io::Error,
    pub rendezvous: Option<Rendezvous>,
}

/// Binds through `listen` (called with the kernel form of `address`), clearing a DEAD entry
/// when this platform leaves one.
pub fn bind<L>(address: &str, platform: &str, listen: &mut dyn FnMut(&str) -> io::Result<L>, probe: &dyn Fn(&str) -> bool, unlink: &dyn Fn(&str) -> io::Result<()>) -> Result<L, BindError> {
    let file_path = kernel_address(address);
    let error = match listen(&file_path) {
        Ok(l) => return Ok(l),
        Err(e) => e,
    };
    if error.kind() != io::ErrorKind::AddrInUse || !leaves_filesystem_entry(platform) {
        return Err(BindError { error, rendezvous: None });
    }
    if probe(&file_path) {
        return Err(BindError { error, rendezvous: Some(Rendezvous::OwnerAlive) });
    }
    let unlink_code = unlink(&file_path).err().map(|e| ctxroute_journal::io_code(&e).unwrap_or_else(|| "unknown".to_string()));
    listen(&file_path).map_err(|again| BindError { error: again, rendezvous: Some(Rendezvous::RebindFailed { unlink_code }) })
}

/// Is anything listening on this address? Asked of the kernel by connecting, never by looking
/// at the file system.
#[cfg(unix)]
pub fn occupied(address: &str) -> bool {
    std::os::unix::net::UnixStream::connect(address).is_ok()
}

/// Is anything listening on this address? A named pipe that opens has an owner.
#[cfg(windows)]
pub fn occupied(address: &str) -> bool {
    std::fs::OpenOptions::new().read(true).write(true).open(address).is_ok()
}

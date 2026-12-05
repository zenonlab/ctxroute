//! WHERE the daemon and its clients meet, on each kernel (port of `src/kernel-endpoint.js`).
//! WARNING: ONE source for the address, or the daemon listens on one door while every client
//! knocks on another, nobody errors, and injection simply stops.
//! - Windows: a NAMED PIPE `\\.\pipe\ctxroute-<print>`, in the kernel's object namespace, removed
//!   by the kernel when its owner exits. The prefix is imposed by the kernel, never chosen.
//! - Linux: an ABSTRACT unix socket, carried as `@ctxroute-<print>` and handed to the kernel with
//!   a leading NUL (`kernel_address`), gone with its last reference: nothing on disk.
//! - macOS and any other POSIX: a real socket FILE, the only kernel of the three that leaves an
//!   entry behind (`leaves_filesystem_entry`); never emulated with a lock file.
//! WARNING: the fingerprint is the DATA served (the resolved state directory), NEVER the folder
//! the code lives in: the daemon runs from a frozen copy while the clients run from the working
//! repository, and hashing the code folder gave one installation two addresses (2026-08-24).
//! Hashed, not raw: a pipe name is bounded and the raw path carries a user name.

#![forbid(unsafe_code)]

pub mod bind;

use ctxroute_jsvalue::JsStr;
use ctxroute_paths::runtime::{self as rt, Host};

/// 12 hex characters: 48 bits, far beyond the handful of clones on one machine.
pub const FINGERPRINT: usize = 12;
/// `sizeof(sockaddr_un.sun_path) - 1` on macOS and the BSDs, in BYTES (Node truncates a longer
/// socket path in silence; measured on the macOS runner 2026-09-23).
pub const MAX_SOCKET_PATH_BYTES: usize = 103;

/// The first 12 hex characters of the sha256 of the resolved directory, separators turned to
/// `/` and lower-cased: one directory is ONE address whatever its spelling.
pub fn fingerprint(h: &Host, directory: &JsStr) -> String {
    let resolved = h.resolve(&[directory]).to_utf8_lossy().replace('\\', "/");
    let normalized = JsStr::from(resolved.as_str()).to_lower_case().to_utf8_lossy();
    let mut hex = ctxroute_sha256::hex(normalized.as_bytes());
    hex.truncate(FINGERPRINT);
    hex
}

/// Node's `os.tmpdir()` for this host's platform, trailing separator removed.
pub fn os_tmpdir(h: &Host) -> JsStr {
    let win = h.platform == JsStr::from("win32");
    let mut p = if win {
        h.var("TEMP").or_else(|| h.var("TMP")).map(|v| v.to_utf8_lossy()).unwrap_or_else(|| {
            let root = h.var("SystemRoot").or_else(|| h.var("windir")).map_or_else(|| "undefined".to_string(), |v| v.to_utf8_lossy());
            format!("{root}\\temp")
        })
    } else {
        ["TMPDIR", "TMP", "TEMP"].iter().find_map(|n| h.var(n)).map_or_else(|| "/tmp".to_string(), |v| v.to_utf8_lossy())
    };
    let sep = if win { '\\' } else { '/' };
    if p.chars().count() > 1 && p.ends_with(sep) && !(win && p.ends_with(":\\")) {
        p.pop();
    }
    JsStr::from(p.as_str())
}

/// The caller's overrides, as Node's `endpoint(options)`.
#[derive(Default)]
pub struct Options {
    pub platform: Option<String>,
    pub state_dir: Option<JsStr>,
    pub tmpdir: Option<JsStr>,
}

/// The rendezvous address for this installation on this kernel. Node never throws here except
/// where `paths.stateDir()` itself refuses; that refusal is returned the same way.
pub fn endpoint(h: &Host, o: &Options) -> Result<String, String> {
    let platform = o.platform.clone().filter(|p| !p.is_empty()).unwrap_or_else(|| h.platform.to_utf8_lossy());
    let served = match o.state_dir.clone().filter(|d| !d.is_empty()) {
        Some(d) => d,
        None => Some(rt::state_dir(h)?).filter(|d| !d.is_empty()).unwrap_or_else(|| os_tmpdir(h)),
    };
    let print = fingerprint(h, &served);
    if platform == "win32" {
        return Ok(format!("\\\\.\\pipe\\ctxroute-{print}"));
    }
    if platform == "linux" {
        return Ok(format!("@ctxroute-{print}"));
    }
    // macOS: the first rung of a fixed ladder that fits sun_path, so the daemon and every client
    // still compute ONE address. NEVER an error: a spawned client calls this on every hook.
    let name = JsStr::from(format!("ctxroute-{print}.sock").as_str());
    let fits = |p: &JsStr| p.to_utf8_lossy().len() <= MAX_SOCKET_PATH_BYTES;
    let in_state = h.join(&[&served, &name]);
    if fits(&in_state) {
        return Ok(in_state.to_utf8_lossy());
    }
    let temp = o.tmpdir.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| os_tmpdir(h));
    let in_temp = h.join(&[&temp, &name]);
    if fits(&in_temp) {
        return Ok(in_temp.to_utf8_lossy());
    }
    Ok(ctxroute_paths::nodepath::posix_join(&[&JsStr::from("/tmp"), &name]).to_utf8_lossy())
}

/// Whether this kernel leaves a filesystem entry behind for the rendezvous.
pub fn leaves_filesystem_entry(platform: &str) -> bool {
    platform != "win32" && platform != "linux"
}

/// The form the kernel reads: `@name` becomes a leading NUL (Linux abstract), anything else is
/// untouched. Called at exactly two places, listen and connect.
pub fn kernel_address(address: &str) -> String {
    match address.strip_prefix('@') {
        Some(rest) => format!("\u{0}{rest}"),
        None => address.to_string(),
    }
}

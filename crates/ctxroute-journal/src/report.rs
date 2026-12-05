//! A `catch` that reports instead of swallowing: `hook_error` (hooks journal) and `daemon_error`
//! (daemon journal), each written ONCE per distinct (journal, event, site, message, code) for the
//! life of the process, so an error repeating on every request costs one line, not a flood.
//! WARNING: the dedup set stops GROWING at 256 keys (beyond, every new error is still written):
//! a bounded memory, never a silenced error.

use ctxroute_jsvalue::{JsValue, object};

use crate::{WriteOpts, Writer};

pub const MAX_DISTINCT: usize = 256;

/// What Node reads from a thrown value: its message, its `code`, and the first stack frame.
/// Rust errors carry no stack, so `at` is the caller's source location when it has one.
#[derive(Clone, Default)]
pub struct ErrorInfo {
    pub error: String,
    pub code: Option<String>,
    pub at: Option<String>,
}

impl ErrorInfo {
    /// An error this code raises itself, where Node throws an `Error`: Node's line carries the
    /// first stack frame, so this one carries the source location of the call (decision D52).
    /// WARNING: keep `at: None` for what Node reports WITHOUT a stack (a thrown plain value).
    #[track_caller]
    pub fn here(error: String) -> ErrorInfo {
        let l = std::panic::Location::caller();
        ErrorInfo { error, code: None, at: Some(format!("{}:{}:{}", l.file(), l.line(), l.column())) }
    }

    /// An OS error as Node reports it: the errno NAME as `code` (Node's `err.code`), the
    /// operation and path in the message. WARNING: the message text is Rust's, not libuv's
    /// (decision D31); the code is the stable, comparable part.
    pub fn from_io(err: &std::io::Error, syscall: &str, path: &str) -> ErrorInfo {
        let code = io_code(err);
        let error = match &code {
            Some(c) => format!("{c}: {err}, {syscall} '{path}'"),
            None => format!("{err}, {syscall} '{path}'"),
        };
        ErrorInfo { error, code, at: None }
    }
}

/// The errno name Node puts in `err.code`, for the kinds a store or journal meets.
pub fn io_code(err: &std::io::Error) -> Option<String> {
    use std::io::ErrorKind as K;
    let name = match err.kind() {
        K::NotFound => "ENOENT",
        // libuv maps Windows' ERROR_ACCESS_DENIED to EPERM; POSIX keeps errno 13 (EACCES) and 1.
        K::PermissionDenied if cfg!(windows) || err.raw_os_error() == Some(1) => "EPERM",
        K::PermissionDenied => "EACCES",
        K::AlreadyExists => "EEXIST",
        K::ResourceBusy => "EBUSY",
        K::DirectoryNotEmpty => "ENOTEMPTY",
        K::IsADirectory => "EISDIR",
        K::NotADirectory => "ENOTDIR",
        K::StorageFull => "ENOSPC",
        K::ReadOnlyFilesystem => "EROFS",
        K::InvalidFilename => "ENAMETOOLONG",
        K::AddrInUse => "EADDRINUSE",
        K::AddrNotAvailable => "EADDRNOTAVAIL",
        K::ConnectionRefused => "ECONNREFUSED",
        K::ConnectionReset => "ECONNRESET",
        K::BrokenPipe => "EPIPE",
        _ => return None,
    };
    Some(name.to_string())
}

fn opt(v: &Option<String>) -> JsValue {
    v.as_deref().map_or(JsValue::Undefined, JsValue::from)
}

/// `[a, b, ...].join('|')`: undefined joins as the empty string.
fn key_part(v: &JsValue) -> String {
    match v {
        JsValue::Undefined | JsValue::Null => String::new(),
        JsValue::String(s) => s.to_utf8_lossy(),
        other => ctxroute_jsvalue::quote(other),
    }
}

impl Writer<'_> {
    pub fn hook_error(&self, hook: &str, err: &ErrorInfo) -> bool {
        let fields = object(vec![("hook", JsValue::from(hook)), ("error", JsValue::from(err.error.as_str())), ("code", opt(&err.code)), ("at", opt(&err.at)), ("pid", JsValue::Number(f64::from(self.pid)))]);
        self.report_once("hooks", "hook-error", &fields)
    }

    pub fn daemon_error(&self, site: &str, err: &ErrorInfo) -> bool {
        let fields = object(vec![("site", JsValue::from(site)), ("error", JsValue::from(err.error.as_str())), ("code", opt(&err.code)), ("at", opt(&err.at)), ("pid", JsValue::Number(f64::from(self.pid)))]);
        self.report_once("daemon", "daemon-error", &fields)
    }

    fn report_once(&self, journal: &str, event: &str, fields: &JsValue) -> bool {
        let key = [journal.to_string(), event.to_string(), key_part(fields.field("hook")), key_part(fields.field("site")), key_part(fields.field("error")), key_part(fields.field("code"))].join("|");
        if let Ok(mut seen) = self.reported.lock() {
            if seen.contains(&key) {
                return false;
            }
            if seen.len() < MAX_DISTINCT {
                seen.insert(key);
            }
        }
        self.write(journal, event, fields, &WriteOpts::default())
    }
}

//! The I/O edge every hook shares (ports of `src/deadline.js`, `src/stdin-json.js` and
//! `src/stdout-exit.js`): the anti-zombie deadline, reading the payload, and leaving only once
//! what was printed has been handed over.
//! WARNING: standalone by contract, as in Node: nothing here knows a harness, a doc or a route.

#![forbid(unsafe_code)]

pub mod deadline;

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};

use ctxroute_jsvalue::{JsStr, JsValue};

/// `readStdinJson`: the whole of stdin decoded as UTF-8 (invalid bytes become U+FFFD, as Node's
/// `setEncoding('utf8')`) and parsed with JSON.parse's grammar; `Err` carries the parse refusal
/// or the read error, and each caller decides its fallback (typically exit 0).
pub fn read_stdin_json() -> Result<JsValue, String> {
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    parse_input(&bytes)
}

/// The decision half of `read_stdin_json`, over bytes already read.
pub fn parse_input(bytes: &[u8]) -> Result<JsValue, String> {
    let text = String::from_utf8_lossy(bytes);
    let text = JsStr::from(text.as_ref());
    // The refusal says what V8 says (D41): the journal line equals Node's.
    ctxroute_jsvalue::parse(&text).map_err(|e| ctxroute_jsvalue::syntax_message(&text).unwrap_or_else(|| format!("{} at position {}", e.reason, e.position)))
}

static LEAVING: AtomicBool = AtomicBool::new(false);

/// `exitAfterFlush(code)`: exits once stdout AND stderr have handed every byte over. At most one
/// exit per process: a later call (another thread) returns at once.
/// Node waits for the write callbacks because a POSIX pipe is asynchronous there (`process.exit`
/// cut stdout at 64 KB on Linux, measured 2026-10-01); Rust's std writes are blocking, so the
/// flush below returns only once the bytes are in the pipe, and the exit loses nothing.
pub fn exit_after_flush(code: i32) {
    if LEAVING.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    std::process::exit(code);
}

/// `printThenExit(text)`: ONE line, then exit 0 once it has left. A second call is ignored.
pub fn print_then_exit(text: &str) {
    if LEAVING.load(Ordering::SeqCst) {
        return;
    }
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.write_all(b"\n");
    drop(out);
    exit_after_flush(0);
}

/// `exitUnlessPrinting()`: the fail-open exit of a path that may have printed; exits now unless
/// an exit is already under way.
pub fn exit_unless_printing() {
    if !LEAVING.load(Ordering::SeqCst) {
        std::process::exit(0);
    }
}

//! Node's `path.isAbsolute`, both rules, owned here ONCE (decision D25): every pure decision
//! takes the rule as an argument, and the shells pass `native` (the rule of the running OS),
//! exactly as Node's `path.isAbsolute` follows `process.platform`.

use ctxroute_jsvalue::JsStr;

fn separator(c: u16) -> bool {
    c == u16::from(b'/') || c == u16::from(b'\\')
}

/// `path.win32.isAbsolute`: a leading separator, or `X:` followed by one.
pub fn win32(t: &JsStr) -> bool {
    let u = t.units();
    u.first().is_some_and(|c| separator(*c)) || (u.len() > 2 && u[0] < 128 && (u[0] as u8).is_ascii_alphabetic() && u[1] == u16::from(b':') && separator(u[2]))
}

/// `path.posix.isAbsolute`: a leading `/`.
pub fn posix(t: &JsStr) -> bool {
    t.units().first() == Some(&u16::from(b'/'))
}

/// The rule of the operating system this binary runs on.
pub fn native(t: &JsStr) -> bool {
    if cfg!(windows) { win32(t) } else { posix(t) }
}

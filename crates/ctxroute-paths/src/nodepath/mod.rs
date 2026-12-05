//! Node's `path.join`, `path.normalize` and `path.resolve`, both rules, ported line for line
//! from the sources embedded in Node v22.23.4 (`lib/path.js`, read from the running binary on
//! 2026-11-26), over UTF-16 units like Node's strings. Every address ctxroute builds goes
//! through here, so a state file lands on the very bytes Node would have chosen.
//! WARNING: `resolve` reads the working directory: it is INJECTED (`cwd`, and on win32 the
//! per-drive `=X:` variables), never read here, so the decision stays pure and testable.
//! Declared limit: the reserved-name test upper-cases ASCII letters only; no non-ASCII
//! character upper-cases to a letter of CON/PRN/AUX/NUL/COM/LPT.

const SLASH: u16 = b'/' as u16;
const BACKSLASH: u16 = b'\\' as u16;
const DOT: u16 = b'.' as u16;
const COLON: u16 = b':' as u16;

fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn is_sep(c: u16) -> bool {
    c == SLASH || c == BACKSLASH
}

fn is_posix_sep(c: u16) -> bool {
    c == SLASH
}

fn is_device_root(c: u16) -> bool {
    (u16::from(b'A')..=u16::from(b'Z')).contains(&c) || (u16::from(b'a')..=u16::from(b'z')).contains(&c)
}

fn upper_ascii(s: &[u16]) -> Vec<u16> {
    s.iter().map(|c| if (u16::from(b'a')..=u16::from(b'z')).contains(c) { c - 32 } else { *c }).collect()
}

fn lower_ascii(s: &[u16]) -> Vec<u16> {
    s.iter().map(|c| if (u16::from(b'A')..=u16::from(b'Z')).contains(c) { c + 32 } else { *c }).collect()
}

fn index_of(s: &[u16], c: u16, from: usize) -> Option<usize> {
    s.iter().skip(from).position(|x| *x == c).map(|i| i + from)
}

/// `isWindowsReservedName(path, colonIndex)`; a `colonIndex` of -1 slices to the last unit,
/// exactly as `slice(0, -1)` does.
fn is_reserved(path: &[u16], colon: Option<usize>) -> bool {
    let end = match colon {
        Some(i) => i,
        None => path.len().saturating_sub(1),
    };
    let device = upper_ascii(&path[..end.min(path.len())]);
    const NAMES: [&str; 28] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
        "COM\u{b9}", "COM\u{b2}", "COM\u{b3}", "LPT\u{b9}", "LPT\u{b2}", "LPT\u{b3}",
    ];
    NAMES.iter().any(|n| u(n) == device)
}

/// `normalizeString`: resolves `.` and `..` segments.
fn normalize_string(path: &[u16], allow_above_root: bool, separator: u16, sep: fn(u16) -> bool) -> Vec<u16> {
    let mut res: Vec<u16> = Vec::new();
    let mut last_segment_length: i64 = 0;
    let mut last_slash: i64 = -1;
    let mut dots: i64 = 0;
    let mut code: u16 = 0;
    let mut i: usize = 0;
    while i <= path.len() {
        if i < path.len() {
            code = path[i];
        } else if sep(code) {
            break;
        } else {
            code = SLASH;
        }
        if sep(code) {
            if last_slash == i as i64 - 1 || dots == 1 {
                // no-op
            } else if dots == 2 {
                let tail_is_dotdot = res.len() >= 2 && last_segment_length == 2 && res[res.len() - 1] == DOT && res[res.len() - 2] == DOT;
                if !tail_is_dotdot {
                    if res.len() > 2 {
                        let last_slash_index = res.len() as i64 - last_segment_length - 1;
                        if last_slash_index == -1 {
                            res.clear();
                            last_segment_length = 0;
                        } else {
                            res.truncate(last_slash_index as usize);
                            let last = res.iter().rposition(|c| *c == separator).map_or(-1, |p| p as i64);
                            last_segment_length = res.len() as i64 - 1 - last;
                        }
                        last_slash = i as i64;
                        dots = 0;
                        i += 1;
                        continue;
                    } else if !res.is_empty() {
                        res.clear();
                        last_segment_length = 0;
                        last_slash = i as i64;
                        dots = 0;
                        i += 1;
                        continue;
                    }
                }
                if allow_above_root {
                    if !res.is_empty() {
                        res.push(separator);
                    }
                    res.extend([DOT, DOT]);
                    last_segment_length = 2;
                }
            } else {
                let start = (last_slash + 1) as usize;
                if !res.is_empty() {
                    res.push(separator);
                }
                res.extend_from_slice(&path[start..i]);
                last_segment_length = i as i64 - last_slash - 1;
            }
            last_slash = i as i64;
            dots = 0;
        } else if code == DOT && dots != -1 {
            dots += 1;
        } else {
            dots = -1;
        }
        i += 1;
    }
    res
}

mod posix;
mod win32;

pub use posix::{posix_join, posix_normalize, posix_resolve};
pub use win32::{win32_join, win32_normalize, win32_resolve};

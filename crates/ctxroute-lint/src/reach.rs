//! Would widening `scope` reach a TOOL NAME? (port of `src/scope-reach-pure.js`): the scope
//! patterns of a declaration, the tool names a transcript carries (read from the 400 units after
//! each `"type":"tool_use"` anchor), and whether a pattern collides with a name. It INFORMS, it
//! never gates: whether a collision is legitimate is a judgement.

use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{JsStr, JsValue};

pub const ANCHOR: &str = "\"type\":\"tool_use\"";
const WINDOW: usize = 400;

/// `String(s).toLowerCase()` with backslashes as slashes.
pub fn norm(s: &JsValue) -> JsStr {
    let lower = to_js_string(s).to_lower_case();
    JsStr::join(&lower.split(&"\\".into()), &"/".into())
}

/// Every non-empty string of `scope`, one level of groups flattened.
pub fn patterns(scope: &JsValue) -> Vec<JsStr> {
    let mut out = Vec::new();
    let mut push = |v: &JsValue| {
        if let Some(t) = v.as_str().filter(|t| !t.is_empty()) {
            out.push(t.clone());
        }
    };
    for g in scope.items() {
        match g {
            JsValue::Array(list) => list.iter().for_each(&mut push),
            other => push(other),
        }
    }
    out
}

fn is_alpha(u: u16) -> bool {
    u < 128 && (u as u8).is_ascii_alphabetic()
}

fn is_name(u: u16) -> bool {
    u < 128 && ((u as u8).is_ascii_alphanumeric() || u == u16::from(b'_') || u == u16::from(b'-'))
}

/// `/"name":"([A-Za-z][A-Za-z0-9_-]*)"/` in `w`: the first name.
fn name_in(w: &[u16]) -> Option<JsStr> {
    let key: Vec<u16> = "\"name\":\"".encode_utf16().collect();
    (0..w.len()).find_map(|i| {
        if !w[i..].starts_with(&key) {
            return None;
        }
        let at = i + key.len();
        if !w.get(at).is_some_and(|u| is_alpha(*u)) {
            return None;
        }
        let len = 1 + w[at + 1..].iter().take_while(|u| is_name(**u)).count();
        (w.get(at + len) == Some(&u16::from(b'"'))).then(|| JsStr::from_units(w[at..at + len].to_vec()))
    })
}

/// The tool names of a transcript, in first-seen order, each once.
pub fn tool_names_from(text: &JsValue) -> Vec<JsStr> {
    let Some(t) = text.as_str() else { return Vec::new() };
    let u = t.units();
    let anchor: Vec<u16> = ANCHOR.encode_utf16().collect();
    let mut seen: Vec<JsStr> = Vec::new();
    let mut i = 0;
    while let Some(off) = (i..u.len()).find(|k| u[*k..].starts_with(&anchor)) {
        if let Some(name) = name_in(&u[off..(off + WINDOW).min(u.len())]) {
            if !seen.contains(&name) {
                seen.push(name);
            }
        }
        i = off + anchor.len();
    }
    seen
}

pub fn collides(motif: &JsValue, tool_name: &JsValue) -> bool {
    let m = norm(motif);
    !m.is_empty() && norm(tool_name).includes(&m)
}

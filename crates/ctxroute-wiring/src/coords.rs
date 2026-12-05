//! The frame coordinates: ONE fact, two writings (`--frame k --frames N` in argv,
//! `?frame=k&frames=N` in a query), ONE reader. Every consumer recognises a gate declaration by
//! its COORDINATES, never by a `command` field or a file name (ports of `coordinates`, `asArgv`,
//! `asQuery`, `frameCoordinates`, `gateFrames`, `framesMissingBound`, `mentionsSegment`).

use ctxroute_jsops::is_integer;
use ctxroute_jstext::is_js_whitespace;
use ctxroute_jsvalue::{JsStr, JsValue};

use crate::js::{manifest_fail, s};
use ctxroute_jsvalue::{object};
use ctxroute_jsvalue::quote;

pub const COORD_INDEX: &str = "frame";
pub const COORD_TOTAL: &str = "frames";

pub fn as_argv(index: usize, total: usize) -> Vec<String> {
    vec![format!("--{COORD_INDEX}"), index.to_string(), format!("--{COORD_TOTAL}"), total.to_string()]
}

pub fn as_query(index: usize, total: usize) -> String {
    format!("{COORD_INDEX}={index}&{COORD_TOTAL}={total}")
}

fn coordinate_text(decl: &JsValue) -> JsStr {
    for key in ["command", "url"] {
        if let Some(t) = decl.field(key).as_str() {
            return t.clone();
        }
    }
    // `RegExp.exec(null)` reads the text "null", which carries no coordinate.
    JsStr::from("null")
}

fn is_digit(u: u16) -> bool {
    (u16::from(b'0')..=u16::from(b'9')).contains(&u)
}

/// The digits starting at `at` when they run to `end` or to a unit `stop` accepts, else `None`.
fn digits_at(units: &[u16], at: usize, stop: &dyn Fn(u16) -> bool) -> Option<f64> {
    let len = units[at..].iter().take_while(|u| is_digit(**u)).count();
    let next = units.get(at + len).copied();
    if len == 0 || next.is_some_and(|u| !stop(u)) {
        return None;
    }
    String::from_utf16_lossy(&units[at..at + len]).parse().ok()
}

/// `(?:^|\s)--name\s+(\d+)(?:\s|$)` then `[?&]name=(\d+)(?:&|$)`: the first match of each, in order.
fn coordinate_of(text: &JsStr, name: &str) -> Option<f64> {
    let u = text.units();
    let flag: Vec<u16> = format!("--{name}").encode_utf16().collect();
    for i in 0..u.len() {
        if !u[i..].starts_with(&flag) || (i > 0 && !is_js_whitespace(u[i - 1])) {
            continue;
        }
        let after = i + flag.len();
        let spaces = u[after..].iter().take_while(|c| is_js_whitespace(**c)).count();
        if spaces > 0 {
            if let Some(v) = digits_at(u, after + spaces, &is_js_whitespace) {
                return Some(v);
            }
        }
    }
    let key: Vec<u16> = format!("{name}=").encode_utf16().collect();
    for i in 1..u.len() {
        if (u[i - 1] == u16::from(b'?') || u[i - 1] == u16::from(b'&')) && u[i..].starts_with(&key) {
            if let Some(v) = digits_at(u, i + key.len(), &|c| c == u16::from(b'&')) {
                return Some(v);
            }
        }
    }
    None
}

/// `{ index, total }` read back from a declaration, or `None` when it carries no coordinates.
pub fn frame_coordinates(decl: &JsValue) -> Option<(f64, f64)> {
    let text = coordinate_text(decl);
    Some((coordinate_of(&text, COORD_INDEX)?, coordinate_of(&text, COORD_TOTAL)?))
}

pub fn frame_coordinates_value(decl: &JsValue) -> JsValue {
    frame_coordinates(decl).map_or(JsValue::Null, |(i, t)| object(vec![("index", JsValue::Number(i)), ("total", JsValue::Number(t))]))
}

pub fn gate_frames(declarations: &JsValue) -> Result<Vec<JsValue>, String> {
    let Some(list) = declarations.as_array() else { return manifest_fail("gateFrames expects a declaration list") };
    Ok(list.iter().filter(|d| frame_coordinates(d).is_some()).cloned().collect())
}

pub fn frames_missing_bound(declarations: &JsValue, bound: &JsValue) -> Result<Vec<JsValue>, String> {
    if !is_integer(bound) || bound.as_f64().is_some_and(|b| b < 1.0) {
        return manifest_fail(format!("a bound to check against must be an integer >= 1, got {}", quote(bound)));
    }
    Ok(gate_frames(declarations)?.into_iter().filter(|d| !matches!((d.field("timeout"), bound), (JsValue::Number(a), JsValue::Number(b)) if a == b)).collect())
}

fn is_word(u: u16) -> bool {
    u < 128 && (u8::try_from(u).is_ok_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

/// `needle` appears in `text` not followed by a name character (a whole path segment or more).
pub fn mentions_segment(text: &JsStr, needle: &JsStr) -> bool {
    if needle.is_empty() {
        return false;
    }
    let (t, n) = (text.units(), needle.units());
    (0..t.len()).any(|i| t[i..].starts_with(n) && t.get(i + n.len()).is_none_or(|u| !is_word(*u)))
}

pub fn coords_value(index: usize, total: usize) -> JsValue {
    JsValue::Array(vec![
        object(vec![("name", s(COORD_INDEX)), ("value", JsValue::Number(index as f64))]),
        object(vec![("name", s(COORD_TOTAL)), ("value", JsValue::Number(total as f64))]),
    ])
}

//! The frontmatter reader: a DELIBERATE subset of YAML (`key: value`, `key: [a, b]`, scalars,
//! `|`/`>` blocks, inline JSON for `rules` and the `inlineJson` settings, grouped `[[` lists for
//! scope/exclude/category). WARNING: TOTAL, never panics on any text (one bad doc must never
//! silence the fleet); every regex of the Node file is matched by hand, each one deterministic.

use crate::registry::is_inline_json;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, parse as json_parse};
use ctxroute_jstext::is_js_whitespace;

const CR: u16 = 13;
const LF: u16 = 10;
const SPACE: u16 = 32;
const TAB: u16 = 9;
const DASH: u16 = 45;

/// What `parse` returns: the declared data, the body without the frontmatter, and whether one
/// was found.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub data: JsObject,
    pub body: JsStr,
    pub has_frontmatter: bool,
}

fn blanks(u: &[u16], i: usize) -> usize {
    u[i..].iter().take_while(|&&c| c == SPACE || c == TAB).count()
}

/// Length of `\r?\n` at `i` (0 when absent).
fn newline(u: &[u16], i: usize) -> usize {
    match (u.get(i), u.get(i + 1)) {
        (Some(&CR), Some(&LF)) => 2,
        (Some(&LF), _) => 1,
        _ => 0,
    }
}

fn dashes(u: &[u16], i: usize) -> bool {
    u.get(i..i + 3).is_some_and(|d| d.iter().all(|&c| c == DASH))
}

/// `/^\uFEFF?---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/`: (content range, match end).
fn frontmatter_bounds(u: &[u16]) -> Option<(usize, usize, usize)> {
    let mut i = usize::from(u.first() == Some(&0xfeff));
    if !dashes(u, i) {
        return None;
    }
    i += 3;
    i += blanks(u, i);
    let nl = newline(u, i);
    if nl == 0 {
        return None;
    }
    let start = i + nl;
    (start..u.len()).find_map(|k| {
        let nl = newline(u, k);
        if nl == 0 || !dashes(u, k + nl) {
            return None;
        }
        let after = k + nl + 3;
        let j = after + blanks(u, after);
        let close = newline(u, j);
        (close > 0 || j == u.len()).then_some((start, k, j + close))
    })
}

/// `String.prototype.split(/\r?\n/)`.
fn split_lines(u: &[u16]) -> Vec<JsStr> {
    let mut out = Vec::new();
    let (mut from, mut i) = (0, 0);
    while i < u.len() {
        if u[i] == LF {
            let end = if i > from && u[i - 1] == CR { i - 1 } else { i };
            out.push(JsStr::from_units(u[from..end].to_vec()));
            from = i + 1;
        }
        i += 1;
    }
    out.push(JsStr::from_units(u[from..].to_vec()));
    out
}

/// A scalar: true, false, a plain decimal number, a quoted string (quotes removed) or the text.
pub fn parse_scalar(raw: &JsStr) -> JsValue {
    let v = raw.trim();
    let u = v.units();
    if v == JsStr::from("true") {
        return JsValue::Bool(true);
    }
    if v == JsStr::from("false") {
        return JsValue::Bool(false);
    }
    let digits = |from: usize| u[from..].iter().take_while(|&&c| (48..=57).contains(&c)).count();
    let sign = usize::from(u.first() == Some(&DASH));
    let int = digits(sign);
    let mut end = sign + int;
    if int > 0 && u.get(end) == Some(&46) && digits(end + 1) > 0 {
        end += 1 + digits(end + 1);
    }
    if int > 0 && end == u.len() {
        return JsValue::Number(ctxroute_jsops::to_number(&JsValue::String(v)));
    }
    let quoted = u.len() >= 2 && (u[0] == 34 || u[0] == 39) && u[u.len() - 1] == u[0];
    JsValue::String(if quoted { JsStr::from_units(u[1..u.len() - 1].to_vec()) } else { v })
}

fn is_indented(line: Option<&JsStr>) -> bool {
    line.is_some_and(|l| {
        let u = l.units();
        let n = blanks(u, 0);
        n > 0 && u.get(n).is_some_and(|&c| !is_js_whitespace(c))
    })
}

fn is_empty(line: Option<&JsStr>) -> bool {
    line.is_some_and(|l| l.units().iter().all(|&c| c == SPACE || c == TAB))
}

/// A YAML block body: de-indented on the smallest non-empty indentation; `|` keeps lines,
/// `>` folds them with spaces; trailing blanks clipped.
fn assemble_block(body: &[JsStr], folded: bool) -> JsStr {
    let base = body.iter().filter(|l| !l.trim().is_empty()).map(|l| blanks(l.units(), 0)).min().unwrap_or(0);
    let bare: Vec<JsStr> = body.iter().map(|l| l.slice(base as i64, None)).collect();
    let joined = if folded {
        JsStr::join(&bare.iter().map(JsStr::trim).collect::<Vec<_>>(), &" ".into())
    } else {
        JsStr::join(&bare, &"\n".into())
    };
    joined.trim_end()
}

fn parse_list(inner: &JsStr) -> JsValue {
    let items = inner.split(&",".into()).iter().map(parse_scalar).filter(|v| v != &JsValue::String(JsStr::new())).collect();
    JsValue::Array(items)
}

/// `/^([A-Za-z0-9_-]+)\s*:\s*([\s\S]*)$/`: (key, raw value).
fn key_value(line: &JsStr) -> Option<(JsStr, JsStr)> {
    let u = line.units();
    let key = u.iter().take_while(|&&c| u8::try_from(c).is_ok_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).count();
    if key == 0 {
        return None;
    }
    let mut i = key + u[key..].iter().take_while(|&&c| is_js_whitespace(c)).count();
    if u.get(i) != Some(&58) {
        return None;
    }
    i += 1;
    i += u[i..].iter().take_while(|&&c| is_js_whitespace(c)).count();
    Some((JsStr::from_units(u[..key].to_vec()), JsStr::from_units(u[i..].to_vec())))
}

fn json_or(raw: &JsStr, fallback: impl FnOnce() -> JsValue) -> JsValue {
    json_parse(raw).unwrap_or_else(|_| fallback())
}

/// One frontmatter value read from its raw text (the YAML block case is handled by `parse`).
fn value_of(key: &JsStr, raw: &JsStr) -> JsValue {
    let k = key.to_utf8_lossy();
    if k == "rules" || is_inline_json(&k) {
        return json_or(raw, || parse_scalar(raw));
    }
    let u = raw.units();
    let grouped = u.first() == Some(&91) && u[1..].iter().find(|&&c| !is_js_whitespace(c)) == Some(&91);
    if matches!(k.as_str(), "scope" | "exclude" | "category") && grouped {
        return json_or(raw, || JsValue::String(raw.clone()));
    }
    if u.len() >= 2 && u[0] == 91 && u[u.len() - 1] == 93 {
        return parse_list(&raw.slice(1, Some(raw.len() as i64 - 1)));
    }
    parse_scalar(raw)
}

/// Reads a doc's frontmatter. WARNING: `body` is what reaches the agent, never the frontmatter.
/// WARNING: a `__proto__` key is never stored: in Node it would set the data object's prototype
/// (or be ignored), never create an own key, so no consumer ever sees it.
pub fn parse(text: &JsValue) -> Parsed {
    let Some(text) = text.as_str() else { return Parsed { data: JsObject::new(), body: JsStr::new(), has_frontmatter: false } };
    let u = text.units();
    let Some((start, end, matched)) = frontmatter_bounds(u) else {
        return Parsed { data: JsObject::new(), body: text.clone(), has_frontmatter: false };
    };
    let mut data = JsObject::new();
    let mut lines = split_lines(&u[start..end]).into_iter().peekable();
    while let Some(line) = lines.next() {
        let Some((key, raw)) = key_value(&line) else { continue };
        let trimmed = raw.trim();
        let t = trimmed.units();
        let block = !t.is_empty() && (t[0] == 124 || t[0] == 62) && (t.len() == 1 || (t.len() == 2 && (t[1] == DASH || t[1] == 43)));
        let value = if block && is_indented(lines.peek()) {
            let mut body = Vec::new();
            while is_indented(lines.peek()) || is_empty(lines.peek()) {
                body.extend(lines.next());
            }
            JsValue::String(assemble_block(&body, t[0] == 62))
        } else {
            value_of(&key, &raw)
        };
        if key != JsStr::from("__proto__") {
            data.insert(key, value);
        }
    }
    Parsed { data, body: text.slice(matched as i64, None), has_frontmatter: true }
}

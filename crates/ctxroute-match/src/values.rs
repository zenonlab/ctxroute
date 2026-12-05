//! What a gesture's parameters offer the operators: the values of named keys (`keyValues`), every
//! text of the gesture bounded in depth and size (`textValues`), and the paths a trigger sees
//! (`extractFilePaths`, patch headers included).
//! WARNING: bounded at MAX_DEPTH levels and MAX_SIZE characters, the truncation is REPORTED,
//! never silent; payload keys (`contentKeys`) are left out of the filters' universe unless a
//! `keys` decision names them.

use ctxroute_jsops::{includes, prop, to_js_string, truthy};
use ctxroute_jstext::is_js_whitespace;
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_profile::DEFAULT_PROFILE;

pub const MAX_DEPTH: usize = 20;
pub const MAX_SIZE: usize = 262_144;

fn listed(keys: &[JsStr], key: Option<&JsStr>) -> bool {
    key.is_some_and(|k| keys.contains(k))
}

/// Every string found under one of `keys`, at most `depth` levels down (an array inherits its
/// parent's key). The top value has no key.
pub fn key_values(value: &JsValue, keys: &[JsStr], depth: usize) -> Vec<JsStr> {
    let mut out = Vec::new();
    walk_keys(value, keys, depth, None, &mut out);
    out
}

fn walk_keys(value: &JsValue, keys: &[JsStr], depth: usize, key: Option<&JsStr>, out: &mut Vec<JsStr>) {
    match value {
        JsValue::String(s) if listed(keys, key) => out.push(s.clone()),
        JsValue::Array(items) if depth > 0 => items.iter().for_each(|v| walk_keys(v, keys, depth - 1, key, out)),
        JsValue::Object(o) if depth > 0 => o.iter().for_each(|(k, v)| walk_keys(v, keys, depth - 1, Some(k), out)),
        _ => {}
    }
}

/// Every text of a value with the key it was found under, and why the walk stopped early.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextValues {
    pub chunks: Vec<JsStr>,
    pub keys: Vec<Option<JsStr>>,
    /// `Some("size")` or `Some("depth")`: the first bound that was reached.
    pub truncated: Option<&'static str>,
}

/// The texts of a gesture. Without a guard, payload keys are skipped; with one, a payload key is
/// walked only when the guard admits it (a `keys` decision's guard, or "every key").
pub fn text_values(value: &JsValue, decision: Option<&dyn Fn(Option<&JsStr>) -> bool>) -> TextValues {
    let mut acc = TextValues::default();
    let mut size = 0;
    walk_texts(value, 0, None, decision, &mut acc, &mut size);
    acc
}

fn walk_texts(value: &JsValue, depth: usize, key: Option<&JsStr>, decision: Option<&dyn Fn(Option<&JsStr>) -> bool>, acc: &mut TextValues, size: &mut usize) {
    let enter = |v: &JsValue, child: Option<&JsStr>, acc: &mut TextValues, size: &mut usize| {
        let payload = child.is_some_and(|c| DEFAULT_PROFILE.content_keys.iter().any(|p| c == &JsStr::from(*p)));
        if !payload || decision.is_some_and(|guard| guard(child)) {
            walk_texts(v, depth + 1, child, decision, acc, size);
        }
    };
    match value {
        JsValue::String(s) if *size + s.len() > MAX_SIZE => {
            acc.truncated.get_or_insert("size");
        }
        JsValue::String(s) => {
            acc.chunks.push(s.clone());
            acc.keys.push(key.cloned());
            *size += s.len();
        }
        JsValue::Array(_) | JsValue::Object(_) if depth >= MAX_DEPTH => {
            acc.truncated.get_or_insert("depth");
        }
        JsValue::Array(items) => items.iter().for_each(|v| enter(v, key, acc, size)),
        JsValue::Object(o) => o.iter().for_each(|(k, v)| enter(v, Some(k), acc, size)),
        _ => {}
    }
}

fn is_line_terminator(u: u16) -> bool {
    matches!(u, 10 | 13 | 0x2028 | 0x2029)
}

/// Every match of `/\*\*\* (?:Update|Add|Delete) File:\s*(.+)/g`, group 1 trimmed. The `\s*`
/// gives back its last non-terminator blank when `.+` would otherwise match nothing.
pub fn patch_paths(text: &JsStr) -> Vec<JsStr> {
    let u = text.units();
    let mut out = Vec::new();
    let mut i = 0;
    while i < u.len() {
        let Some(after) = ["Update", "Add", "Delete"].iter().find_map(|verb| {
            let head: Vec<u16> = format!("*** {verb} File:").encode_utf16().collect();
            u[i..].starts_with(&head).then_some(i + head.len())
        }) else {
            i += 1;
            continue;
        };
        let blanks_end = after + u[after..].iter().take_while(|&&c| is_js_whitespace(c)).count();
        let rest = u[blanks_end..].iter().take_while(|&&c| !is_line_terminator(c)).count();
        let found = if rest > 0 {
            Some((blanks_end, blanks_end + rest))
        } else {
            (after..blanks_end).rev().find(|&t| !is_line_terminator(u[t])).map(|t| (t, t + 1))
        };
        match found {
            Some((from, to)) => {
                out.push(JsStr::from_units(u[from..to].to_vec()).trim());
                i = to;
            }
            None => i += 1,
        }
    }
    out
}

/// The paths a trigger sees: the values of the profile's path keys, then the headers of a
/// patch when the tool is a patch tool (identified by NAME: a content can lie, a name cannot).
pub fn extract_file_paths(tool: &JsValue, input: &JsValue, path_keys: &[JsStr]) -> Vec<JsStr> {
    let mut paths = key_values(input, path_keys, MAX_DEPTH);
    let patch_tools: Vec<JsValue> = DEFAULT_PROFILE.patch_tools.iter().map(|t| JsValue::from(*t)).collect();
    if includes(&patch_tools, tool) {
        let patch = ["input", "patch", "command"].iter().map(|k| prop(input, &JsStr::from(*k))).find(truthy).unwrap_or(JsValue::from(""));
        paths.extend(patch_paths(&to_js_string(&patch)));
    }
    paths
}

/// The profile's path keys as JS strings.
pub fn profile_words(words: &[&str]) -> Vec<JsStr> {
    words.iter().map(|w| JsStr::from(*w)).collect()
}

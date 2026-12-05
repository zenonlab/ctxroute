//! The journals' format, setting and rotation (port of `src/log-pure.js`). Pure and the only
//! place that decides: the writer only stats, renames and appends.
//! WARNING: the ceiling is STRUCTURAL (rotation by size before a write, generations past
//! `keptFiles` removed, both knobs hard-bounded); an unbounded knob is a disk writer without a
//! ceiling.

use ctxroute_jsops::{includes, is_integer, prop, to_js_string, to_number, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, object, quote};

pub const SEVERITIES: [&str; 3] = ["event", "error", "debug"];
pub const LEVELS: [&str; 2] = ["error", "debug"];
pub const DEFAULT_LEVEL: &str = "error";
pub const DEFAULT_MAX_BYTES: f64 = 256.0 * 1024.0;
pub const DEFAULT_KEPT_FILES: f64 = 2.0;
pub const MAX_BYTES_BOUNDS: (f64, f64) = (16.0 * 1024.0, 8.0 * 1024.0 * 1024.0);
pub const KEPT_FILES_BOUNDS: (f64, f64) = (1.0, 10.0);

/// `v[key]` with JS semantics on any value.
pub(crate) fn at(v: &JsValue, key: &str) -> JsValue {
    prop(v, &JsStr::from(key))
}

fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

fn defaults() -> Vec<(&'static str, JsValue)> {
    vec![("level", JsValue::from(DEFAULT_LEVEL)), ("maxBytes", JsValue::Number(DEFAULT_MAX_BYTES)), ("keptFiles", JsValue::Number(DEFAULT_KEPT_FILES))]
}

/// `{ level, maxBytes, keptFiles }` as Node's frozen DEFAULTS / BOUNDS print.
pub fn defaults_value() -> JsValue {
    object(defaults())
}

pub fn bounds_value() -> JsValue {
    let b = |(min, max): (f64, f64)| object(vec![("min", JsValue::Number(min)), ("max", JsValue::Number(max))]);
    object(vec![("maxBytes", b(MAX_BYTES_BOUNDS)), ("keptFiles", b(KEPT_FILES_BOUNDS))])
}

/// `resolveLogging(config)`: `{ ok, settings }`, or `{ ok: false, refusal, settings: defaults }`.
pub fn resolve_logging(config: &JsValue) -> JsValue {
    let raw = if truthy(config) { at(config, "logging") } else { JsValue::Undefined };
    if matches!(raw, JsValue::Undefined) {
        return object(vec![("ok", JsValue::Bool(true)), ("settings", defaults_value())]);
    }
    let refuse = |why: String| object(vec![("ok", JsValue::Bool(false)), ("refusal", JsValue::from(why.as_str())), ("settings", defaults_value())]);
    let JsValue::Object(o) = &raw else { return refuse("`logging` must be an object".into()) };
    for (key, _) in o.iter() {
        let known = ["level", "maxBytes", "keptFiles", "note"].iter().any(|k| *key == JsStr::from(*k));
        if !known {
            return refuse(format!("`logging.{}` is not a known key", key.to_utf8_lossy()));
        }
    }
    let mut settings = defaults();
    let level = raw.field("level");
    if !matches!(level, JsValue::Undefined) {
        if !includes(&LEVELS.map(JsValue::from), level) {
            return refuse(format!("`logging.level` is {}, expected one of {}", quote(level), LEVELS.join(", ")));
        }
        settings[0].1 = level.clone();
    }
    for (slot, key, (min, max)) in [(1, "maxBytes", MAX_BYTES_BOUNDS), (2, "keptFiles", KEPT_FILES_BOUNDS)] {
        let v = raw.field(key);
        if matches!(v, JsValue::Undefined) {
            continue;
        }
        if !(is_integer(v) && v.as_f64().is_some_and(|n| n >= min && n <= max)) {
            let (lo, hi) = (text(&JsValue::Number(min)), text(&JsValue::Number(max)));
            return refuse(format!("`logging.{key}` is {}, expected an integer from {lo} to {hi}", quote(v)));
        }
        settings[slot].1 = v.clone();
    }
    object(vec![("ok", JsValue::Bool(true)), ("settings", object(settings))])
}

pub fn admits(level: &JsValue, severity: &JsValue) -> bool {
    let is = |v: &JsValue, t: &str| v.as_str().is_some_and(|s| *s == JsStr::from(t));
    is(severity, "event") || is(severity, "error") || (is(severity, "debug") && is(level, "debug"))
}

/// `String(value).replace(/[\r\n]+/g, ' ')`.
pub fn one_line(value: &JsValue) -> JsStr {
    let mut out: Vec<u16> = Vec::new();
    let mut in_run = false;
    for u in to_js_string(value).units() {
        if *u == u16::from(b'\r') || *u == u16::from(b'\n') {
            if !in_run {
                out.push(u16::from(b' '));
            }
            in_run = true;
        } else {
            out.push(*u);
            in_run = false;
        }
    }
    JsStr::from_units(out)
}

/// `formatRecord({ at, event, fields, vocabulary })`: one line, or `None` (zero bytes) for an
/// event outside the vocabulary or a missing instant.
pub fn format_record(input: &JsValue) -> Option<JsStr> {
    let event = at(input, "event");
    let vocabulary = at(input, "vocabulary");
    if !vocabulary.as_array().is_some_and(|v| includes(v, &event)) {
        return None;
    }
    let instant = at(input, "at");
    if !instant.as_str().is_some_and(|t| !t.is_empty()) {
        return None;
    }
    let mut line = one_line(&instant);
    line.push_str(&" event=".into());
    line.push_str(&to_js_string(&event));
    let fields = at(input, "fields");
    let pairs: Vec<(JsStr, JsValue)> = match &fields {
        JsValue::Object(o) => o.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        JsValue::Array(items) => items.iter().enumerate().map(|(i, v)| (JsStr::from(i.to_string()), v.clone())).collect(),
        _ => Vec::new(),
    };
    // One buffer for the whole line (a string append copies: never in a loop).
    let mut units = line.units().to_vec();
    for (key, value) in pairs {
        if matches!(value, JsValue::Null | JsValue::Undefined) {
            continue;
        }
        units.push(u16::from(b' '));
        units.extend_from_slice(key.units());
        units.push(u16::from(b'='));
        units.extend_from_slice(one_line(&value).units());
    }
    Some(JsStr::from_units(units))
}

pub fn should_rotate(input: &JsValue) -> bool {
    let size = to_number(&at(input, "sizeBytes"));
    let max = to_number(&at(input, "maxBytes"));
    max > 0.0 && size.is_finite() && size >= max
}

/// `{ remove, rename }`: generation suffixes to delete, then `[from, to]` renames, oldest first.
pub fn rotation_plan(kept_files: &JsValue) -> JsValue {
    let n = JsValue::Number(to_number(kept_files));
    let (lo, hi) = KEPT_FILES_BOUNDS;
    let k = if is_integer(&n) && n.as_f64().is_some_and(|x| x >= lo && x <= hi) { n.as_f64().unwrap_or(DEFAULT_KEPT_FILES) } else { DEFAULT_KEPT_FILES } as u32;
    let suffix = |i: u32| JsValue::from(format!(".{i}").as_str());
    let mut remove: Vec<JsValue> = (k..hi as u32).map(suffix).collect();
    if k == 1 {
        remove.push(JsValue::from(""));
        return object(vec![("remove", JsValue::Array(remove)), ("rename", JsValue::Array(Vec::new()))]);
    }
    let mut rename: Vec<JsValue> = (1..k - 1).rev().map(|i| JsValue::Array(vec![suffix(i), suffix(i + 1)])).collect();
    rename.push(JsValue::Array(vec![JsValue::from(""), JsValue::from(".1")]));
    object(vec![("remove", JsValue::Array(remove)), ("rename", JsValue::Array(rename))])
}

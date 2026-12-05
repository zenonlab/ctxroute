//! What a wiring declares on a hook's command line: `--frame k --frames N`, `--harness <id>`,
//! `--budget N`. WARNING: an absent flag must never read `argv[0]` (index -1 + 1): every reader
//! returns early on a missing flag; an absurd value degrades to the single-frame floor.

use ctxroute_jsops::{is_integer, prop_value, strict_equals, to_js_string, to_number};
use ctxroute_jsvalue::{JsObject, JsValue};

fn value_after<'a>(argv: &'a [JsValue], flag: &str) -> Option<&'a JsValue> {
    let flag = JsValue::from(flag);
    let i = argv.iter().position(|v| strict_equals(v, &flag))?;
    Some(argv.get(i + 1).unwrap_or(&JsValue::Undefined))
}

/// `{frame, nbFrames}`; anything unreadable or out of bounds is the single frame `(1, 1)`.
pub fn parse_frame_args(argv: &JsValue) -> (f64, f64) {
    let Some(argv) = argv.as_array() else { return (1.0, 1.0) };
    let count = |flag: &str| {
        value_after(argv, flag).map_or(1.0, |v| {
            let n = JsValue::Number(to_number(v));
            if is_integer(&n) { to_number(&n).max(1.0) } else { 1.0 }
        })
    };
    let frames = count("--frames");
    let frame = count("--frame");
    if frame > frames { (1.0, 1.0) } else { (frame, frames) }
}

/// The harness id the wiring declares, when the profile table knows it.
pub fn declared_harness_id(argv: &[JsValue], profiles: &JsObject) -> Option<JsValue> {
    let id = value_after(argv, "--harness")?;
    if matches!(id, JsValue::Undefined) {
        return None;
    }
    profiles.get(&to_js_string(id)).map(|_| id.clone())
}

/// The profile entry of the declared harness.
pub fn declared_harness(argv: &[JsValue], profiles: &JsObject) -> Option<JsValue> {
    let id = declared_harness_id(argv, profiles)?;
    Some(prop_value(&JsValue::Object(profiles.clone()), &id))
}

/// `--budget N`: a non-negative integer; 0 means NO limit (Codex's own convention), so infinity.
pub fn declared_budget(argv: &[JsValue]) -> Option<f64> {
    let n = to_number(value_after(argv, "--budget")?);
    if !is_integer(&JsValue::Number(n)) || n < 0.0 {
        return None;
    }
    Some(if n == 0.0 { f64::INFINITY } else { n })
}

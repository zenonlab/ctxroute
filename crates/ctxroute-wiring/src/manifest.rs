//! The manifest's shared facts (ports of `knownEvents`, `gateBound`, `gateTransport`,
//! `boundCeiling`, `checkModule`): the gate bound has NO default and lies within the smallest
//! numeric hook-timeout default a harness applies (derived from the profile, never copied); an
//! unknown transport and a re-declared address or route are NAMED REFUSALS.

use ctxroute_jsvalue::{JsStr, JsValue};

use crate::js::{is_objectish, is_plain, keys, manifest_fail, non_empty, s};
use ctxroute_jsvalue::{object};
use ctxroute_jsvalue::quote;

pub const SETTINGS_PLACEHOLDER: &str = "{settings}";
pub const KNOWN_LANES: [&str; 2] = ["client", "files"];
pub const KNOWN_TRANSPORTS: [&str; 2] = ["command", "http"];
pub const AFTER_BANDWIDTH: &str = "afterFrames";
pub const GATE_BOUND_PATH: &str = "bounds.gateHookTimeoutSeconds";

pub fn known_events() -> [&'static str; 9] {
    ["SessionStart", "PreToolUse", "PostToolUse", "UserPromptSubmit", "PreCompact", "SessionEnd", "Stop", "SubagentStart", "SubagentStop"]
}

/// The smallest numeric `command`/`http` default over every harness of `defaults`.
pub fn bound_ceiling(defaults: &JsValue) -> Result<f64, String> {
    let numbers: Vec<f64> = match defaults {
        JsValue::Object(o) => o
            .iter()
            .flat_map(|(_, h)| KNOWN_TRANSPORTS.iter().filter_map(move |lane| match h.field(lane) {
                JsValue::Number(x) => Some(*x),
                _ => None,
            }))
            .collect(),
        _ => Vec::new(),
    };
    if numbers.is_empty() {
        return manifest_fail("no harness declares a numeric hook timeout default, so no ceiling can be derived \u{2014} a bound with no ceiling is not a bound, and guessing one here would be the second place for a truth this module exists to remove");
    }
    Ok(numbers.into_iter().fold(f64::INFINITY, f64::min))
}

fn profile_defaults() -> JsValue {
    ctxroute_profile::harness_profile_value().field("HOOK_TIMEOUT_DEFAULTS").clone()
}

pub fn gate_bound(manifest: &JsValue) -> Result<f64, String> {
    if !is_objectish(manifest) {
        return manifest_fail("unreadable manifest");
    }
    let bounds = manifest.field("bounds");
    if !is_plain(bounds) {
        return manifest_fail(format!("`bounds` is missing \u{2014} `{GATE_BOUND_PATH}` has NO default here: a bound inherited without being chosen is invisible until the day an agent waits for it"));
    }
    let seconds = bounds.field("gateHookTimeoutSeconds");
    let ceiling = bound_ceiling(&profile_defaults())?;
    let ceiling_text = ctxroute_jsvalue::number_to_string(ceiling);
    let value = seconds.as_f64().filter(|_| ctxroute_jsops::is_integer(seconds));
    match value {
        Some(v) if v >= 1.0 && v <= ceiling => Ok(v),
        Some(v) if v >= 1.0 => manifest_fail(format!(
            "`{GATE_BOUND_PATH}` must be an integer in 1..{ceiling_text} seconds, got {} \u{2014} beyond the smallest default a harness applies on its own, a declared bound never fires first, so it bounds NOTHING while reading like a decision (measured 2026-08-22: a frame answers in 11 ms, and the value in production is 10 s, ~900x that)",
            quote(seconds)
        )),
        _ => manifest_fail(format!(
            "`{GATE_BOUND_PATH}` must be an integer in 1..{ceiling_text} seconds, got {} \u{2014} a malformed bound is refused, never rounded to something plausible",
            quote(seconds)
        )),
    }
}

/// `{ kind, statusMessage? }`.
pub fn gate_transport(manifest: &JsValue) -> Result<JsValue, String> {
    if !is_objectish(manifest) {
        return manifest_fail("unreadable manifest");
    }
    let t = manifest.field("transport");
    if matches!(t, JsValue::Undefined) {
        return Ok(object(vec![("kind", s("command"))]));
    }
    if !is_plain(t) {
        return manifest_fail(format!("`transport` is an object declaring at least `kind`, got {} \u{2014} a malformed transport is refused, never read as \"the default one\"", quote(t)));
    }
    let kind = t.field("kind");
    if !kind.as_str().is_some_and(|k| KNOWN_TRANSPORTS.iter().any(|x| *k == JsStr::from(*x))) {
        return manifest_fail(format!(
            "`transport.kind` must be one of {}, got {} \u{2014} an unknown transport is REFUSED, never wired as a command: a harness with no handler for it runs NOTHING, in silence",
            KNOWN_TRANSPORTS.join(" | "),
            quote(kind)
        ));
    }
    let status = t.field("statusMessage");
    if !matches!(status, JsValue::Undefined) && non_empty(status).is_none() {
        return manifest_fail(format!(
            "`transport.statusMessage` is a non-empty string when declared, got {} \u{2014} an empty one is a status line saying nothing, which is worse than the derived name it replaces",
            quote(status)
        ));
    }
    let mut fields = vec![("kind", kind.clone())];
    if !matches!(status, JsValue::Undefined) {
        fields.push(("statusMessage", status.clone()));
    }
    if kind.as_str().is_some_and(|k| *k == JsStr::from("command")) {
        return Ok(object(fields));
    }
    let unknown: Vec<JsValue> = keys(t).into_iter().filter(|k| *k != JsStr::from("kind") && *k != JsStr::from("statusMessage")).map(JsValue::String).collect();
    if !unknown.is_empty() {
        return manifest_fail(format!(
            "`transport` declares {} \u{2014} the ADDRESS and the ROUTE are not the wiring's to name: they are read from their single owners (`paths.httpEndpoint()` and `src/protocol-routes-pure.js`) and reach the plan as machine facts, so re-declaring one here is the very divergence this manifest removes",
            quote(&JsValue::Array(unknown))
        ));
    }
    Ok(object(fields))
}

/// A consumer's module path: POSIX, repo-relative, never climbing out.
pub fn check_module(spec: &JsValue) -> Result<JsStr, String> {
    let Some(m) = non_empty(spec.field("module")) else { return manifest_fail("a consumer has no `module`") };
    let text = m.to_utf8_lossy();
    if text.contains('\\') {
        return manifest_fail(format!("`{text}`: module paths are POSIX (`/`), never backslashes"));
    }
    let b = text.as_bytes();
    let drive = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    if drive || text.starts_with('/') || text.starts_with('~') {
        return manifest_fail(format!("`{text}`: module paths are REPO-RELATIVE, never absolute \u{2014} an absolute path in a tracked file publishes the operator's home"));
    }
    if text.split('/').any(|seg| seg == "..") {
        return manifest_fail(format!("`{text}`: a module path never climbs out of the repository"));
    }
    Ok(m.clone())
}

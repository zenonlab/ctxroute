//! Harness conformance (port of `src/harness-conformance.js`): from ONE real payload, which
//! capabilities this framework relies on are present, which are missing and what each absence
//! degrades. `incompatible` when a required one is missing, `degraded` when an optional one is,
//! else `supported`. The candidate keys name the path-looking parameters the profile does not
//! know yet, so a port adds them by measurement, never by guess.

use std::collections::BTreeSet;

use ctxroute_jstext::is_js_whitespace;
use ctxroute_jsvalue::{JsStr, JsValue, object};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

pub fn looks_like_path(v: &JsValue) -> bool {
    let Some(t) = v.as_str() else { return false };
    let u = t.units();
    u.len() >= 3 && !u.iter().any(|c| is_js_whitespace(*c)) && u.iter().any(|c| *c == u16::from(b'/') || *c == u16::from(b'\\'))
}

fn words(v: &JsValue) -> Vec<JsStr> {
    v.items().iter().filter_map(|w| w.as_str().cloned()).collect()
}

fn sorted(set: BTreeSet<Vec<u16>>) -> JsValue {
    JsValue::Array(set.into_iter().map(|u| JsValue::String(JsStr::from_units(u))).collect())
}

/// Path-looking string parameters under a key the profile does not declare, sorted.
pub fn candidate_keys(tool_input: &JsValue, profile: Option<&JsValue>) -> JsValue {
    let default = ctxroute_profile::harness_profile_value().field("DEFAULT_PROFILE").clone();
    let p = profile.unwrap_or(&default);
    let known: Vec<JsStr> = ["pathKeys", "commandKeys", "contentKeys"].iter().flat_map(|k| words(p.field(k))).collect();
    let mut out = BTreeSet::new();
    visit(tool_input, None, 0, &known, &mut out);
    sorted(out)
}

fn visit(v: &JsValue, key: Option<&JsStr>, depth: usize, known: &[JsStr], out: &mut BTreeSet<Vec<u16>>) {
    match v {
        JsValue::String(_) => {
            if let Some(k) = key.filter(|k| !k.is_empty() && !known.contains(k)) {
                if looks_like_path(v) {
                    out.insert(k.units().to_vec());
                }
            }
        }
        JsValue::Array(list) if depth < 20 => list.iter().for_each(|x| visit(x, key, depth + 1, known, out)),
        JsValue::Object(o) if depth < 20 => o.iter().for_each(|(k, x)| visit(x, Some(k), depth + 1, known, out)),
        _ => {}
    }
}

fn non_empty_text(v: &JsValue) -> bool {
    v.as_str().is_some_and(|t| !t.is_empty())
}

const OPTIONAL: [(&str, &str); 5] = [
    ("session_id", "once/smart cadence per PROCESS instead of per session (more frequent re-injections, never a loss)"),
    ("cwd", "the \"by current directory\" skill perimeter is MUTE (an `npm test` launched inside the project does not trigger its skill)"),
    ("transcript_path", "the canary (dead-man switch) answers `undecidable` \u{2014} the framework works but its death would be silent"),
    ("agent_id", "the sub-agents share the master's injection state (a `once` consumed by the master deprives the sub-agent), and no `role:` category is derived (a doc restricted to the main agent or to sub-agents reaches nobody)"),
    ("agent_type", "no `type:` category is derived for a sub-agent (a doc restricted to one agent type reaches nobody, a `-type:` exclusion excludes everyone \u{2014} fail-closed, never a leak)"),
];

/// `{ verdict, required, degradations, candidateKeys }`.
pub fn conformance(payload: &JsValue) -> JsValue {
    let empty = object(vec![]);
    let p = if ctxroute_jsops::truthy(payload) { payload } else { &empty };
    let input = p.field("tool_input");
    let required = vec![
        object(vec![("capability", s("tool_name")), ("present", JsValue::Bool(non_empty_text(p.field("tool_name")))), ("role", s("the `tool` trigger and the context of `exclude` \u{2014} without it, no source can target a gesture"))]),
        object(vec![("capability", s("tool_input")), ("present", JsValue::Bool(matches!(input, JsValue::Object(_) | JsValue::Array(_)))), ("role", s("the ENTIRE universe of matching (match/scope/exclude) \u{2014} without it, the framework is blind"))]),
    ];
    let degradations: Vec<JsValue> = OPTIONAL
        .iter()
        .filter(|(k, _)| !non_empty_text(p.field(k)))
        .map(|(k, d)| object(vec![("capability", s(k)), ("present", JsValue::Bool(false)), ("degradation", s(d))]))
        .collect();
    let missing_required = !non_empty_text(p.field("tool_name")) || !matches!(input, JsValue::Object(_) | JsValue::Array(_));
    let verdict = if missing_required { "incompatible" } else if degradations.is_empty() { "supported" } else { "degraded" };
    let input = if ctxroute_jsops::truthy(input) { input.clone() } else { object(vec![]) };
    object(vec![("verdict", s(verdict)), ("required", JsValue::Array(required)), ("degradations", JsValue::Array(degradations)), ("candidateKeys", candidate_keys(&input, None))])
}

fn mentions_context(at: &str) -> bool {
    let lower = at.to_ascii_lowercase();
    ["token", "context", "window"].iter().any(|w| lower.contains(w))
}

/// Dotted paths of finite numbers whose path names a token, context or window, sorted.
pub fn context_candidate_keys(payload: &JsValue) -> JsValue {
    fn walk(v: &JsValue, at: &str, depth: usize, out: &mut BTreeSet<Vec<u16>>) {
        match v {
            JsValue::Number(x) if x.is_finite() && mentions_context(at) => {
                out.insert(at.encode_utf16().collect());
            }
            JsValue::Object(o) if depth < 20 => o.iter().for_each(|(k, x)| {
                let k = k.to_utf8_lossy();
                walk(x, &if at.is_empty() { k } else { format!("{at}.{k}") }, depth + 1, out);
            }),
            _ => {}
        }
    }
    let mut out = BTreeSet::new();
    walk(payload, "", 0, &mut out);
    sorted(out)
}

/// `shareSupport(WRAP_UP, CHARS_PER_TOKEN)`: per harness of the wrapUp profile, whether the share
/// of the compaction window is KNOWN (a context sensor AND a measured characters/token ratio), and
/// what is missing. The pressure words (`cost.share`, `gap.share`, `tiers`) stay inert where it is
/// not: a NAMED degradation, never a guessed window.
pub fn share_support(wrap_up_profile: &JsValue, chars_per_token: &JsValue) -> JsValue {
    let rows = wrap_up_profile.as_object().map(|o| o.iter().collect::<Vec<_>>()).unwrap_or_default();
    JsValue::Array(
        rows.into_iter()
            .map(|(h, entry)| {
                let mut missing = Vec::new();
                if !matches!(entry.field("sensor"), JsValue::Object(_) | JsValue::Array(_)) {
                    missing.push(s("context sensor"));
                }
                let ratio = match chars_per_token {
                    JsValue::Object(o) => o.get(h).cloned(),
                    _ => None,
                };
                if !matches!(ratio, Some(JsValue::Number(r)) if r > 0.0) {
                    missing.push(s("characters/token ratio"));
                }
                object(vec![("harness", JsValue::String(h.clone())), ("known", JsValue::Bool(missing.is_empty())), ("missing", JsValue::Array(missing))])
            })
            .collect(),
    )
}

/// `[{ harness, supported, sensor }]` per harness of the wrapUp profile.
pub fn wrap_up_support(profile: &JsValue) -> JsValue {
    let rows = profile.as_object().map(|o| o.iter().collect::<Vec<_>>()).unwrap_or_default();
    JsValue::Array(
        rows.into_iter()
            .map(|(h, entry)| {
                let sensor = entry.field("sensor");
                let supported = matches!(sensor, JsValue::Object(_) | JsValue::Array(_));
                let text = if supported {
                    format!("{} ({})", ctxroute_jsops::to_js_string(sensor.field("kind")), ctxroute_jsops::to_js_string(sensor.field("event")))
                } else {
                    "none".into()
                };
                object(vec![("harness", JsValue::String(h.clone())), ("supported", JsValue::Bool(supported)), ("sensor", s(&text))])
            })
            .collect(),
    )
}

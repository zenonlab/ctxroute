//! `keys`: WHERE the operators look. A list with a `-name` ADJUSTS the default universe (minus
//! the removals, plus the bare names); a list of bare names REPLACES it. Per axis or shared.
//! And the cascade of the filters (`inheritFilters`): the entry wins whole, never a merge, except
//! `keys`, which composes (ADJUST + ADJUST concatenates, never resolves into a list).

use ctxroute_frontmatter::KEY_REMOVE;
use ctxroute_jsops::{prop, prop_value, to_js_string, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_profile::DEFAULT_PROFILE;

pub const AXES: [&str; 3] = ["match", "scope", "exclude"];

/// One `keys` declaration read for one axis.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyDecision {
    pub adjusted: bool,
    pub banned: Vec<JsStr>,
    pub additions: Vec<JsStr>,
    /// The declaration as written (any values).
    pub decl: Vec<JsValue>,
}

impl KeyDecision {
    /// May the operators see a value found under `key`? ADJUST: an addition, or neither banned nor
    /// a payload key; REPLACE: an addition only.
    pub fn guard(&self, key: Option<&JsStr>) -> bool {
        let added = key.is_some_and(|k| self.additions.contains(k));
        if !self.adjusted {
            return added;
        }
        let banned = key.is_some_and(|k| self.banned.contains(k));
        let payload = key.is_some_and(|k| DEFAULT_PROFILE.content_keys.iter().any(|c| k == &JsStr::from(*c)));
        added || (!banned && !payload)
    }
}

/// The decision of `keys` for `axis` (`None` reads the declaration itself, the JS `null` axis).
pub fn key_decision(keys: &JsValue, axis: Option<&str>) -> Option<KeyDecision> {
    let decl = match keys {
        JsValue::Object(_) => prop(keys, &JsStr::from(axis.unwrap_or("null"))),
        other => other.clone(),
    };
    let JsValue::Array(items) = decl else { return None };
    if items.is_empty() {
        return None;
    }
    let remove = JsStr::from(KEY_REMOVE);
    let (mut banned, mut additions) = (Vec::new(), Vec::new());
    for k in &items {
        let s = to_js_string(k);
        if s.starts_with(&remove) { banned.push(s.slice(remove.len() as i64, None)) } else { additions.push(s) }
    }
    Some(KeyDecision { adjusted: !banned.is_empty(), banned, additions, decl: items })
}

fn strings(list: Vec<JsStr>) -> JsValue {
    JsValue::Array(list.into_iter().map(JsValue::String).collect())
}

/// One axis: the entry over the category default.
pub fn compose_keys(entry: &JsValue, fallback: &JsValue) -> JsValue {
    let Some(e) = key_decision(entry, None) else { return fallback.clone() };
    if !e.adjusted {
        return entry.clone();
    }
    let Some(d) = key_decision(fallback, None) else { return entry.clone() };
    if d.adjusted {
        return JsValue::Array(d.decl.into_iter().chain(e.decl).collect());
    }
    strings(d.additions.into_iter().filter(|k| !e.banned.contains(k)).chain(e.additions).collect())
}

/// Every axis: both flat lists compose directly; otherwise axis by axis.
pub fn compose_keys_per_axis(entry: &JsValue, fallback: &JsValue) -> JsValue {
    if matches!(entry, JsValue::Undefined) {
        return fallback.clone();
    }
    if matches!(fallback, JsValue::Undefined) {
        return entry.clone();
    }
    if matches!(entry, JsValue::Array(_)) && matches!(fallback, JsValue::Array(_)) {
        return compose_keys(entry, fallback);
    }
    let side = |v: &JsValue, axis: &str| match v {
        JsValue::Array(_) => v.clone(),
        other if truthy(other) => prop(other, &JsStr::from(axis)),
        other => other.clone(),
    };
    let mut out = JsObject::new();
    for axis in AXES {
        let r = compose_keys(&side(entry, axis), &side(fallback, axis));
        if !matches!(r, JsValue::Undefined) {
            out.insert(axis.into(), r);
        }
    }
    if out.is_empty() { JsValue::Undefined } else { JsValue::Object(out) }
}

/// The filters an entry carries after the category's defaults: `keys` composed, `scope` and
/// `exclude` taken whole from the first stage that declares a non-empty list.
pub fn inherit_filters(entry: &JsValue, defaults: &JsValue) -> JsObject {
    let stage = |v: &JsValue| if truthy(v) && !matches!(v, JsValue::Array(_)) { v.clone() } else { JsValue::Object(JsObject::new()) };
    let (e, d) = (stage(entry), stage(defaults));
    let field = |v: &JsValue, k: &str| prop_value(v, &JsValue::from(k));
    let choose = |k: &str| [field(&e, k), field(&d, k)].into_iter().find(|v| v.as_array().is_some_and(|l| !l.is_empty()));
    let mut out = JsObject::new();
    out.insert("keys".into(), compose_keys_per_axis(&field(&e, "keys"), &field(&d, "keys")));
    for k in ["scope", "exclude"] {
        if let Some(v) = choose(k) {
            out.insert(k.into(), v);
        }
    }
    out
}

/// The keys a TRIGGER reads: the source's defaults narrowed by the `match` axis of `keys`.
pub fn trigger_keys(keys: &JsValue, defaults: &[JsStr]) -> Vec<JsStr> {
    let Some(d) = key_decision(keys, Some("match")) else { return defaults.to_vec() };
    if !d.adjusted {
        return d.additions;
    }
    defaults.iter().filter(|k| !d.banned.contains(k)).cloned().chain(d.additions).collect()
}

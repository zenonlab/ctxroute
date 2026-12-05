//! The per-scope state "which categories does THIS session carry?" (port of
//! `src/category-store-pure.js`). One state object per scope, loaded and saved by the caller;
//! this module only shapes it. WHO sets a session's categories is a policy, never decided here.

use ctxroute_jsvalue::{JsObject, JsStr, JsValue};

fn non_empty_strings(v: Option<&JsValue>) -> Vec<JsStr> {
    match v {
        Some(JsValue::Array(items)) => items.iter().filter_map(JsValue::as_str).filter(|s| !s.is_blank()).cloned().collect(),
        _ => Vec::new(),
    }
}

/// Categories declared for the scope this state belongs to; never a shared reference.
pub fn categories_of(state: &JsValue) -> Vec<JsStr> {
    match state {
        JsValue::Object(o) => non_empty_strings(o.get(&JsStr::from("categories"))),
        _ => Vec::new(),
    }
}

/// The state to persist for a new declaration: filtered, deduplicated in first-seen order;
/// an empty result is the EMPTY state `{}` (same convention as every per-scope state).
pub fn with_categories(categories: &JsValue) -> JsValue {
    let mut seen = std::collections::HashSet::new();
    let mut clean = non_empty_strings(Some(categories));
    clean.retain(|c| seen.insert(c.clone()));
    let mut out = JsObject::new();
    if !clean.is_empty() {
        out.insert(JsStr::from("categories"), JsValue::Array(clean.into_iter().map(JsValue::String).collect()));
    }
    JsValue::Object(out)
}

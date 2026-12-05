//! The JS shapes the wiring modules read and write, in one place: JSON quoting as a template
//! literal prints it, plain objects, own fields, and the two named-refusal prefixes.

use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{JsStr, JsValue};

/// `${v}`.
pub fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

pub fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

pub fn js(t: JsStr) -> JsValue {
    JsValue::String(t)
}

pub fn n(x: f64) -> JsValue {
    JsValue::Number(x)
}

/// `v && typeof v === 'object' && !Array.isArray(v)`.
pub fn is_plain(v: &JsValue) -> bool {
    matches!(v, JsValue::Object(_))
}

/// `v && typeof v === 'object'` (arrays included).
pub fn is_objectish(v: &JsValue) -> bool {
    matches!(v, JsValue::Object(_) | JsValue::Array(_))
}

/// `obj[key]` with a computed key (`String(key)`), on objects only.
pub fn field_at<'a>(v: &'a JsValue, key: &JsValue) -> &'a JsValue {
    match v {
        JsValue::Object(o) => o.get(&to_js_string(key)).unwrap_or(&JsValue::Undefined),
        _ => &JsValue::Undefined,
    }
}

/// `Object.prototype.hasOwnProperty.call(o, key)` on a plain object.
pub fn has_own(o: &JsValue, key: &JsValue) -> bool {
    matches!(o, JsValue::Object(m) if m.get(&to_js_string(key)).is_some())
}

/// A non-empty string, or `None`.
pub fn non_empty(v: &JsValue) -> Option<&JsStr> {
    v.as_str().filter(|t| !t.is_empty())
}

pub fn manifest_fail<T>(message: impl Into<String>) -> Result<T, String> {
    Err(format!("wiring manifest: {}", message.into()))
}

pub fn dialect_fail<T>(message: impl Into<String>) -> Result<T, String> {
    Err(format!("wiring dialect: {}", message.into()))
}

/// Object keys in JS order.
pub fn keys(v: &JsValue) -> Vec<JsStr> {
    v.as_object().map(|o| o.iter().map(|(k, _)| k.clone()).collect()).unwrap_or_default()
}

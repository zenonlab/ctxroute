//! The few JS shapes the wrap-up decision reads and writes, kept in one place so every module
//! speaks Node's exact semantics: a plain object, an integer in a range, `{ ...s, key: v }`.

use ctxroute_jsops::is_integer;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};

pub fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

pub fn n(x: f64) -> JsValue {
    JsValue::Number(x)
}

pub fn js(t: JsStr) -> JsValue {
    JsValue::String(t)
}

/// `v !== null && typeof v === 'object' && !Array.isArray(v)`.
pub fn is_plain(v: &JsValue) -> bool {
    matches!(v, JsValue::Object(_))
}

/// `isPlainObject(v) ? v : {}`, as an owned object.
pub fn plain_or_empty(v: &JsValue) -> JsObject {
    match v {
        JsValue::Object(o) => o.clone(),
        _ => JsObject::new(),
    }
}

/// `{ ...base, k1: v1, ... }`: an existing key keeps its position, a new one goes last.
pub fn spread_with(base: &JsObject, fields: Vec<(&str, JsValue)>) -> JsValue {
    let mut o = base.clone();
    fields.into_iter().for_each(|(k, v)| o.insert(k.into(), v));
    JsValue::Object(o)
}

/// `Number.isInteger(v) && v >= min && v <= max`.
pub fn int_in(v: &JsValue, min: f64, max: f64) -> bool {
    is_integer(v) && v.as_f64().is_some_and(|x| x >= min && x <= max)
}

/// `Number.isFinite(v)` (no coercion): the number, or `None`.
pub fn finite(v: &JsValue) -> Option<f64> {
    match v {
        JsValue::Number(x) if x.is_finite() => Some(*x),
        _ => None,
    }
}

pub fn is_true(v: &JsValue) -> bool {
    matches!(v, JsValue::Bool(true))
}

//! The ECMAScript operations the engine leans on, over JSON-shaped values: truthiness,
//! `String(v)`, `Number(v)`, `===`, SameValueZero (`includes`), `Number.isInteger` and a
//! property read `v[key]`.
//! WARNING (decision D18): only OWN data is modelled. A read reaching the prototype chain
//! (`constructor`, `__proto__`, a method name, then `.name` / `.length`) is `undefined` here,
//! and an object whose own keys shadow `toString` / `valueOf` converts as a plain object where
//! Node would throw or call nothing. The engine never names such a key; the differential pins
//! the modelled domain, the divergence is declared, never silent.
#![forbid(unsafe_code)]

mod collate;
mod number;

pub use collate::locale_compare;
pub use number::{plus_one, to_number};

use ctxroute_jsvalue::{JsStr, JsValue, number_to_string};

/// `!!v`.
pub fn truthy(v: &JsValue) -> bool {
    match v {
        JsValue::Undefined | JsValue::Null => false,
        JsValue::Bool(b) => *b,
        JsValue::Number(n) => *n != 0.0 && !n.is_nan(),
        JsValue::String(s) => !s.is_empty(),
        JsValue::Array(_) | JsValue::Object(_) => true,
    }
}

/// `String(v)` (an array joins its elements with ",", null and undefined as "").
pub fn to_js_string(v: &JsValue) -> JsStr {
    match v {
        JsValue::Undefined => "undefined".into(),
        JsValue::Null => "null".into(),
        JsValue::Bool(b) => if *b { "true" } else { "false" }.into(),
        JsValue::Number(n) => number_to_string(*n).into(),
        JsValue::String(s) => s.clone(),
        JsValue::Array(items) => join(items, &JsStr::from(",")),
        JsValue::Object(_) => "[object Object]".into(),
    }
}

/// `items.join(sep)`.
pub fn join(items: &[JsValue], sep: &JsStr) -> JsStr {
    let parts: Vec<JsStr> = items
        .iter()
        .map(|v| match v {
            JsValue::Undefined | JsValue::Null => JsStr::new(),
            other => to_js_string(other),
        })
        .collect();
    JsStr::join(&parts, sep)
}

/// `a === b`: objects and arrays are never equal (JSON never shares a reference).
pub fn strict_equals(a: &JsValue, b: &JsValue) -> bool {
    match (a, b) {
        (JsValue::Undefined, JsValue::Undefined) | (JsValue::Null, JsValue::Null) => true,
        (JsValue::Bool(x), JsValue::Bool(y)) => x == y,
        (JsValue::Number(x), JsValue::Number(y)) => x == y,
        (JsValue::String(x), JsValue::String(y)) => x == y,
        _ => false,
    }
}

/// SameValueZero, the equality of `Array.prototype.includes`.
pub fn same_value_zero(a: &JsValue, b: &JsValue) -> bool {
    match (a, b) {
        (JsValue::Number(x), JsValue::Number(y)) if x.is_nan() && y.is_nan() => true,
        _ => strict_equals(a, b),
    }
}

/// `list.includes(v)`.
pub fn includes(list: &[JsValue], v: &JsValue) -> bool {
    list.iter().any(|x| same_value_zero(x, v))
}

/// `Number.isInteger(v)`.
pub fn is_integer(v: &JsValue) -> bool {
    matches!(v, JsValue::Number(n) if n.is_finite() && n.trunc() == *n)
}

/// An index key: "0" or a digit string without a leading zero.
fn index_of_key(key: &JsStr) -> Option<usize> {
    let s = key.to_utf8_lossy();
    let canonical = s == "0" || (!s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit()));
    if canonical { s.parse().ok() } else { None }
}

/// `prop` WITHOUT the copy when the value lives inside `v` (an object key or an array index):
/// a `JsValue` owns its subtree, so `prop` on an object copies all of it, where V8 hands a
/// reference. Same answers as `prop` for every input (cells in tests/prop_ref.rs).
/// WARNING: hot read paths use this one; `prop` stays for the cases that need an owned value.
pub fn prop_ref<'a>(v: &'a JsValue, key: &JsStr) -> std::borrow::Cow<'a, JsValue> {
    use std::borrow::Cow;
    match v {
        JsValue::Object(o) => o.get(key).map_or(Cow::Owned(JsValue::Undefined), Cow::Borrowed),
        JsValue::Array(items) if key != &JsStr::from("length") => index_of_key(key).and_then(|i| items.get(i)).map_or(Cow::Owned(JsValue::Undefined), Cow::Borrowed),
        _ => Cow::Owned(prop(v, key)),
    }
}

/// `v[key]` over own data only (decision D18): object keys, array and string indexes and
/// `length`; everything else is undefined. Never throws: reading a key of null or undefined is
/// the CALLER's guard, exactly as in the engine.
pub fn prop(v: &JsValue, key: &JsStr) -> JsValue {
    let length = || key == &JsStr::from("length");
    match v {
        JsValue::Object(o) => o.get(key).cloned().unwrap_or(JsValue::Undefined),
        JsValue::Array(items) if length() => JsValue::Number(items.len() as f64),
        JsValue::Array(items) => index_of_key(key).and_then(|i| items.get(i)).cloned().unwrap_or(JsValue::Undefined),
        JsValue::String(s) if length() => JsValue::Number(s.len() as f64),
        JsValue::String(s) => index_of_key(key)
            .and_then(|i| s.units().get(i))
            .map_or(JsValue::Undefined, |u| JsValue::String(JsStr::from_units(vec![*u]))),
        _ => JsValue::Undefined,
    }
}

/// `v[key]` with a property key that is itself any value (`ToPropertyKey`).
pub fn prop_value(v: &JsValue, key: &JsValue) -> JsValue {
    prop(v, &to_js_string(key))
}

/// `Object.getOwnPropertyNames(Object.prototype)`: what `key in {...}` also sees on a plain
/// object (checked against Node by the differential, never trusted from memory).
pub const OBJECT_PROTOTYPE_KEYS: [&str; 12] = [
    "constructor", "__defineGetter__", "__defineSetter__", "hasOwnProperty", "__lookupGetter__", "__lookupSetter__", "isPrototypeOf",
    "propertyIsEnumerable", "toString", "valueOf", "__proto__", "toLocaleString",
];

/// `key in object` for a plain object: its own keys, then Object.prototype's.
pub fn in_plain_object(o: &ctxroute_jsvalue::JsObject, key: &JsStr) -> bool {
    o.get(key).is_some() || OBJECT_PROTOTYPE_KEYS.iter().any(|k| key == &JsStr::from(*k))
}
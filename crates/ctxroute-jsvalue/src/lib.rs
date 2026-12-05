//! JavaScript values as JSON sees them, and byte-exact `JSON.parse`, `JSON.stringify` and
//! `Number.prototype.toString` (decision D1: no serde_json, whose key order, number format and
//! surrogate handling differ from Node's).
//! WARNING: object key order is the JS own-key order: array-index keys first, ascending, then the
//! other keys in insertion order. A re-assigned key keeps its first position. Never sort keys.
#![forbid(unsafe_code)]

mod number;
mod object;
mod parse;
mod shape;
mod stringify;
mod syntax;

pub use ctxroute_jstext::JsStr;
pub use number::number_to_string;
pub use object::JsObject;
pub use parse::{ParseError, parse};
pub use stringify::{Indent, stringify};
pub use shape::{object, quote};
pub use syntax::syntax_message;

/// A value JSON can carry, plus `undefined` (which JSON.stringify drops or turns into `null`).
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String(JsStr),
    Array(Vec<JsValue>),
    Object(JsObject),
}

impl JsValue {
    /// `value[key]` on an object, None otherwise.
    pub fn get(&self, key: &str) -> Option<&JsValue> {
        match self {
            JsValue::Object(o) => o.get(&JsStr::from(key)),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&JsStr> {
        match self {
            JsValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsValue::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsValue]> {
        match self {
            JsValue::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&JsObject> {
        match self {
            JsValue::Object(o) => Some(o),
            _ => None,
        }
    }

    /// `typeof value`.
    pub fn type_of(&self) -> &'static str {
        match self {
            JsValue::Undefined => "undefined",
            JsValue::Null | JsValue::Array(_) | JsValue::Object(_) => "object",
            JsValue::Bool(_) => "boolean",
            JsValue::Number(_) => "number",
            JsValue::String(_) => "string",
        }
    }
}

impl From<&str> for JsValue {
    fn from(s: &str) -> Self {
        JsValue::String(JsStr::from(s))
    }
}

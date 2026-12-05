//! The three JS shapes every port writes, owned here ONCE: an object literal in key order,
//! `value[key]` that reads `undefined` when absent, and `${JSON.stringify(v)}` as a template
//! literal prints it (`undefined` becomes the word).
//! WARNING: a crate that redefines one of these locally is a copy that will drift; gate G16
//! refuses it.

use crate::{Indent, JsObject, JsStr, JsValue, stringify};

/// `{ k1: v1, k2: v2, ... }` in the given order (a repeated key keeps its first position).
pub fn object(fields: Vec<(&str, JsValue)>) -> JsValue {
    let mut o = JsObject::new();
    fields.into_iter().for_each(|(k, v)| o.insert(k.into(), v));
    JsValue::Object(o)
}

/// `${JSON.stringify(v)}`.
pub fn quote(v: &JsValue) -> String {
    stringify(v, Indent::None).unwrap_or_else(|| "undefined".into())
}

/// A number that may be unknown: `null` when it is. The ONE way an optional number becomes a value.
impl From<Option<f64>> for JsValue {
    fn from(n: Option<f64>) -> Self {
        n.map_or(JsValue::Null, JsValue::Number)
    }
}

impl JsValue {
    /// `value[key]` on an object, `undefined` otherwise.
    pub fn field(&self, key: &str) -> &JsValue {
        self.get(key).unwrap_or(&JsValue::Undefined)
    }

    /// `{ ...v }`: the own enumerable entries of a value as a fresh object, as JavaScript spreads
    /// it: an object's entries, an array's indices, a text's code units, nothing for the rest.
    /// The ONE spread: a hand-written `as_object().cloned()` loses the array and text cases.
    pub fn spread(&self) -> JsObject {
        let mut out = JsObject::new();
        match self {
            JsValue::Object(o) => return o.clone(),
            JsValue::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    out.insert(JsStr::from(i.to_string()), item.clone());
                }
            }
            JsValue::String(t) => {
                for (i, unit) in t.units().iter().enumerate() {
                    out.insert(JsStr::from(i.to_string()), JsValue::String(JsStr::from_units(vec![*unit])));
                }
            }
            _ => {}
        }
        out
    }

    /// The elements of an array, none for any other value: the ONE reading of "a list, or nothing".
    pub fn items(&self) -> &[JsValue] {
        self.as_array().unwrap_or(&[])
    }

    /// A list of texts as a JavaScript array: the ONE way names become a value.
    pub fn texts(names: &[JsStr]) -> JsValue {
        JsValue::Array(names.iter().cloned().map(JsValue::String).collect())
    }
}

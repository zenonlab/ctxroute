//! The tagged envelope shared with `oracle/serve.mjs` (see its header for the tags).
//! `$map` and `$set` stay tagged objects on the Rust side: `JsValue` has no Map or Set, and a
//! differential compares them structurally.

use ctxroute_jsvalue::{JsObject, JsStr, JsValue};

fn tagged(tag: &str, value: JsValue) -> JsValue {
    let mut o = JsObject::new();
    o.insert(JsStr::from(tag), value);
    JsValue::Object(o)
}

pub fn encode(v: &JsValue) -> JsValue {
    match v {
        JsValue::Undefined => tagged("$u", JsValue::Number(1.0)),
        JsValue::Number(n) if n.is_nan() => tagged("$n", JsValue::from("NaN")),
        JsValue::Number(n) if n.is_infinite() => tagged("$n", JsValue::from(if *n > 0.0 { "Infinity" } else { "-Infinity" })),
        JsValue::Number(n) if *n == 0.0 && n.is_sign_negative() => tagged("$n", JsValue::from("-0")),
        JsValue::Array(items) => JsValue::Array(items.iter().map(encode).collect()),
        JsValue::Object(o) => {
            let dollar = o.iter().any(|(k, _)| k.units().first() == Some(&u16::from(b'$')));
            if dollar {
                let pairs = o.iter().map(|(k, x)| JsValue::Array(vec![JsValue::String(k.clone()), encode(x)])).collect();
                tagged("$obj", JsValue::Array(pairs))
            } else {
                let mut out = JsObject::new();
                o.iter().for_each(|(k, x)| out.insert(k.clone(), encode(x)));
                JsValue::Object(out)
            }
        }
        other => other.clone(),
    }
}

pub fn decode(v: &JsValue) -> JsValue {
    match v {
        JsValue::Array(items) => JsValue::Array(items.iter().map(decode).collect()),
        JsValue::Object(o) => {
            if o.get(&JsStr::from("$u")).is_some() {
                return JsValue::Undefined;
            }
            if let Some(JsValue::String(n)) = o.get(&JsStr::from("$n")) {
                return JsValue::Number(match n.to_utf8_lossy().as_str() {
                    "NaN" => f64::NAN,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    _ => -0.0,
                });
            }
            if let Some(JsValue::Array(pairs)) = o.get(&JsStr::from("$obj")) {
                let mut out = JsObject::new();
                for p in pairs {
                    if let (Some(JsValue::String(k)), Some(x)) = (p.as_array().and_then(|a| a.first()), p.as_array().and_then(|a| a.get(1))) {
                        out.insert(k.clone(), decode(x));
                    }
                }
                return JsValue::Object(out);
            }
            let mut out = JsObject::new();
            o.iter().for_each(|(k, x)| out.insert(k.clone(), decode(x)));
            JsValue::Object(out)
        }
        other => other.clone(),
    }
}

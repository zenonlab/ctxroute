//! The input guards every per-invocation table shares: a non-empty string id, an integer, a
//! ceiling that falls back to its default when it is not a positive integer.

use ctxroute_jsops::is_integer;
use ctxroute_jsvalue::{JsStr, JsValue};

/// `typeof v === 'string' && v !== ''`.
pub fn id(v: &JsValue) -> Option<&JsStr> {
    match v {
        JsValue::String(s) if !s.is_empty() => Some(s),
        _ => None,
    }
}

/// `Number.isInteger(v) ? v : None`.
pub fn int(v: &JsValue) -> Option<f64> {
    if is_integer(v) { v.as_f64() } else { None }
}

/// `Number.isInteger(max) && max > 0 ? max : default`.
pub fn cap(max: &JsValue, default: usize) -> usize {
    int(max).filter(|m| *m > 0.0).map_or(default, |m| if m >= usize::MAX as f64 { usize::MAX } else { m as usize })
}

//! The daemon's lifecycle vocabulary and predicates (port of `src/lifecycle-log-pure.js`):
//! EVENTS only, never a heartbeat nor a line per request; anything outside the closed list
//! renders nothing and costs zero bytes.

use ctxroute_jsops::to_number;
use ctxroute_jsvalue::{JsStr, JsValue, object};

use crate::settings::{at, format_record};

pub const EVENTS: [&str; 11] = ["start", "loop-block", "stale-code-exit", "code-unchanged", "watch-lost", "signal-exit", "idle-exit", "lane-degraded", "bind-refused", "serve-stall", "socket-cut"];
pub const STALL_MS: f64 = 1000.0;
pub const LOOP_BLOCK_MS: f64 = 100.0;

fn reached(value: &JsValue, threshold: &JsValue, default_ms: f64) -> bool {
    let limit = if matches!(threshold, JsValue::Undefined) { default_ms } else { to_number(threshold) };
    let v = to_number(value);
    limit > 0.0 && v.is_finite() && v >= limit
}

pub fn is_stall(input: &JsValue) -> bool {
    reached(&at(input, "elapsedMs"), &at(input, "thresholdMs"), STALL_MS)
}

pub fn is_loop_block(input: &JsValue) -> bool {
    reached(&at(input, "loopMaxMs"), &at(input, "thresholdMs"), LOOP_BLOCK_MS)
}

/// `Math.round(x)`: the nearest integer, halves toward +Infinity, `-0` kept for (-0.5, -0].
pub fn js_round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x.is_sign_negative() { -0.0 } else { r }
}

/// Nanoseconds as whole milliseconds, or `None` when no sample was taken or the value is not a
/// finite number.
pub fn loop_field_ms(nanos: &JsValue, sample_count: &JsValue) -> Option<f64> {
    let n = to_number(sample_count);
    if !n.is_finite() || n <= 0.0 {
        return None;
    }
    let v = to_number(nanos);
    v.is_finite().then(|| js_round(v / 1e6))
}

pub fn events_value() -> JsValue {
    JsValue::Array(EVENTS.iter().map(|e| JsValue::from(*e)).collect())
}

pub fn format_event(input: &JsValue) -> Option<JsStr> {
    format_record(&object(vec![("at", at(input, "at")), ("event", at(input, "event")), ("fields", at(input, "fields")), ("vocabulary", events_value())]))
}

pub fn rendezvous_refusal(err: &JsValue, pid: &JsValue) -> JsValue {
    object(vec![("lane", JsValue::from("rendezvous")), ("code", at(err, "code")), ("branch", at(err, "rendezvous")), ("unlinkCode", at(err, "unlinkCode")), ("pid", pid.clone())])
}

/// What a cut socket left behind, or `None` when it left nothing (a clean close).
pub fn socket_cut(input: &JsValue) -> Option<JsValue> {
    let in_flight = to_number(&at(input, "requests")) > to_number(&at(input, "answered"));
    let unread = to_number(&at(input, "unreadBytes"));
    let unread_bytes = if unread > 0.0 { JsValue::Number(unread) } else { JsValue::Null };
    let text_or_null = |v: JsValue| if v.as_str().is_some_and(|t| !t.is_empty()) { v } else { JsValue::Null };
    let error_code = text_or_null(at(input, "errorCode"));
    let threw = text_or_null(at(input, "threw"));
    if !in_flight && [&unread_bytes, &error_code, &threw].iter().all(|v| matches!(v, JsValue::Null)) {
        return None;
    }
    Some(object(vec![("inFlight", JsValue::Bool(in_flight)), ("unreadBytes", unread_bytes), ("errorCode", error_code), ("threw", threw)]))
}

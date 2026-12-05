//! The context measure and when it makes an end of turn DUE (ports of `observationOf`,
//! `withObservation`, `isDue`, `sensorSilent`, `sensorSilenceNotice`). The core reads ONE
//! normalised observation `{ tokens, window, percent }` and no harness name.

use ctxroute_jsops::{is_integer, to_js_string};
use ctxroute_jsvalue::JsValue;

use crate::js::{finite, is_plain, is_true, n, plain_or_empty, spread_with};
use ctxroute_jsvalue::{object};

pub const SILENT_SENSOR_TURNS: f64 = 3.0;

/// `{ tokens, window, percent }`, or `null` when nothing usable was measured.
pub fn observation_of(raw: &JsValue) -> JsValue {
    if !is_plain(raw) {
        return JsValue::Null;
    }
    let Some(window) = finite(raw.field("window")).filter(|w| *w > 0.0) else { return JsValue::Null };
    let tokens = finite(raw.field("tokens")).filter(|t| *t >= 0.0);
    let tokens_v = tokens.map_or(JsValue::Null, n);
    if let Some(p) = finite(raw.field("percent")).filter(|p| *p >= 0.0) {
        return object(vec![("tokens", tokens_v), ("window", n(window)), ("percent", n(p.floor()))]);
    }
    match tokens {
        None => JsValue::Null,
        Some(t) => object(vec![("tokens", tokens_v), ("window", n(window)), ("percent", n((t * 100.0 / window).floor()))]),
    }
}

pub fn with_observation(state: &JsValue, observation: &JsValue) -> JsValue {
    spread_with(&plain_or_empty(state), vec![("observation", observation.clone())])
}

fn enabled(settings: &JsValue) -> bool {
    is_true(settings.field("enabled"))
}

pub fn is_due(settings: &JsValue, state: &JsValue) -> bool {
    if !enabled(settings) {
        return false;
    }
    let st = JsValue::Object(plain_or_empty(state));
    if is_true(st.field("settled")) {
        return false;
    }
    let o = observation_of(st.field("observation"));
    let percent = o.field("percent").as_f64();
    let at = settings.field("atPercent");
    matches!((percent, at), (Some(p), JsValue::Number(a)) if p >= *a)
}

pub fn sensor_silent(settings: &JsValue, state: &JsValue, turns: &JsValue) -> bool {
    if !enabled(settings) {
        return false;
    }
    let st = JsValue::Object(plain_or_empty(state));
    if is_true(st.field("sensorSilenceSaid")) || !matches!(observation_of(st.field("observation")), JsValue::Null) {
        return false;
    }
    is_integer(turns) && turns.as_f64().is_some_and(|t| t >= SILENT_SENSOR_TURNS)
}

pub fn sensor_silence_notice(turns: &JsValue) -> String {
    format!(
        "ctxroute wrapUp: the option is on, but no context measure has arrived in {} turns, so it cannot fire. Its sensor is missing or no longer reports: `node tools/doctor.js --harness <payload.json>` names the sensor this harness needs.",
        to_js_string(turns)
    )
}

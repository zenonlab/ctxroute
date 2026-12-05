//! The volume count of one context (store `cost-`, Node's `readMeter` and its writes in
//! `src/pretool-core.js`): what was delivered since the last compaction, and the compaction
//! window in characters that the pressure words read their share against.
//! WARNING: the record is PROPAGATED, never rebuilt: `chars` is set on the record read under the
//! same lock, so every other writer's key survives (`{ ...record, chars }`).
//! WARNING: an UNKNOWN WINDOW IS UNKNOWN: no sensor record or no measured ratio gives None, never
//! a default window nor a guessed ratio (a wrong one would move every tier of every agent).

use ctxroute_jsops::{prop, to_number};
use ctxroute_jsvalue::JsValue;
use ctxroute_store::resolve::Resolved;

use crate::options::{COST_PREFIX, WRAP_UP_PREFIX};

/// What the count read before the action: the context's volume, the window in characters
/// (None when unknown) and the record itself, propagated on write.
pub(crate) struct MeterRead {
    pub(crate) session: f64,
    pub(crate) window: Option<f64>,
    record: JsValue,
}

/// `{ ...record, chars }`: the other writers' keys survive, `chars` keeps its position.
fn with_chars(record: &JsValue, chars: f64) -> JsValue {
    let mut out = record.spread();
    out.insert("chars".into(), JsValue::Number(chars));
    JsValue::Object(out)
}

/// `Number(record.chars) || 0`.
fn chars_of(record: &JsValue) -> f64 {
    let n = to_number(&prop(record, &"chars".into()));
    if n.is_nan() || n == 0.0 { 0.0 } else { n }
}

/// The window = the wrap-up sensor's last observed wall (`observation.window`, tokens) times the
/// harness's measured characters per token.
fn window_of(st: &Resolved, session: &JsValue, chars_per_token: Option<f64>) -> Option<f64> {
    let observation = prop(&st.load_state(WRAP_UP_PREFIX, session), &"observation".into());
    match (prop(&observation, &"window".into()), chars_per_token) {
        (JsValue::Number(w), Some(ratio)) if w > 0.0 && ratio > 0.0 => Some(w * ratio),
        _ => None,
    }
}

/// Reads the count of `session` (Node's `readMeter`).
pub(crate) fn read(st: &Resolved, session: &JsValue, chars_per_token: Option<f64>) -> MeterRead {
    let record = st.load_state(COST_PREFIX, session);
    MeterRead { session: chars_of(&record), window: window_of(st, session, chars_per_token), record }
}

/// Under the lock that read `read`: the count becomes `read.session + delivered`.
pub(crate) fn add(st: &Resolved, session: &JsValue, read: &MeterRead, delivered: f64) {
    st.save_state(COST_PREFIX, session, &with_chars(&read.record, read.session + delivered));
}

/// A count taken under the doc lock (`cost-` is `lock: 'doc'`), the record re-read under it: the
/// lock-less path of the gate and the session docs. False when the lock refused: the caller
/// names the loss (`cost-lost`), never a silence.
pub fn add_locked(st: &Resolved, lock_dir: &std::path::Path, session: &JsValue, delivered: f64, opts: &ctxroute_lock::Options) -> bool {
    let counted = st.with_lock(
        lock_dir,
        || {
            let record = st.load_state(COST_PREFIX, session);
            st.save_state(COST_PREFIX, session, &with_chars(&record, chars_of(&record) + delivered));
            true
        },
        opts,
    );
    counted == Some(true)
}

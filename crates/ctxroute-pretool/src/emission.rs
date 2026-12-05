//! The layer every emitter goes through (port of `src/emission-core.js`): fresh segments are
//! put behind what already waits in the agent's queue, the whole is split into frames, what did
//! not go out is written back, and the caller receives its frame. No emitter composes its own
//! output: a writer of context that bypasses this layer spills silently past one frame.
//! WARNING: `emit` is called UNDER LOCK; a caller that could not take it degrades to `split`
//! (fresh only, queue intact), never writes without the lock.
//! The queue is SHARED by every emitter (one `remainder-` prefix per agent scope): it is what lets
//! the session gate's leftover drain on the first tool call.
//! The emission counter is the canary's denominator: our own data, never the harness transcript
//! (Codex documents its format as unstable); it moves only when content really leaves.

use ctxroute_budget::{Plan, Segment};
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsValue, object};
use ctxroute_store::resolve::Resolved;

pub const REMAINDER_PREFIX: &str = "remainder-";

/// `loadQueue(scopeId, st)`: the waiting segments, `[]` when the state has none.
pub fn load_queue(scope: &JsValue, st: &Resolved) -> Vec<Segment> {
    match prop(&st.load_state(REMAINDER_PREFIX, scope), &"segments".into()) {
        JsValue::Array(list) => list.iter().map(Segment::from_value).collect(),
        _ => Vec::new(),
    }
}

/// `emissionCount(scopeId, st)`: a positive integer, else 0.
pub fn emission_count(scope: &JsValue, st: &Resolved) -> f64 {
    match prop(&st.load_state(REMAINDER_PREFIX, scope), &"emissions".into()) {
        JsValue::Number(n) if n.fract() == 0.0 && n.is_finite() && n > 0.0 => n,
        _ => 0.0,
    }
}

/// `split(segments, budgetMax, nbFrames)`: the pure split alone, queue untouched (replays of a
/// memoised plan, degraded paths).
pub fn split(segments: &[Segment], budget_max: f64, nb_frames: f64) -> Vec<Plan> {
    ctxroute_budget::plan_frames(segments, budget_max, nb_frames)
}

/// What `emit` hands back: the real input of the split (to memoise), every frame, and the
/// frame of the requested index (`None` when that index does not exist).
pub struct Emitted {
    pub segments: Vec<Segment>,
    pub frames: Vec<Plan>,
    pub plan: Option<Plan>,
}

/// `emit({fresh, budgetMax, nbFrames, index, scopeId, store, carried})`.
pub fn emit(fresh: &[Segment], budget_max: f64, nb_frames: f64, index: f64, scope: &JsValue, st: &Resolved, carried: &[Segment]) -> Emitted {
    let mut inherited = load_queue(scope, st);
    inherited.extend_from_slice(carried);
    let segments = ctxroute_budget::order_segments(&inherited, fresh);
    let frames = split(&segments, budget_max, nb_frames);
    let emissions = emission_count(scope, st) + if segments.is_empty() { 0.0 } else { 1.0 };
    let deferred = frames.last().map_or_else(Vec::new, |p| p.deferred.iter().map(Segment::to_value).collect());
    st.save_state(REMAINDER_PREFIX, scope, &object(vec![("segments", JsValue::Array(deferred)), ("emissions", JsValue::Number(emissions))]));
    // `frames[index - 1]`: only an integer index from 1 to the frame count names a frame.
    let plan = (index.fract() == 0.0 && index >= 1.0 && index <= frames.len() as f64).then(|| frames[index as usize - 1].clone());
    Emitted { segments, frames, plan }
}

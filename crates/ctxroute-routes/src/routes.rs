//! The daemon's three store routes (ports of `purgeRoute`, `turnRoute` and `emitRoute` of
//! `src/hooks/http-server.js`): each takes the SAME lock a spawned hook takes for that key, so a
//! hook deciding locally and the daemon never interleave inside one decision.
//! WARNING: a lock that cannot be taken is a silence (`{}` or a count left out), never a write
//! made without it.

use ctxroute_budget::Segment;
use ctxroute_journal::ErrorInfo;
use ctxroute_jsvalue::{JsValue, object};
use ctxroute_paths::runtime::Host;
use ctxroute_store::resolve::{Resolved, doc_lock_dir, lock_dir_for_key, turn_lock_dir};

/// `NO_OUTPUT`: the empty answer.
pub fn no_output() -> JsValue {
    object(vec![])
}

#[track_caller]
fn fail(error: String) -> ErrorInfo {
    ErrorInfo::here(error)
}

/// `purgeRoute(data, store)`: the keys grouped by their lock, in first-seen order.
pub fn purge(h: &Host, data: &JsValue, store: &Resolved) -> Result<JsValue, ErrorInfo> {
    let keys = data.field("keys").items();
    let mut groups: Vec<(std::path::PathBuf, Vec<String>)> = Vec::new();
    for k in keys {
        let Some(k) = k.as_str().filter(|k| !k.is_empty()) else { continue };
        let k = k.to_utf8_lossy();
        let lock = lock_dir_for_key(h, &k).map_err(fail)?;
        match groups.iter_mut().find(|(l, _)| *l == lock) {
            Some((_, list)) => list.push(k),
            None => groups.push((lock, vec![k])),
        }
    }
    let mut purged = 0usize;
    for (lock, group) in &groups {
        if let Some(n) = store.with_lock(lock, || group.iter().map(|k| store.purge(k)).sum::<usize>(), &ctxroute_lock::Options::default()) {
            purged += n;
        }
    }
    Ok(object(vec![("purged", JsValue::Number(purged as f64))]))
}

/// `turnRoute(data, store)`: one more turn for the scope, under the turn lock.
pub fn turn(h: &Host, data: &JsValue, store: &Resolved) -> Result<JsValue, ErrorInfo> {
    let text = |k: &str| data.field(k).as_str().filter(|s| !s.is_empty()).cloned();
    let (Some(prefix), Some(scope)) = (text("prefix"), text("scope")) else { return Ok(no_output()) };
    let scope = JsValue::String(scope);
    let lock = turn_lock_dir(h, &scope).map_err(fail)?;
    let prefix = prefix.to_utf8_lossy();
    Ok(match store.with_lock(&lock, || ctxroute_store::turn::bump(store, &prefix, &scope), &ctxroute_lock::Options::default()) {
        Some(n) => object(vec![("turns", JsValue::Number(n))]),
        None => no_output(),
    })
}

fn integer_at_least_one(v: &JsValue) -> Option<f64> {
    v.as_f64().filter(|n| n.is_finite() && n.fract() == 0.0 && *n >= 1.0)
}

/// `emitRoute(data, store)`: the frame of `index` out of the scope's emission queue.
pub fn emit(h: &Host, data: &JsValue, store: &Resolved) -> Result<JsValue, ErrorInfo> {
    let fresh: Vec<Segment> = data.field("fresh").items().iter().map(Segment::from_value).collect();
    let budget_max = data.field("budgetMax").as_f64().filter(|b| b.is_finite() && *b > 0.0).unwrap_or(f64::INFINITY);
    let nb_frames = integer_at_least_one(data.field("nbFrames")).unwrap_or(1.0);
    let index = integer_at_least_one(data.field("index")).unwrap_or(1.0);
    let Some(scope) = data.field("scopeId").as_str().filter(|s| !s.is_empty()).cloned() else { return Ok(no_output()) };
    let scope = JsValue::String(scope);
    let lock = doc_lock_dir(h, &scope).map_err(fail)?;
    let r = store.with_lock(&lock, || ctxroute_pretool::emission::emit(&fresh, budget_max, nb_frames, index, &scope, store, &[]), &ctxroute_lock::Options::default());
    let plan = r.and_then(|e| e.plan).map_or(JsValue::Null, |p| p.to_value());
    Ok(object(vec![("plan", plan)]))
}

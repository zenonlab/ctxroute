//! The serving pool (port of `src/worker-pool-pure.js`): `workers` (0..=8 or `auto` = half the
//! cores, at most the listeners), the round-robin assignment of sockets to threads, the least
//! loaded thread. Every refusal is NAMED: a pool of a size nobody declared is a pool nobody can
//! reason about, so nothing is clamped.

use ctxroute_jsops::is_integer;
use ctxroute_jsvalue::JsValue;
use ctxroute_jsvalue::{quote};

pub const NONE: usize = 0;
pub const MAX_WORKERS: usize = 8;

fn whole(v: &JsValue) -> Option<f64> {
    if is_integer(v) { v.as_f64() } else { None }
}

pub fn resolve_auto(cores: &JsValue, listeners: &JsValue) -> usize {
    let half = match whole(cores) {
        Some(c) if c >= 1.0 => ((c / 2.0).floor() as usize).clamp(1, MAX_WORKERS),
        _ => 1,
    };
    match whole(listeners) {
        Some(l) if l >= 1.0 => half.min(l as usize).max(1),
        _ => half,
    }
}

/// `{ size, refusal }`.
pub fn pool_size(declared: &JsValue, cores: &JsValue, listeners: &JsValue) -> (usize, Option<String>) {
    match declared {
        JsValue::Undefined | JsValue::Null => return (NONE, None),
        JsValue::String(s) if s.to_utf8_lossy() == "auto" => return (resolve_auto(cores, listeners), None),
        _ => {}
    }
    if let Some(n) = whole(declared).filter(|n| *n >= 0.0) {
        if n > MAX_WORKERS as f64 {
            return (
                NONE,
                Some(format!(
                    "`workers` is {}, above the ceiling of {MAX_WORKERS}. Every worker is a V8 isolate holding its own copy of the corpus, and this daemon shares its machine with the agents it serves. Declare a number in 0..{MAX_WORKERS}, or `auto`.",
                    quote(declared)
                )),
            );
        }
        return (n as usize, None);
    }
    (
        NONE,
        Some(format!(
            "`workers` must be an integer in 0..{MAX_WORKERS} or the word \"auto\" (nginx's convention), received {}. Nothing is assumed: a pool the operator did not declare would change production in silence.",
            quote(declared)
        )),
    )
}

/// Sockets dealt round-robin to the threads: `assignment[t]` = the sockets thread `t` accepts on.
pub fn assign_sockets(listeners: &JsValue, workers: &JsValue) -> Result<Vec<Vec<usize>>, String> {
    let Some(l) = whole(listeners).filter(|l| *l >= 1.0) else {
        return Err(format!("`http.listeners` must be a positive integer, received {}.", quote(listeners)));
    };
    let Some(w) = whole(workers).filter(|w| *w >= 1.0) else {
        return Err(format!(
            "the pool size must be a positive integer here, received {}. A pool of zero is decided by `poolSize`, never by this distribution.",
            quote(workers)
        ));
    };
    if w > l {
        return Err(format!(
            "`workers` is {} but only {} socket(s) are declared. A thread with no socket has nothing to accept \u{2014} it would cost a V8 isolate and its heap for nothing. Declare `http.listeners` >= {}, or lower `workers`. Nothing is clamped: a pool of a size you did not declare is a pool you cannot reason about.",
            quote(workers),
            quote(listeners),
            quote(workers)
        ));
    }
    let (l, w) = (l as usize, w as usize);
    let mut assignment = vec![Vec::new(); w];
    (0..l).for_each(|socket| assignment[socket % w].push(socket));
    Ok(assignment)
}

/// The least loaded thread (first on a tie); `None` when no load is usable.
pub fn next_worker(loads: &JsValue) -> Option<usize> {
    let list = loads.as_array()?;
    let mut best: Option<(usize, f64)> = None;
    for (i, load) in list.iter().enumerate() {
        let Some(l) = whole(load).filter(|l| *l >= 0.0) else { continue };
        if best.is_none_or(|(_, b)| l < b) {
            best = Some((i, l));
        }
    }
    best.map(|(i, _)| i)
}

pub fn may_offload(size: &JsValue, invocation: &JsValue, already_collected: &JsValue) -> bool {
    whole(size).is_some_and(|s| s >= 1.0) && matches!(invocation, JsValue::String(s) if !s.is_empty()) && !matches!(already_collected, JsValue::Bool(true))
}

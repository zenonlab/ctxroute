//! Chunk ids (`doc#j/m`): the base doc of an id, its chunk part, the badge suffix, and the order
//! of a queue (pending first, then fresh segments whose doc is not already queued).

use crate::{Segment, cat, num, s};
use ctxroute_jsvalue::{JsStr, JsValue};

/// The doc an id belongs to: everything before the first `#`.
pub fn base_id(id: &JsStr) -> JsStr {
    match id.index_of(&s("#"), 0) {
        -1 => id.clone(),
        i => id.slice(0, Some(i)),
    }
}

fn digits(t: &JsStr) -> Option<f64> {
    (!t.is_empty() && t.units().iter().all(|u| (48..=57).contains(u))).then(|| t.to_utf8_lossy().parse().unwrap_or(f64::INFINITY))
}

/// `{j, m}` of an id ending in `#<digits>/<digits>`, else None (a non-string id included).
pub fn chunk_part(id: &JsValue) -> Option<(f64, f64)> {
    let id = id.as_str()?;
    let i = id.last_index_of(&s("#"));
    if i == -1 {
        return None;
    }
    let tail = id.slice(i + 1, None);
    let parts = tail.split(&s("/"));
    match parts.as_slice() {
        [j, m] => Some((digits(j)?, digits(m)?)),
        _ => None,
    }
}

/// ` (chunk j/m, ...)` (parts joined by a middle dot) for the chunked ids, one per doc, or empty.
pub fn chunk_suffix(emitted: &[JsValue]) -> JsStr {
    let mut seen: Vec<JsStr> = Vec::new();
    let mut parts: Vec<JsStr> = Vec::new();
    for id in emitted {
        let Some((j, m)) = chunk_part(id) else { continue };
        let base = base_id(id.as_str().expect("chunk ids are strings"));
        if seen.contains(&base) {
            continue;
        }
        seen.push(base);
        parts.push(cat(&[&num(j), &s("/"), &num(m)]));
    }
    if parts.is_empty() {
        return JsStr::new();
    }
    cat(&[&s(" (chunk "), &JsStr::join(&parts, &s(" \u{b7} ")), &s(")")])
}

/// The queue first, then each fresh segment whose doc the queue does not already hold.
pub fn order_segments(pending: &[Segment], fresh: &[Segment]) -> Vec<Segment> {
    let queued: Vec<JsStr> = pending.iter().map(|x| base_id(&x.id)).collect();
    pending.iter().cloned().chain(fresh.iter().filter(|x| !queued.contains(&base_id(&x.id))).cloned()).collect()
}

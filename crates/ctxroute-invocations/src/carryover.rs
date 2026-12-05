//! Carryover (port of `src/carryover-pure.js`): an invocation whose frames did not all arrive
//! leaves segments owed; the NEXT invocation of the same scope harvests them and carries them
//! itself. Ownership MOVES (an entry is harvested once), never shared.
//! WARNING: `mark_harvested` rewrites an entry IN PLACE (`Map.set` on an existing key keeps its
//! position); moving it to the end would change which invocation the ceiling evicts.

use crate::guard::{cap, id, int};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lru::Lru;

pub const MAX_INVOCATIONS: usize = 4096;

#[derive(Clone, Debug, PartialEq)]
pub struct Carried {
    pub scope_id: JsStr,
    pub served: f64,
    pub nb_frames: f64,
    pub harvested: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Carryover {
    pub entries: Lru<JsStr, Carried>,
}

impl Carryover {
    fn bound(&mut self, max: &JsValue) {
        let ceiling = cap(max, MAX_INVOCATIONS);
        while self.entries.len() > ceiling {
            self.entries.pop_oldest();
        }
    }

    /// Records a served frame (the highest index wins; harvested stays harvested).
    pub fn observe(&mut self, scope: &JsValue, invocation: &JsValue, served_index: &JsValue, nb_frames: &JsValue, max: &JsValue) {
        let (Some(scope_id), Some(key)) = (id(scope), id(invocation)) else { return };
        let Some(index) = int(served_index).filter(|i| *i >= 1.0) else { return };
        let Some(nb) = int(nb_frames).filter(|n| *n >= 2.0) else { return };
        let previous = self.entries.remove(key);
        let served = previous.as_ref().map_or(index, |p| p.served.max(index));
        let harvested = previous.is_some_and(|p| p.harvested);
        self.entries.set(key.clone(), Carried { scope_id: scope_id.clone(), served, nb_frames: nb, harvested });
        self.bound(max);
    }

    pub fn is_harvested(&self, invocation: &JsStr) -> bool {
        self.entries.get(invocation).is_some_and(|e| e.harvested)
    }

    /// The other unfinished, unharvested invocations of this scope: `(id, frames served)`.
    pub fn pending_for(&self, scope: &JsStr, current: &JsStr) -> Vec<(JsStr, f64)> {
        self.entries
            .iter()
            .filter(|(k, e)| *k != current && e.scope_id == *scope && !e.harvested && e.served < e.nb_frames)
            .map(|(k, e)| (k.clone(), e.served))
            .collect()
    }

    pub fn mark_harvested(&mut self, invocation: &JsStr) {
        if let Some(e) = self.entries.get_mut(invocation) {
            e.harvested = true;
        }
    }

    /// A lane that answered the whole invocation at once takes it over: its frames serve nothing.
    pub fn take_over(&mut self, scope: &JsValue, invocation: &JsValue, max: &JsValue) {
        let (Some(scope_id), Some(key)) = (id(scope), id(invocation)) else { return };
        self.entries.set(key.clone(), Carried { scope_id: scope_id.clone(), served: 1.0, nb_frames: 1.0, harvested: true });
        self.bound(max);
    }
}

/// The segments of the frames not served yet, in order (`frames[served..]`, flattened).
pub fn unserved(frames: &JsValue, served_frames: &JsValue) -> Vec<JsValue> {
    let Some(list) = frames.as_array() else { return Vec::new() };
    let Some(served) = int(served_frames).filter(|s| *s >= 0.0) else { return Vec::new() };
    let from = if served >= list.len() as f64 { list.len() } else { served as usize };
    list[from..]
        .iter()
        .filter(|f| !matches!(f, JsValue::Null | JsValue::Undefined))
        .filter_map(|f| f.get("segments").and_then(JsValue::as_array))
        .flat_map(|segs| segs.iter().cloned())
        .collect()
}

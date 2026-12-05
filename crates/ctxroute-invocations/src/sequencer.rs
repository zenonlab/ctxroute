//! Frame sequencer (port of `src/frame-sequencer-pure.js`): the daemon numbers the frames of one
//! invocation itself, in arrival order, instead of trusting the frame index each declaration
//! carries (the harness runs them in parallel, in no promised order). Past the last frame the
//! entry is forgotten; the table is bounded, oldest first.

use crate::guard::{cap, id, int};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lru::Lru;

pub const MAX_INVOCATIONS: usize = 4096;

#[derive(Clone, Debug, Default)]
pub struct Sequencer {
    pub served: Lru<JsStr, f64>,
}

impl Sequencer {
    /// The 1-based index this frame serves; the requested index (at least 1) when the call
    /// cannot be sequenced (single frame, no invocation id).
    pub fn next_index(&mut self, invocation: &JsValue, requested: &JsValue, nb_frames: &JsValue, max: &JsValue) -> f64 {
        let ceiling = cap(max, MAX_INVOCATIONS);
        let fallback = int(requested).map_or(1.0, |r| r.max(1.0));
        let Some(nb) = int(nb_frames).filter(|n| *n >= 2.0) else { return fallback };
        let Some(key) = id(invocation) else { return fallback };
        let served = self.served.remove(key).unwrap_or(0.0);
        let next = served + 1.0;
        if next < nb {
            self.served.set(key.clone(), next);
            while self.served.len() > ceiling {
                self.served.pop_oldest();
            }
        }
        next.min(nb)
    }
}

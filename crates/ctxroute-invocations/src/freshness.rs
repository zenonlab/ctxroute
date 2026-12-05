//! Freshness scope (port of `src/freshness-scope-pure.js`): the corpus freshness check runs ONCE
//! per invocation, not once per frame. Bounded, oldest first.

use crate::guard::{cap, id};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lru::Lru;

pub const MAX_INVOCATIONS: usize = 4096;

#[derive(Clone, Debug, Default)]
pub struct Freshness {
    pub seen: Lru<JsStr, ()>,
}

impl Freshness {
    /// True when this invocation was already verified; records it otherwise.
    pub fn already_verified(&mut self, invocation: &JsValue, max: &JsValue) -> bool {
        let Some(key) = id(invocation) else { return false };
        if self.seen.contains(key) {
            self.seen.set(key.clone(), ());
            return true;
        }
        self.seen.set(key.clone(), ());
        let ceiling = cap(max, MAX_INVOCATIONS);
        while self.seen.len() > ceiling {
            self.seen.pop_oldest();
        }
        false
    }
}

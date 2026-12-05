//! Collect scope (port of `src/collect-scope-pure.js`): the corpus collection of one invocation
//! is computed once and served to its N frames. Bounded by count AND by the characters of the
//! bodies it holds (a huge collection evicts older ones, never itself while alone).
//! WARNING: the character total is kept INCREMENTALLY (Node re-sums every entry per call: same
//! value, O(1) here).

use crate::guard::{cap, id};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lru::Lru;

pub const MAX_INVOCATIONS: usize = 64;
pub const MAX_BODY_CHARS: usize = 32 * 1024 * 1024;

/// The characters an accumulator holds: the UTF-16 length of each string in `acc.bodies`.
pub fn weight_of(acc: &JsValue) -> f64 {
    let values: Vec<&JsValue> = match acc.get("bodies") {
        Some(JsValue::Object(o)) => o.iter().map(|(_, v)| v).collect(),
        Some(JsValue::Array(a)) => a.iter().collect(),
        _ => return 0.0,
    };
    values.into_iter().map(|v| if let JsValue::String(s) = v { s.len() as f64 } else { 0.0 }).fold(0.0, |a, x| a + x)
}

#[derive(Clone, Debug, Default)]
pub struct CollectScope {
    pub entries: Lru<JsStr, (JsValue, f64)>,
    chars: f64,
}

impl CollectScope {
    /// The accumulator of this invocation, marked most recently used.
    pub fn lookup(&mut self, invocation: &JsValue) -> Option<JsValue> {
        let key = id(invocation)?;
        let entry = self.entries.remove(key)?;
        self.entries.set(key.clone(), entry.clone());
        Some(entry.0)
    }

    pub fn remember(&mut self, invocation: &JsValue, acc: &JsValue, max: &JsValue, max_chars: &JsValue) -> bool {
        let Some(key) = id(invocation) else { return false };
        if !matches!(acc, JsValue::Object(_) | JsValue::Array(_)) {
            return false;
        }
        if let Some((_, w)) = self.entries.remove(key) {
            self.chars -= w;
        }
        let weight = weight_of(acc);
        self.entries.set(key.clone(), (acc.clone(), weight));
        self.chars += weight;
        let (ceiling, char_cap) = (cap(max, MAX_INVOCATIONS), cap(max_chars, MAX_BODY_CHARS) as f64);
        while self.entries.len() > ceiling || (self.chars > char_cap && self.entries.len() > 1) {
            let (_, (_, w)) = self.entries.pop_oldest().expect("a non-empty table");
            self.chars -= w;
        }
        true
    }
}

//! The daemon's in-memory state store (port of `src/memory-store-pure.js`): two LRU maps, the
//! durable one (written through to disk) and the ephemeral one (per-invocation plans, never on
//! disk), each bounded by a count, the ephemeral one also by its serialised bytes.
//! WARNING: every store is BOUNDED here, at the moment it grows. A map without its ceiling is the
//! memory peak this rewrite exists to remove.

use ctxroute_lru::Lru;
use crate::stores::EPHEMERAL_PREFIX;
use ctxroute_jsvalue::{Indent, JsStr, JsValue, stringify};
use std::collections::HashMap;

/// Durable scopes kept in memory at most.
pub const MAX_SCOPES: usize = 4096;
/// Ephemeral plans kept at most.
pub const MAX_EPHEMERAL: usize = 2048;
/// Serialised bytes of the ephemeral plans at most.
pub const MAX_EPHEMERAL_BYTES: f64 = 16.0 * 1024.0 * 1024.0;
/// A durable write is persisted every this many changes (and at flush).
pub const PERSIST_EVERY: u32 = 64;

/// The store's memory: durable and ephemeral maps, the weight of each ephemeral entry.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub durable: Lru<JsStr, JsValue>,
    pub ephemeral: Lru<JsStr, JsValue>,
    weights: HashMap<JsStr, f64>,
    pub ephemeral_bytes: f64,
}

pub fn key(prefix: &JsStr, session_id: &JsStr) -> JsStr {
    JsStr::concat(&[prefix, session_id])
}

pub fn is_ephemeral(k: &JsStr) -> bool {
    k.starts_with(&JsStr::from(EPHEMERAL_PREFIX))
}

pub fn is_write_through(k: &JsStr) -> bool {
    !is_ephemeral(k)
}

/// `Buffer.byteLength(JSON.stringify(v))`; `undefined` (nothing to serialise) weighs 0 here
/// where Node would throw: the store only ever holds objects (decision D18).
pub fn weight_of(v: &JsValue) -> f64 {
    stringify(v, Indent::None).map_or(0.0, |t| t.len() as f64)
}

/// `{ pending, persist }` after one more change.
pub fn persist_tick(pending: u32, every: u32) -> (u32, bool) {
    let n = pending + 1;
    if n >= every { (0, true) } else { (n, false) }
}

pub fn should_flush(pending: u32) -> bool {
    pending > 0
}

impl State {
    fn forget_weight(&mut self, k: &JsStr) {
        if let Some(w) = self.weights.remove(k) {
            self.ephemeral_bytes -= w;
        }
    }

    /// Writes `k` (moved to the end of its map); an ephemeral entry's weight is re-counted.
    pub fn set(&mut self, k: JsStr, v: JsValue) {
        if is_ephemeral(&k) {
            self.forget_weight(&k);
            let w = weight_of(&v);
            self.weights.insert(k.clone(), w);
            self.ephemeral_bytes += w;
            self.ephemeral.set(k, v);
        } else {
            self.durable.set(k, v);
        }
    }

    pub fn get(&self, k: &JsStr) -> Option<&JsValue> {
        if is_ephemeral(k) { self.ephemeral.get(k) } else { self.durable.get(k) }
    }

    pub fn size(&self) -> usize {
        self.durable.len() + self.ephemeral.len()
    }

    /// Durable keys oldest first, then ephemeral keys oldest first.
    pub fn keys(&self) -> Vec<JsStr> {
        self.durable.keys().chain(self.ephemeral.keys()).cloned().collect()
    }

    pub fn entries(&self) -> Vec<(JsStr, JsValue)> {
        self.durable.iter().chain(self.ephemeral.iter()).map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    /// Drops the oldest entries past the ceilings; returns how many left.
    pub fn evict(&mut self, max: usize, max_ephemeral: Option<usize>, max_ephemeral_bytes: Option<f64>) -> usize {
        let mut removed = 0;
        while self.durable.len() > max {
            self.durable.pop_oldest();
            removed += 1;
        }
        let (cap, bytes) = (max_ephemeral.unwrap_or(MAX_EPHEMERAL), max_ephemeral_bytes.unwrap_or(MAX_EPHEMERAL_BYTES));
        while self.ephemeral.len() > cap || (self.ephemeral.len() > 1 && self.ephemeral_bytes > bytes) {
            let (k, _) = self.ephemeral.pop_oldest().expect("a non-empty map");
            self.forget_weight(&k);
            removed += 1;
        }
        removed
    }

    /// Reads `k` and marks it most recently used.
    pub fn touch(&mut self, k: &JsStr) -> Option<JsValue> {
        let map = if is_ephemeral(k) { &mut self.ephemeral } else { &mut self.durable };
        let v = map.remove(k)?;
        map.set(k.clone(), v.clone());
        Some(v)
    }

    /// Loads a persisted `[[key, object], ...]` list, skipping malformed pairs, then evicts.
    pub fn adopt(&mut self, raw: &JsValue, max: usize, max_ephemeral: Option<usize>) -> usize {
        let Some(list) = raw.as_array() else { return 0 };
        for pair in list {
            let Some([JsValue::String(k), v @ JsValue::Object(_)]) = pair.as_array().map(|p| p) else { continue };
            self.set(k.clone(), v.clone());
        }
        self.evict(max, max_ephemeral, None);
        self.size()
    }

    /// Removes every key starting with `prefix`; returns how many.
    pub fn purge(&mut self, prefix: &JsStr) -> usize {
        let doomed: Vec<JsStr> = self.keys().into_iter().filter(|k| k.starts_with(prefix)).collect();
        for k in &doomed {
            if is_ephemeral(k) {
                self.ephemeral.remove(k);
                self.forget_weight(k);
            } else {
                self.durable.remove(k);
            }
        }
        doomed.len()
    }
}

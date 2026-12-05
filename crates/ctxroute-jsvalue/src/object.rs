//! An object with the JavaScript own-key order: array-index keys ("0".."4294967294", canonical
//! form) first in ascending numeric order, then every other key in insertion order.
//! WARNING: the table is SHARED between copies (a clone is a reference count, as V8 hands an
//! object around) and copied only when one copy is written (`insert`). The engine reads far more
//! than it writes; a deep copy per clone made the skill source 5x slower than Node (measured
//! 2026-11-26). Never go back to an owned table.

use crate::{JsStr, JsValue};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug, Default)]
struct Table {
    entries: Vec<(JsStr, JsValue)>,
    /// Built only past `LINEAR_MAX` keys: below it a scan is faster than hashing, and most
    /// objects of the engine (payloads, rules, entries) hold a handful of keys.
    index: Option<HashMap<JsStr, usize>>,
    /// How many keys are array indexes: zero means insertion order IS the own-key order.
    indexed: usize,
}

/// Up to this many keys a lookup scans the entries; past it a hash index is built once.
const LINEAR_MAX: usize = 8;

impl Table {
    fn position(&self, key: &JsStr) -> Option<usize> {
        match &self.index {
            Some(index) => index.get(key).copied(),
            None => self.entries.iter().position(|(k, _)| k == key),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct JsObject {
    table: Arc<Table>,
}

impl PartialEq for JsObject {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.table, &other.table) || self.iter().eq(other.iter())
    }
}

/// The array index a key denotes, if it is one (canonical decimal, at most 2^32 - 2).
pub fn array_index(key: &JsStr) -> Option<u32> {
    let u = key.units();
    if u.is_empty() || u.len() > 10 || (u.len() > 1 && u[0] == u16::from(b'0')) {
        return None;
    }
    let mut n: u64 = 0;
    for c in u {
        let d = c.checked_sub(u16::from(b'0')).filter(|d| *d <= 9)?;
        n = n * 10 + u64::from(d);
    }
    (n <= 4_294_967_294).then_some(n as u32)
}

impl JsObject {
    pub fn new() -> Self {
        Self::default()
    }

    /// `obj[key] = value`: an existing key keeps its position.
    pub fn insert(&mut self, key: JsStr, value: JsValue) {
        let t = Arc::make_mut(&mut self.table);
        match t.position(&key) {
            Some(i) => t.entries[i].1 = value,
            None => {
                if array_index(&key).is_some() {
                    t.indexed += 1;
                }
                let at = t.entries.len();
                match &mut t.index {
                    Some(index) => {
                        index.insert(key.clone(), at);
                    }
                    None if at >= LINEAR_MAX => {
                        let mut index: HashMap<JsStr, usize> = t.entries.iter().enumerate().map(|(i, (k, _))| (k.clone(), i)).collect();
                        index.insert(key.clone(), at);
                        t.index = Some(index);
                    }
                    None => {}
                }
                t.entries.push((key, value));
            }
        }
    }

    /// `delete obj[key]`: the other keys keep their order. The shared table is copied only when
    /// the key is present (an absent key writes nothing, like `insert` of an equal value would).
    pub fn remove(&mut self, key: &JsStr) -> Option<JsValue> {
        let i = self.table.position(key)?;
        let t = Arc::make_mut(&mut self.table);
        let (k, v) = t.entries.remove(i);
        if array_index(&k).is_some() {
            t.indexed -= 1;
        }
        if t.index.is_some() {
            // Positions after `i` moved: the index is rebuilt (rare: a delete on a wide table).
            t.index = (t.entries.len() > LINEAR_MAX).then(|| t.entries.iter().enumerate().map(|(j, (k, _))| (k.clone(), j)).collect());
        }
        Some(v)
    }

    pub fn get(&self, key: &JsStr) -> Option<&JsValue> {
        self.table.position(key).map(|i| &self.table.entries[i].1)
    }

    /// `get` for an ASCII literal key, without building the key: a scan while the table has no
    /// index (the same scan `position` does), the index otherwise.
    pub fn get_ascii(&self, key: &str) -> Option<&JsValue> {
        if self.table.index.is_some() {
            return self.get(&JsStr::from(key));
        }
        self.table.entries.iter().find(|(k, _)| k.eq_ascii(key)).map(|(_, v)| v)
    }

    pub fn len(&self) -> usize {
        self.table.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.table.entries.is_empty()
    }

    /// Entries in JS own-key order (what `Object.keys` and `JSON.stringify` see). Without an
    /// array-index key the order is the insertion order and nothing is allocated.
    pub fn iter(&self) -> impl Iterator<Item = (&JsStr, &JsValue)> {
        let entries = &self.table.entries;
        let order: Option<Vec<usize>> = (self.table.indexed > 0).then(|| {
            let mut indexed: Vec<(u32, usize)> = entries.iter().enumerate().filter_map(|(i, (k, _))| array_index(k).map(|n| (n, i))).collect();
            indexed.sort_unstable();
            let named = entries.iter().enumerate().filter(|(_, (k, _))| array_index(k).is_none()).map(|(i, _)| i);
            indexed.into_iter().map(|(_, i)| i).chain(named).collect()
        });
        (0..entries.len()).map(move |j| {
            let i = order.as_ref().map_or(j, |o| o[j]);
            (&entries[i].0, &entries[i].1)
        })
    }
}

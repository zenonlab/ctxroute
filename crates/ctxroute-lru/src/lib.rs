//! An insertion-ordered map with O(log N) move-to-end and pop-oldest: the Rust form of the JS
//! `Map` the store uses as an LRU (`delete` then `set` moves a key to the end, the first key is
//! the oldest). Order is kept by a monotonic sequence number, never by a list walk. `replace`
//! keeps a key's place, as `Map.set` on an existing key does.
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

#[derive(Clone, Debug)]
pub struct Lru<K, V> {
    entries: HashMap<K, (u64, V)>,
    order: BTreeMap<u64, K>,
    next: u64,
}

impl<K: Clone + Eq + Hash, V> Default for Lru<K, V> {
    fn default() -> Self {
        Lru { entries: HashMap::new(), order: BTreeMap::new(), next: 0 }
    }
}

impl<K: Clone + Eq + Hash, V> Lru<K, V> {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        self.entries.get(k).map(|(_, v)| v)
    }

    /// `map.delete(k); map.set(k, v)`: the key moves to the end.
    pub fn set(&mut self, k: K, v: V) {
        self.remove(&k);
        self.order.insert(self.next, k.clone());
        self.entries.insert(k, (self.next, v));
        self.next += 1;
    }

    /// `map.set(k, v)` WITHOUT a delete first: an existing key keeps its place, a new one goes last.
    pub fn replace(&mut self, k: K, v: V) {
        match self.entries.get_mut(&k) {
            Some((_, slot)) => *slot = v,
            None => self.set(k, v),
        }
    }

    pub fn get_mut(&mut self, k: &K) -> Option<&mut V> {
        self.entries.get_mut(k).map(|(_, v)| v)
    }

    pub fn contains(&self, k: &K) -> bool {
        self.entries.contains_key(k)
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        let (seq, v) = self.entries.remove(k)?;
        self.order.remove(&seq);
        Some(v)
    }

    /// Removes and returns the oldest key.
    pub fn pop_oldest(&mut self) -> Option<(K, V)> {
        let (_, k) = self.order.pop_first()?;
        let (_, v) = self.entries.remove(&k).expect("order and entries agree");
        Some((k, v))
    }

    /// Keys, oldest first.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.order.values()
    }

    /// Entries, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.order.values().map(|k| (k, &self.entries[k].1))
    }
}

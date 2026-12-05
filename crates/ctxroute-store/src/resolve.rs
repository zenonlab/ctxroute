//! ONE state, ONE owner (port of `src/store-resolve.js`): a backend NAME gives the store AND its
//! lock, always the pair, never one half (memory + a file lock protects nothing; disk + no lock is
//! the production bug of 2026-08-07). No argument = the historical disk pair, byte for byte.
//! Every lock address is DERIVED from the store registry (`STATE_STORES`): a key's prefix names
//! its lock class, and a key with no declared class is a NAMED REFUSAL, never a lock composed at
//! the call site (two spellings are two locks, and two locks are no lock).

use std::path::PathBuf;

use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lib::sanitize_session_id;
use ctxroute_lock::{Options, with_lock};
use ctxroute_paths::runtime::{self, Host};
use ctxroute_store_model::stores::{Lock, STATE_STORES};

use crate::disk::DiskStore;
use crate::memory::MemoryStore;

pub const BACKENDS: [&str; 4] = ["disk", "none", "client", "daemon"];

/// Which store a backend name stands for (the store is then built over the process's own
/// `DiskStore`, so the pair cannot be assembled from two owners).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Disk,
    /// No state at all: reads `{}`, writes nothing, and the lock never runs its section.
    Absent,
    /// The daemon's memory over the disk (write-through for durable keys).
    Memory,
}

pub fn resolve_backend(name: Option<&str>) -> Result<Backend, String> {
    match name.filter(|n| !n.is_empty()).unwrap_or("disk") {
        "disk" | "client" => Ok(Backend::Disk),
        "none" => Ok(Backend::Absent),
        "daemon" => Ok(Backend::Memory),
        other => Err(format!("store-resolve: unknown backend \"{other}\" \u{2014} expected {}", BACKENDS.join(" | "))),
    }
}

/// The resolved pair.
pub enum Resolved<'a> {
    Disk(&'a DiskStore<'a>),
    Absent,
    Memory(MemoryStore<'a>),
}

impl Resolved<'_> {
    pub fn load_state(&self, prefix: &str, session_id: &JsValue) -> JsValue {
        match self {
            Resolved::Disk(d) => d.load_state(prefix, session_id),
            Resolved::Absent => ctxroute_jsvalue::object(vec![]),
            Resolved::Memory(m) => m.load_state(prefix, session_id),
        }
    }

    pub fn save_state(&self, prefix: &str, session_id: &JsValue, value: &JsValue) {
        match self {
            Resolved::Disk(d) => d.save_state(prefix, session_id, value),
            Resolved::Absent => {}
            Resolved::Memory(m) => m.save_state(prefix, session_id, value),
        }
    }

    /// `store.purge(keyPrefix)`: every entry whose key starts with the prefix; the count removed.
    pub fn purge(&self, key_prefix: &str) -> usize {
        match self {
            Resolved::Disk(d) => d.purge_by_prefix(key_prefix, None),
            Resolved::Absent => 0,
            Resolved::Memory(m) => m.purge(key_prefix),
        }
    }

    /// The pair's lock: the cross-process lock, or (no state) a section that never runs.
    pub fn with_lock<T>(&self, lock_dir: &std::path::Path, f: impl FnOnce() -> T, opts: &Options) -> Option<T> {
        match self {
            Resolved::Absent => None,
            _ => with_lock(lock_dir, f, opts),
        }
    }
}

pub fn resolve_store<'a>(backend: Backend, disk: &'a DiskStore<'a>) -> Result<Resolved<'a>, String> {
    Ok(match backend {
        Backend::Disk => Resolved::Disk(disk),
        Backend::Absent => Resolved::Absent,
        Backend::Memory => {
            let state = runtime::state_dir(disk.host)?;
            let snapshot = disk.host.join(&[&state, &JsStr::from("daemon-state.json")]).to_utf8_lossy();
            Resolved::Memory(MemoryStore::new(Some(snapshot), Some(disk), disk.writer))
        }
    })
}

fn lock_dir(h: &Host, class: &str, scope: &JsValue) -> Result<PathBuf, String> {
    let name = format!(".lock-{class}-{}", sanitize_session_id(scope).to_utf8_lossy());
    Ok(PathBuf::from(h.join(&[&runtime::state_dir(h)?, &JsStr::from(name.as_str())]).to_utf8_lossy()))
}

pub fn doc_lock_dir(h: &Host, scope: &JsValue) -> Result<PathBuf, String> {
    lock_dir(h, "doc", scope)
}

pub fn turn_lock_dir(h: &Host, scope: &JsValue) -> Result<PathBuf, String> {
    lock_dir(h, "turn", scope)
}

/// The prefixes guarded by one lock class, in registry order.
pub fn prefixes_locked_by(lock: Lock) -> Vec<&'static str> {
    STATE_STORES.iter().filter(|s| s.lock == lock).map(|s| s.prefix).collect()
}

pub fn lock_dir_for_key(h: &Host, key: &str) -> Result<PathBuf, String> {
    for (lock, dir) in [(Lock::Turn, turn_lock_dir as fn(&Host, &JsValue) -> Result<PathBuf, String>), (Lock::Doc, doc_lock_dir)] {
        if let Some(p) = prefixes_locked_by(lock).into_iter().find(|p| key.starts_with(p)) {
            return dir(h, &JsValue::from(&key[p.len()..]));
        }
    }
    Err(format!(
        "store-resolve: no lock class declared for state key \"{key}\" \u{2014} declare its prefix in TURN_KEYS or DOC_KEYS. Never compose a lock name at the call site: two spellings are two locks, and two locks are no lock."
    ))
}

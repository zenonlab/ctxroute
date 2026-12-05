//! The daemon's in-memory store (port of `src/memory-store.js`): the decisions are
//! `ctxroute_store_model::memory` (two LRU classes, their ceilings, the snapshot cadence); this
//! file only reads and writes the snapshot and routes the WRITE-THROUGH keys to the disk store.
//! WARNING: a durable key (`doc-seen-`, `turn-count-`, ...) is read and written on the DISK even
//! here, so a crash loses nothing that a spawned hook would have kept; only the ephemeral `plan-`
//! class lives in RAM alone.
//! Node flushes the snapshot on `process.on('exit')`. Rust has no exit hook: the store flushes
//! when DROPPED (decision D31), and the daemon owns it for its whole life, so every orderly exit
//! path flushes; a kill loses at most `PERSIST_EVERY - 1` mutations, exactly as in Node.

use std::sync::Mutex;

use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{Indent, JsStr, JsValue, object, parse, stringify};
use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_store_model::memory::{self as pur, MAX_EPHEMERAL, MAX_SCOPES, PERSIST_EVERY, State};

use crate::disk::DiskStore;

struct Inner {
    state: State,
    pending: u32,
}

pub struct MemoryStore<'a> {
    snapshot: Option<String>,
    durable: Option<&'a DiskStore<'a>>,
    writer: &'a Writer<'a>,
    inner: Mutex<Inner>,
}

impl<'a> MemoryStore<'a> {
    pub fn new(snapshot: Option<String>, durable: Option<&'a DiskStore<'a>>, writer: &'a Writer<'a>) -> MemoryStore<'a> {
        MemoryStore { snapshot, durable, writer, inner: Mutex::new(Inner { state: State::default(), pending: 0 }) }
    }

    fn key(prefix: &str, session_id: &JsValue) -> JsStr {
        pur::key(&JsStr::from(prefix), &to_js_string(session_id))
    }

    fn write_through(&self, k: &JsStr) -> Option<&'a DiskStore<'a>> {
        self.durable.filter(|_| pur::is_write_through(k))
    }

    pub fn load_state(&self, prefix: &str, session_id: &JsValue) -> JsValue {
        let k = Self::key(prefix, session_id);
        if let Some(d) = self.write_through(&k) {
            return d.load_state(prefix, session_id);
        }
        let Ok(mut g) = self.inner.lock() else { return object(vec![]) };
        g.state.touch(&k).unwrap_or_else(|| object(vec![]))
    }

    pub fn save_state(&self, prefix: &str, session_id: &JsValue, value: &JsValue) {
        let k = Self::key(prefix, session_id);
        if let Some(d) = self.write_through(&k) {
            d.save_state(prefix, session_id, value);
            return;
        }
        let Ok(mut g) = self.inner.lock() else { return };
        g.state.set(k, value.clone());
        g.state.evict(MAX_SCOPES, Some(MAX_EPHEMERAL), None);
        self.count(&mut g);
    }

    pub fn purge(&self, key_prefix: &str) -> usize {
        let Ok(mut g) = self.inner.lock() else { return 0 };
        let mut n = g.state.purge(&JsStr::from(key_prefix));
        if let Some(d) = self.durable {
            n += d.purge_by_prefix(key_prefix, None);
        }
        if n > 0 {
            self.count(&mut g);
        }
        n
    }

    fn count(&self, g: &mut Inner) {
        let (pending, persist) = pur::persist_tick(g.pending, PERSIST_EVERY);
        g.pending = pending;
        if persist {
            self.write_snapshot(&g.state);
        }
    }

    /// Writes the snapshot when mutations are pending; `true` when it did.
    pub fn flush(&self) -> bool {
        let Ok(mut g) = self.inner.lock() else { return false };
        if !pur::should_flush(g.pending) {
            return false;
        }
        g.pending = 0;
        self.write_snapshot(&g.state);
        true
    }

    fn report(&self, site: &str, info: &ErrorInfo) {
        self.writer.daemon_error(site, info);
    }

    fn write_snapshot(&self, state: &State) {
        let Some(path) = &self.snapshot else { return };
        let tmp = format!("{path}.{}.tmp", std::process::id());
        let pairs = JsValue::Array(state.entries().into_iter().map(|(k, v)| JsValue::Array(vec![JsValue::String(k), v])).collect());
        let attempt = || -> Result<(), ErrorInfo> {
            if let Some(dir) = std::path::Path::new(path).parent() {
                std::fs::create_dir_all(dir).map_err(|e| ErrorInfo::from_io(&e, "mkdir", &dir.to_string_lossy()))?;
            }
            std::fs::write(&tmp, stringify(&pairs, Indent::None).unwrap_or_default()).map_err(|e| ErrorInfo::from_io(&e, "open", &tmp))?;
            std::fs::rename(&tmp, path).map_err(|e| ErrorInfo::from_io(&e, "rename", &tmp))
        };
        if let Err(info) = attempt() {
            self.report("memory-snapshot-save", &info);
            let _ = std::fs::remove_file(&tmp);
        }
    }

    /// Adopts the snapshot (bounded by the same ceilings); the number of entries kept. A missing
    /// snapshot is a first start, said nowhere; any other failure is reported.
    pub fn restore(&self) -> usize {
        let Ok(mut g) = self.inner.lock() else { return 0 };
        g.pending = 0;
        let Some(path) = &self.snapshot else { return 0 };
        let text = match std::fs::read(path) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound {
                    self.report("memory-snapshot-load", &ErrorInfo::from_io(&e, "open", path));
                }
                return 0;
            }
        };
        match parse(&JsStr::from(text.as_str())) {
            Ok(raw) => g.state.adopt(&raw, MAX_SCOPES, Some(MAX_EPHEMERAL)),
            Err(e) => {
                self.report("memory-snapshot-load", &ErrorInfo { error: format!("{e:?}"), code: None, at: None });
                0
            }
        }
    }

    pub fn size(&self) -> usize {
        self.inner.lock().map_or(0, |g| g.state.size())
    }

    pub fn scopes(&self) -> Vec<JsStr> {
        self.inner.lock().map_or_else(|_| vec![], |g| g.state.keys())
    }
}

impl Drop for MemoryStore<'_> {
    fn drop(&mut self) {
        self.flush();
    }
}

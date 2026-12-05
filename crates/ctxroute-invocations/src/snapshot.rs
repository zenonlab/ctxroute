//! Invocation snapshot (port of `src/invocation-snapshot-pure.js`): the three per-invocation
//! tables (sequencer, delivery notice, carryover) survive a daemon restart as one versioned JSON
//! value. Any malformed part restores NOTHING (empty tables), never half a state.
//! Decision D22: Node accepts any object or finite number as a table value; Rust demands each
//! table's own shape (what `encode` writes). Only foreign data tells them apart, and it restores
//! empty tables here, the fail-closed side.

use crate::carryover::{Carried, Carryover};
use crate::notice::{Notices, Pending};
use crate::sequencer::{MAX_INVOCATIONS, Sequencer};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lru::Lru;
use ctxroute_jsvalue::{object};

pub const VERSION: f64 = 1.0;
pub const TABLES: [&str; 3] = ["sequencer", "notice", "carryover"];
pub const MAX: usize = MAX_INVOCATIONS;

/// The tables a snapshot carries.
#[derive(Clone, Debug, Default)]
pub struct Tables {
    pub sequencer: Sequencer,
    pub notice: Notices,
    pub carryover: Carryover,
}

fn last_max<V>(table: &Lru<JsStr, V>, value: impl Fn(&V) -> JsValue) -> JsValue {
    let skip = table.len().saturating_sub(MAX);
    JsValue::Array(table.iter().skip(skip).map(|(k, v)| JsValue::Array(vec![JsValue::String(k.clone()), value(v)])).collect())
}

pub fn pending_value(p: &Pending) -> JsValue {
    object(vec![("nbFrames", JsValue::Number(p.nb_frames)), ("served", JsValue::Number(p.served))])
}

pub fn carried_value(c: &Carried) -> JsValue {
    object(vec![
        ("scopeId", JsValue::String(c.scope_id.clone())),
        ("served", JsValue::Number(c.served)),
        ("nbFrames", JsValue::Number(c.nb_frames)),
        ("harvested", JsValue::Bool(c.harvested)),
    ])
}

pub fn encode(t: &Tables) -> JsValue {
    object(vec![
        ("v", JsValue::Number(VERSION)),
        ("sequencer", last_max(&t.sequencer.served, |n| JsValue::Number(*n))),
        ("notice", last_max(&t.notice.pending, pending_value)),
        ("carryover", last_max(&t.carryover.entries, carried_value)),
    ])
}

fn finite(v: Option<&JsValue>) -> Option<f64> {
    v.and_then(JsValue::as_f64).filter(|n| n.is_finite())
}

fn table<V>(raw: &JsValue, name: &str, read: impl Fn(&JsValue) -> Option<V>) -> Option<Lru<JsStr, V>> {
    let mut out = Lru::default();
    for pair in raw.get(name)?.as_array()? {
        let [JsValue::String(k), v] = pair.as_array()? else { return None };
        out.replace(k.clone(), read(v)?);
        if out.len() > MAX {
            return None;
        }
    }
    Some(out)
}

/// The tables of a snapshot; empty tables for anything malformed or of another version.
pub fn decode(raw: &JsValue) -> Tables {
    let read = || -> Option<Tables> {
        if !matches!(raw, JsValue::Object(_)) || raw.get("v").and_then(JsValue::as_f64) != Some(VERSION) {
            return None;
        }
        let sequencer = table(raw, "sequencer", |v| finite(Some(v)))?;
        let notice = table(raw, "notice", |v| Some(Pending { nb_frames: finite(v.get("nbFrames"))?, served: finite(v.get("served"))? }))?;
        let carryover = table(raw, "carryover", |v| {
            let JsValue::String(scope_id) = v.get("scopeId")? else { return None };
            let JsValue::Bool(harvested) = v.get("harvested")? else { return None };
            Some(Carried { scope_id: scope_id.clone(), served: finite(v.get("served"))?, nb_frames: finite(v.get("nbFrames"))?, harvested: *harvested })
        })?;
        Some(Tables { sequencer: Sequencer { served: sequencer }, notice: Notices { pending: notice }, carryover: Carryover { entries: carryover } })
    };
    read().unwrap_or_default()
}

/// Folds restored tables into the live ones (`Map.set`: a live key keeps its place).
pub fn adopt(live: &mut Tables, restored: Tables) -> usize {
    let mut n = 0;
    for (k, v) in restored.sequencer.served.iter() {
        live.sequencer.served.replace(k.clone(), *v);
        n += 1;
    }
    for (k, v) in restored.notice.pending.iter() {
        live.notice.pending.replace(k.clone(), *v);
        n += 1;
    }
    for (k, v) in restored.carryover.entries.iter() {
        live.carryover.entries.replace(k.clone(), v.clone());
        n += 1;
    }
    n
}

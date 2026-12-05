//! The disk eviction plan of the state folder (port of `src/state-eviction-pure.js`): which files
//! go, decided from names and modification times only. Ephemeral and scratch files expire by age;
//! each class is bounded by a count, the oldest leaving first; durable files never expire by age.
//! WARNING: the age bound DERIVES from the hook deadline (`age_bound`); a free number here is a
//! store that either never empties or deletes live state.

use crate::memory::{MAX_EPHEMERAL, MAX_SCOPES};
use crate::stores::STATE_STORES;
use std::cmp::Ordering;

pub const DEADLINE_MULTIPLE: f64 = 10.0;
pub const MAX_DURABLE: usize = MAX_SCOPES;

/// One file of the state folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub mtime_ms: f64,
}

/// What the eviction removes, and why (each list sorted by name).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Plan {
    pub remove: Vec<String>,
    pub expired: Vec<String>,
    pub overflow: Vec<String>,
    pub unclassified: Vec<String>,
}

/// The ceilings; `None` = the store's own defaults (`now` absent = nothing expires).
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub now: Option<f64>,
    pub max_age_ms: f64,
    pub max_ephemeral: Option<usize>,
    pub max_durable: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Scratch,
    Durable,
    Ephemeral,
}

pub fn age_bound(deadline_ms: f64) -> f64 {
    deadline_ms * DEADLINE_MULTIPLE
}

/// The class of a file name, `None` when no store owns it.
pub fn classify(name: &str) -> Option<Class> {
    if name.ends_with(".tmp") {
        return Some(Class::Scratch);
    }
    if !name.ends_with(".json") {
        return None;
    }
    let store = STATE_STORES.iter().find(|s| name.starts_with(s.prefix))?;
    Some(if store.durable { Class::Durable } else { Class::Ephemeral })
}

/// Oldest first, then by name (UTF-16 order, as JS compares strings).
pub fn by_age_then_name(a: &Entry, b: &Entry) -> Ordering {
    if a.mtime_ms != b.mtime_ms {
        return a.mtime_ms.partial_cmp(&b.mtime_ms).unwrap_or(Ordering::Equal);
    }
    a.name.encode_utf16().cmp(b.name.encode_utf16())
}

fn sort_js(list: &mut [String]) {
    list.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}

fn overflow(mut bucket: Vec<&Entry>, ceiling: usize, out: &mut Vec<String>) {
    bucket.sort_by(|a, b| by_age_then_name(a, b));
    let surplus = bucket.len().saturating_sub(ceiling);
    out.extend(bucket.iter().take(surplus).map(|e| e.name.clone()));
}

/// The plan; refused (named) when the age bound is not positive.
pub fn plan_eviction(entries: &[Entry], o: Options) -> Result<Plan, String> {
    if !(o.max_age_ms > 0.0) {
        return Err("state-eviction: maxAgeMs must be > 0 \u{2014} derive it with ageBound(deadline.DEFAULT_MS)".into());
    }
    let mut plan = Plan::default();
    let (mut ephemeral, mut durable) = (Vec::new(), Vec::new());
    for e in entries {
        let Some(kind) = classify(&e.name) else {
            if e.name.ends_with(".json") {
                plan.unclassified.push(e.name.clone());
            }
            continue;
        };
        if kind != Class::Durable && o.now.is_some_and(|now| now - e.mtime_ms >= o.max_age_ms) {
            plan.expired.push(e.name.clone());
            continue;
        }
        match kind {
            Class::Ephemeral => ephemeral.push(e),
            Class::Durable => durable.push(e),
            Class::Scratch => {}
        }
    }
    overflow(ephemeral, o.max_ephemeral.unwrap_or(MAX_EPHEMERAL), &mut plan.overflow);
    overflow(durable, o.max_durable.unwrap_or(MAX_DURABLE), &mut plan.overflow);
    plan.remove = plan.expired.iter().chain(&plan.overflow).cloned().collect();
    for list in [&mut plan.remove, &mut plan.expired, &mut plan.overflow, &mut plan.unclassified] {
        sort_js(list);
    }
    Ok(plan)
}

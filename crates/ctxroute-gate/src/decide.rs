//! `decide`: which matched docs this gesture DELIVERS, whether it is REFUSED, and the next
//! per-doc state. Three decisions only (`none`, `allow`, `deny`); a refusal never follows a
//! refusal for the same action (ALTERNATION, decided across all docs, never per doc); after the
//! tool answered (`after`), no drift tick and no refusal.
//! Under pressure (`volume`, 2026-12-03): every RHYTHM read (`mode`, `threshold`, `driftUnit`,
//! `gap`, `enforce`) goes through `rhythm`, where the tier reached by the window share overrides
//! the cascade; `tiers` is resolved ONCE per doc per action (memo), never per read.

use crate::cascade::{defaults_of, excluded_targets_for, groups, resolve_setting};
use ctxroute_category::{Facts, admits, names_identity};
use ctxroute_cost::{Reading, active_tier, crossed, gap_met, level_of, share_of, total};
use ctxroute_frontmatter::LOCK;
use ctxroute_jsops::{prop, strict_equals, to_number, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// What the engine knows of one gesture besides the matched docs.
pub struct Gesture<'a> {
    pub config: &'a JsValue,
    /// doc -> what its source posed.
    pub decls: &'a JsValue,
    /// doc -> per-doc state of this context.
    pub state: &'a JsValue,
    pub turn_count: &'a JsValue,
    /// doc -> source id (`undefined` when absent).
    pub owners: &'a JsValue,
    pub tool: &'a JsValue,
    pub facts: Option<&'a Facts>,
    /// The tool's answer, when deciding AFTER it.
    pub after: Option<&'a JsValue>,
}

/// The cost meter of a context: the delivered size of a doc and what the session received.
pub struct Meter<'a> {
    pub size: &'a dyn Fn(&JsStr) -> f64,
    pub session: f64,
    /// The compaction window in characters; None when unknown (no share is then read).
    pub window: Option<f64>,
}

/// What the gate reads of the volume BEFORE the action: the session count and the window.
pub type Volume = (f64, Option<f64>);

/// The gate's verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub decision: &'static str,
    pub inject: Vec<JsStr>,
    pub inject_lockless: Vec<JsStr>,
    pub decision_lockless: &'static str,
    pub state: JsObject,
    pub changed: bool,
    pub filtered_out: Vec<JsStr>,
    pub category_out: Vec<JsStr>,
    /// The reading and the docs above their `cost` level, when a doc is watched.
    pub meter: Option<(Reading, Vec<JsStr>)>,
    /// Did a watcher's level carry `share` (the reading then names it, even unknown)?
    pub meter_share: bool,
    /// The docs decided under another tier than last time: (doc, its tier's share or null).
    pub crossed: Vec<(JsStr, JsValue)>,
}

impl Decision {
    /// The verdict as the Node gate returns it, keys in its order.
    pub fn to_value(&self) -> JsValue {
        let mut o = JsObject::new();
        o.insert("decision".into(), JsValue::from(self.decision));
        o.insert("inject".into(), JsValue::texts(&self.inject));
        o.insert("injectLockless".into(), JsValue::texts(&self.inject_lockless));
        o.insert("decisionLockless".into(), JsValue::from(self.decision_lockless));
        o.insert("state".into(), JsValue::Object(self.state.clone()));
        o.insert("changed".into(), JsValue::Bool(self.changed));
        o.insert("filteredOut".into(), JsValue::texts(&self.filtered_out));
        o.insert("categoryOut".into(), JsValue::texts(&self.category_out));
        let crossed = self.crossed.iter().map(|(doc, share)| {
            let mut c = JsObject::new();
            c.insert("doc".into(), JsValue::String(doc.clone()));
            c.insert("share".into(), share.clone());
            JsValue::Object(c)
        });
        o.insert("crossed".into(), JsValue::Array(crossed.collect()));
        if let Some((reading, awake)) = &self.meter {
            let mut m = JsObject::new();
            m.insert("gesture".into(), JsValue::Number(reading.gesture));
            m.insert("session".into(), JsValue::Number(reading.session));
            if self.meter_share {
                m.insert("share".into(), JsValue::from(reading.share));
            }
            m.insert("awake".into(), JsValue::texts(awake));
            o.insert("meter".into(), JsValue::Object(m));
        }
        JsValue::Object(o)
    }
}

impl Gesture<'_> {
    fn source(&self, doc: &JsStr) -> JsValue {
        if truthy(self.owners) { prop(self.owners, doc) } else { JsValue::Undefined }
    }

    fn setting(&self, name: &str, doc: &JsStr) -> JsValue {
        resolve_setting(name, self.config, &prop(self.decls, doc), &self.source(doc))
    }

    fn other_moment(&self, doc: &JsStr) -> bool {
        !matches!(self.setting("response", doc), JsValue::Null) != self.after.is_some()
    }
}

/// A doc's `tiers`, resolved once per action: the declared list and the tier reached.
struct Tiers {
    declared: JsValue,
    active: Option<JsValue>,
}

/// The decision over a fixed doc list. `volume` is what the meter read before the action (None:
/// no meter, so no `gap`, no tier, no `at`).
pub fn decide_over(g: &Gesture, matched: &[JsStr], volume: Option<Volume>) -> Decision {
    let prev = if truthy(g.state) { g.state.clone() } else { JsValue::Object(JsObject::new()) };
    let pressure = volume.and_then(|(session, window)| share_of(session, window));
    let memo: RefCell<HashMap<JsStr, Rc<Tiers>>> = RefCell::default();
    let tiers_of = |doc: &JsStr| -> Rc<Tiers> {
        if let Some(found) = memo.borrow().get(doc) {
            return found.clone();
        }
        let declared = g.setting("tiers", doc);
        let active = active_tier(declared.items(), pressure).cloned();
        let found = Rc::new(Tiers { declared, active });
        memo.borrow_mut().insert(doc.clone(), found.clone());
        found
    };
    // WARNING: a tier overrides ONLY the keys it carries; the rest comes from the cascade.
    let rhythm = |key: &str, doc: &JsStr| -> JsValue {
        if pressure.is_some()
            && let Some(value) = tiers_of(doc).active.as_ref().and_then(|tier| tier.get(key))
        {
            return value.clone();
        }
        g.setting(key, doc)
    };
    let rhythm_is = |key: &str, doc: &JsStr, value: &str| strict_equals(&rhythm(key, doc), &JsValue::from(value));
    let present: Vec<&JsStr> = matched.iter().filter(|d| !g.other_moment(d)).collect();
    let filtered_out: Vec<JsStr> = present.iter().filter(|d| excluded_targets_for(g.config, &g.source(d), g.tool)).map(|d| (*d).clone()).collect();
    let target_out: HashSet<&JsStr> = filtered_out.iter().collect();
    let category_left: Vec<JsStr> = present
        .iter()
        .filter(|d| !target_out.contains(*d) && !admits(&groups(&g.setting("category", d)), g.facts))
        .map(|d| (*d).clone())
        .collect();
    let category_out: Vec<JsStr> = category_left.iter().filter(|d| !names_identity(&groups(&g.setting("category", d)))).cloned().collect();
    let left_out: HashSet<&JsStr> = filtered_out.iter().chain(category_left.iter()).collect();
    let kept: Vec<&JsStr> = present
        .into_iter()
        .filter(|d| !left_out.contains(*d))
        .filter(|d| g.after.is_none_or(|after| !ctxroute_match::response_refuses(&g.setting("response", d), &prop(after, &"response".into()))))
        .collect();
    let matched_set: HashSet<&JsStr> = kept.iter().copied().collect();
    let mut next = JsObject::new();
    let mut changed = false;
    if let JsValue::Object(p) = &prev {
        for (doc, entry) in p.iter() {
            if g.after.is_none() && !matched_set.contains(doc) && truthy(entry) && rhythm_is("mode", doc, "smart") && rhythm_is("driftUnit", doc, "tool") {
                let mut copy = entry.spread();
                copy.insert("sinceLastCall".into(), ctxroute_jsops::plus_one(&prop(entry, &"sinceLastCall".into())));
                next.insert(doc.clone(), JsValue::Object(copy));
                changed = true;
            } else {
                next.insert(doc.clone(), entry.clone());
            }
        }
    }
    let entry_of = |doc: &JsStr| prop(&prev, doc);
    let previously_denied = kept.iter().any(|d| {
        let e = entry_of(d);
        truthy(&rhythm("enforce", d)) && truthy(&e) && strict_equals(&prop(&e, &"denied".into()), &JsValue::Bool(true))
    });
    let (mut inject, mut blocked, mut crossed_tiers) = (Vec::new(), HashSet::<&JsStr>::new(), Vec::new());
    for doc in &kept {
        let entry = entry_of(doc);
        let present_entry = truthy(&entry);
        let since = if rhythm_is("driftUnit", doc, "turn") {
            if present_entry { JsValue::Number(to_number(g.turn_count) - to_number(&prop(&entry, &"turn".into()))) } else { JsValue::Number(0.0) }
        } else if present_entry {
            prop(&entry, &"sinceLastCall".into())
        } else {
            JsValue::Number(0.0)
        };
        let seen = if present_entry { prop(&entry, &"seen".into()) } else { JsValue::Bool(false) };
        let field = |key: &str| if present_entry { prop(&entry, &key.into()) } else { JsValue::Undefined };
        let gap = rhythm("gap", doc);
        let entry_at = field("at");
        let spaced = matches!(gap, JsValue::Null)
            || !present_entry
            || matches!(entry_at, JsValue::Undefined)
            || volume.is_none_or(|(session, window)| gap_met(&gap, session - to_number(&entry_at), window));
        let enforce_value = rhythm("enforce", doc);
        let locks = g.after.is_none() && strict_equals(&enforce_value, &JsValue::from(LOCK));
        let injects = locks || (spaced && ctxroute_lib::should_inject_for(&rhythm("mode", doc), &seen, &since, &rhythm("threshold", doc)));
        if injects {
            inject.push((*doc).clone());
        }
        let enforce = truthy(&enforce_value);
        if g.after.is_none() && injects && enforce && (locks || !previously_denied) {
            blocked.insert(*doc);
        }
        let gapped = !matches!(gap, JsValue::Null) && volume.is_some();
        let tiered = volume.is_some() && !matches!(tiers_of(doc).declared, JsValue::Null);
        if !rhythm_is("mode", doc, "dumb") || enforce || gapped || tiered {
            // A doc held back by its `gap` keeps its entry as it was (`{ ...entry }`).
            let mut value = if spaced || locks {
                let mut o = JsObject::new();
                o.insert("seen".into(), JsValue::Bool(true));
                o.insert("sinceLastCall".into(), JsValue::Number(0.0));
                o.insert("turn".into(), g.turn_count.clone());
                o
            } else {
                entry.spread()
            };
            if enforce {
                value.insert("denied".into(), JsValue::Bool(blocked.contains(*doc)));
            }
            if let Some((session, _)) = volume.filter(|_| gapped) {
                // `entry && entry.at`: a falsy entry is kept as it is (a `null` entry writes `at: null`).
                let at = if injects { JsValue::Number(session) } else if present_entry { entry_at.clone() } else { entry.clone() };
                if !matches!(at, JsValue::Undefined) {
                    value.insert("at".into(), at);
                }
            }
            if tiered {
                let reached = tiers_of(doc).active.as_ref().map(|tier| prop(tier, &"share".into()));
                match &reached {
                    None => {
                        value.remove(&"tier".into());
                    }
                    Some(share) => value.insert("tier".into(), share.clone()),
                }
                let now = value.get_ascii("tier").cloned().unwrap_or(JsValue::Undefined);
                if !strict_equals(&field("tier"), &now) {
                    crossed_tiers.push(((*doc).clone(), reached.unwrap_or(JsValue::Null)));
                }
            }
            let now = |key: &str| value.get_ascii(key).cloned().unwrap_or(JsValue::Undefined);
            if !present_entry
                || !strict_equals(&field("sinceLastCall"), &now("sinceLastCall"))
                || !strict_equals(&field("turn"), &now("turn"))
                || (enforce && !strict_equals(&field("denied"), &now("denied")))
                || (gapped && !strict_equals(&entry_at, &now("at")))
                || (tiered && !strict_equals(&field("tier"), &now("tier")))
            {
                changed = true;
            }
            next.insert((*doc).clone(), JsValue::Object(value));
        }
    }
    let decision = if inject.is_empty() { "none" } else if blocked.is_empty() { "allow" } else { "deny" };
    let inject_lockless: Vec<JsStr> = inject.iter().filter(|d| !rhythm_is("mode", d, "once")).cloned().collect();
    let decision_lockless = if inject_lockless.is_empty() { "none" } else { "allow" };
    Decision {
        decision,
        inject,
        inject_lockless,
        decision_lockless,
        state: next,
        changed,
        filtered_out,
        category_out,
        meter: None,
        meter_share: false,
        crossed: crossed_tiers,
    }
}

/// The decision with the cost meter: docs with a `cost` level are delivered only once the
/// reading crosses it.
pub fn decide(g: &Gesture, matched: &[JsStr], meter: Option<&Meter>) -> Decision {
    let volume = meter.map(|m| (m.session, m.window));
    let level_value = |doc: &JsStr| g.setting("cost", doc);
    let watchers: Vec<JsStr> = if g.after.is_none() { matched.iter().filter(|d| !matches!(level_value(d), JsValue::Null)).cloned().collect() } else { Vec::new() };
    if watchers.is_empty() {
        return decide_over(g, matched, volume);
    }
    let zero = |_: &JsStr| 0.0;
    let size: &dyn Fn(&JsStr) -> f64 = meter.map_or(&zero, |m| m.size);
    let watching: HashSet<&JsStr> = watchers.iter().collect();
    let unwatched: Vec<JsStr> = matched.iter().filter(|d| !watching.contains(d)).cloned().collect();
    let gesture = total(&decide_over(g, &unwatched, volume).inject, size);
    let mut reading = Reading { gesture, session: meter.map_or(0.0, |m| m.session) + gesture, share: None };
    let meter_share = watchers.iter().any(|d| level_value(d).get("share").is_some());
    if meter_share {
        reading.share = share_of(reading.session, meter.and_then(|m| m.window));
    }
    let awake: Vec<JsStr> = watchers.iter().filter(|d| crossed(&level_of(&level_value(d)), &reading)).cloned().collect();
    let awake_set: HashSet<&JsStr> = awake.iter().collect();
    let chosen: Vec<JsStr> = matched.iter().filter(|d| !watching.contains(d) || awake_set.contains(d)).cloned().collect();
    let mut out = decide_over(g, &chosen, volume);
    out.meter = Some((reading, awake));
    out.meter_share = meter_share;
    out
}

/// `config.defaults[source]` as the gate reads it (exposed for the adapters' badges).
pub fn category_defaults(config: &JsValue, source: &JsValue) -> JsValue {
    defaults_of(config, source)
}

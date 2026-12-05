//! The complete decision: what is delivered, what the memory becomes, what the gesture may do.
//! Positions of the arguments are the contract the differential relies on; the names are ours.

use crate::cascade::{answer_filter_of, answer_satisfies, category_excluded_spec, resolve, restricts_identity, target_excluded};
use crate::words::{WORDS_OF_RHYTHM, far_enough, field, filled, is_text, key, part_of_the_window, step_reached_at};
use ctxroute_jsops::{prop, to_number, truthy};
use ctxroute_jsvalue::{Indent, JsObject, JsStr, JsValue, stringify};
use std::collections::HashSet;

/// What each doc weighs and what the context already received; `window` is known only once the
/// compaction window has been observed.
pub struct Gauge<'a> {
    /// Characters the context received before this action.
    pub received: f64,
    /// The compaction window, once observed.
    pub window: Option<f64>,
    /// What one doc weighs, in characters.
    pub weight: Weigh<'a>,
}

/// How a doc's weight is read.
pub type Weigh<'a> = &'a dyn Fn(&JsStr) -> f64;

/// The facts of one gesture, borrowed for the whole decision.
struct Facts<'a> {
    cfg: &'a JsValue,
    entries: &'a JsValue,
    before: &'a JsValue,
    turns: &'a JsValue,
    owner_of: &'a JsValue,
    actor: &'a JsValue,
    session: &'a JsValue,
    answered: Option<&'a JsValue>,
    gauge: Option<&'a Gauge<'a>>,
}

impl Facts<'_> {
    fn entry(&self, name: &JsStr) -> JsValue {
        match truthy(self.entries) {
            true => prop(self.entries, name),
            false => JsValue::Undefined,
        }
    }
    fn owner(&self, name: &JsStr) -> JsValue {
        match truthy(self.owner_of) {
            true => prop(self.owner_of, name),
            false => JsValue::Undefined,
        }
    }
    fn resolved(&self, setting: &str, name: &JsStr) -> JsValue {
        resolve(setting, self.cfg, &self.entry(name), &self.owner(name))
    }
    /// Under pressure, the step the context reached speaks first for every rhythm word it names.
    fn setting(&self, word: &str, name: &JsStr) -> JsValue {
        let held = self.gauge.and_then(|g| filled(g.received, g.window));
        if WORDS_OF_RHYTHM.contains(&word)
            && let Some(step) = step_reached_at(&self.resolved("tiers", name), held)
        {
            let said = field(&step, word);
            if !matches!(said, JsValue::Undefined) {
                return said;
            }
        }
        self.resolved(word, name)
    }
}

fn text(t: &str) -> JsValue {
    JsValue::String(key(t))
}

fn object(fields: Vec<(&str, JsValue)>) -> JsObject {
    fields.into_iter().fold(JsObject::new(), |mut o, (k, v)| {
        o.insert(key(k), v);
        o
    })
}

/// The names that pass, in their order.
fn keep(names: &[JsStr], passes: impl Fn(&JsStr) -> bool) -> Vec<JsStr> {
    let mut staying = Vec::with_capacity(names.len());
    for name in names {
        if passes(name) {
            staying.push(name.clone());
        }
    }
    staying
}

/// The drift of a doc in its own unit; never seen = zero drift.
fn drift(unit: &JsValue, memo: &JsValue, turns: &JsValue) -> f64 {
    if !truthy(memo) {
        return 0.0;
    }
    if is_text(unit, "turn") { to_number(turns) - to_number(&field(memo, "turn")) } else { to_number(&field(memo, "sinceLastCall")) }
}

/// Delivered? `dumb` always; a first time always; then only `smart` past its threshold.
fn hands_over(mode: &JsValue, seen: bool, drift: f64, threshold: f64) -> bool {
    is_text(mode, "dumb") || !seen || (is_text(mode, "smart") && drift >= threshold)
}

/// The model of `gate.decide`: what is delivered, the memory after, the decision, and the meter
/// reading when a doc watches the volume.
#[allow(clippy::too_many_arguments)]
pub fn decide(
    cfg: &JsValue,
    declared: &JsValue,
    selected: &[JsStr],
    before: &JsValue,
    turns: &JsValue,
    owner_of: &JsValue,
    actor: &JsValue,
    session: &JsValue,
    answered: Option<&JsValue>,
    gauge: Option<&Gauge>,
) -> JsValue {
    let f = Facts { cfg, entries: declared, before, turns, owner_of, actor, session, answered, gauge };
    let level = |name: &JsStr| f.resolved("cost", name);
    // Before the action runs, the docs that watch a volume wait for it; after, none does.
    let mut watching = Vec::new();
    if answered.is_none() {
        watching.extend(selected.iter().filter(|n| level(n) != JsValue::Null).cloned());
    }
    if watching.is_empty() {
        return JsValue::Object(judge(&f, selected));
    }
    // What the action delivers if nobody watches: that, and only that, is the volume.
    let on_watch: HashSet<&JsStr> = watching.iter().collect();
    let plain = keep(selected, |n| !on_watch.contains(n));
    let delivered = judge(&f, &plain).get(&key("inject")).and_then(JsValue::as_array).map(<[JsValue]>::to_vec).unwrap_or_default();
    let this_action = delivered.iter().filter_map(JsValue::as_str).fold(0.0, |sum, n| sum + gauge.map_or(0.0, |g| (g.weight)(n)));
    let context = gauge.map_or(0.0, |g| g.received) + this_action;
    let asks_share = watching.iter().any(|n| !matches!(field(&level(n), "share"), JsValue::Undefined));
    let held = filled(context, gauge.and_then(|g| g.window));
    let above = |n: &JsStr| {
        let l = level(n);
        let (gesture, whole, share) = (field(&l, "gesture"), field(&l, "session"), field(&l, "share"));
        (!matches!(gesture, JsValue::Undefined) && this_action > to_number(&gesture))
            || (!matches!(whole, JsValue::Undefined) && context > to_number(&whole))
            || (held.is_some_and(|h| part_of_the_window(&share).is_some_and(|p| h > p)))
    };
    let raised = keep(&watching, above);
    let risen: HashSet<&JsStr> = raised.iter().collect();
    let admitted = keep(selected, |n| !on_watch.contains(n) || risen.contains(n));
    let mut reading = vec![("gesture", JsValue::Number(this_action)), ("session", JsValue::Number(context))];
    if asks_share {
        reading.push(("share", JsValue::from(held)));
    }
    reading.push(("awake", JsValue::texts(&raised)));
    let mut out = judge(&f, &admitted);
    out.insert(key("meter"), JsValue::Object(object(reading)));
    JsValue::Object(out)
}

/// Which bin a selected doc lands in, decided in this order; every doc lands in exactly one.
#[derive(PartialEq)]
enum Bin {
    Elsewhere,
    Target,
    Category,
    Unreported,
    Kept,
}

fn bin_of(f: &Facts, name: &JsStr) -> Bin {
    let filter = answer_filter_of(f.cfg, &f.entry(name), &f.owner(name));
    if (filter != JsValue::Null) != f.answered.is_some() {
        return Bin::Elsewhere;
    }
    if target_excluded(f.cfg, &f.owner(name), f.actor) {
        return Bin::Target;
    }
    if category_excluded_spec(f.cfg, &f.entry(name), &f.owner(name), f.session) {
        return if restricts_identity(f.cfg, &f.entry(name), &f.owner(name)) { Bin::Unreported } else { Bin::Category };
    }
    match f.answered {
        Some(a) if !answer_satisfies(&filter, &field(a, "response")) => Bin::Elsewhere,
        _ => Bin::Kept,
    }
}

fn judge(f: &Facts, selected: &[JsStr]) -> JsObject {
    let after = f.answered.is_some();
    let bins: Vec<(Bin, &JsStr)> = selected.iter().map(|n| (bin_of(f, n), n)).collect();
    let of = |b: Bin| bins.iter().filter(|(x, _)| *x == b).map(|(_, n)| (*n).clone()).collect::<Vec<_>>();
    let staying = of(Bin::Kept);
    let in_gesture: HashSet<&JsStr> = staying.iter().collect();
    let memory_before = f.before.spread();
    let mut memory_after = JsObject::new();
    // A foreign gesture moves ONE quantity, the drift, and only of a doc that could spend it.
    for (name, memo) in memory_before.iter() {
        let spends = is_text(&f.setting("mode", name), "smart") && is_text(&f.setting("driftUnit", name), "tool");
        let next = if truthy(memo) && spends && !in_gesture.contains(name) && !after {
            let mut moved = memo.spread();
            moved.insert(key("sinceLastCall"), ctxroute_jsops::plus_one(&field(memo, "sinceLastCall")));
            JsValue::Object(moved)
        } else {
            memo.clone()
        };
        memory_after.insert(name.clone(), next);
    }
    // The alternation is a property of the GESTURE: a retry of any refusal always passes.
    let retry = staying.iter().any(|n| truthy(&f.setting("enforce", n)) && truthy(&prop(f.before, n)) && truthy(&field(&prop(f.before, n), "denied")));
    let mut handed: Vec<JsStr> = Vec::new();
    let mut refusing: HashSet<JsStr> = HashSet::new();
    let mut crossed: Vec<JsValue> = Vec::new();
    let held = f.gauge.and_then(|g| filled(g.received, g.window));
    for name in &staying {
        let memo = prop(f.before, name);
        let mode = f.setting("mode", name);
        let enforces = f.setting("enforce", name);
        let distance = if f.gauge.is_some() { f.setting("gap", name) } else { JsValue::Null };
        let last_at = if truthy(&memo) { field(&memo, "at") } else { JsValue::Undefined };
        let spaced_out = distance == JsValue::Null
            || matches!(last_at, JsValue::Undefined)
            || f.gauge.is_some_and(|g| far_enough(&distance, g.received - to_number(&last_at), g.window));
        // The LOCK: under the extreme step the doc turns every gesture away and is always handed over.
        let walled = !after && is_text(&enforces, "lock");
        let seen = truthy(&memo) && truthy(&field(&memo, "seen"));
        let delivered = walled
            || (spaced_out && hands_over(&mode, seen, drift(&f.setting("driftUnit", name), &memo, f.turns), to_number(&f.setting("threshold", name))));
        if delivered {
            handed.push(name.clone());
        }
        if walled || (delivered && truthy(&enforces) && !retry && !after) {
            refusing.insert(name.clone());
        }
        let steps = f.resolved("tiers", name);
        let has_steps = f.gauge.is_some() && steps != JsValue::Null;
        if is_text(&mode, "dumb") && !truthy(&enforces) && distance == JsValue::Null && !has_steps {
            continue;
        }
        let mut recalled = if spaced_out || walled {
            object(vec![("seen", JsValue::Bool(true)), ("sinceLastCall", JsValue::Number(0.0)), ("turn", f.turns.clone())])
        } else {
            memo.spread()
        };
        if truthy(&enforces) {
            recalled.insert(key("denied"), JsValue::Bool(refusing.contains(name)));
        }
        let handed_at = if delivered { f.gauge.map_or(JsValue::Undefined, |g| JsValue::Number(g.received)) } else { last_at };
        if distance != JsValue::Null && !matches!(handed_at, JsValue::Undefined) {
            recalled.insert(key("at"), handed_at);
        }
        recalled.remove(&key("tier"));
        if has_steps {
            let under = step_reached_at(&steps, held);
            if let Some(step) = &under {
                recalled.insert(key("tier"), field(step, "share"));
            }
            let was = if truthy(&memo) { field(&memo, "tier") } else { JsValue::Undefined };
            let stayed = match recalled.get(&key("tier")) {
                Some(now) => ctxroute_jsops::strict_equals(&was, now),
                None => matches!(was, JsValue::Undefined),
            };
            if !stayed {
                let share = under.map_or(JsValue::Null, |s| field(&s, "share"));
                crossed.push(JsValue::Object(object(vec![("doc", JsValue::String(name.clone())), ("share", share)])));
            }
        }
        memory_after.insert(name.clone(), JsValue::Object(recalled));
    }
    // `changed` is a question about the RESULT: did any remembered value move?
    let json = |o: &JsObject, n: &JsStr| o.get(n).and_then(|v| stringify(v, Indent::None));
    let changed = memory_before.iter().chain(memory_after.iter()).any(|(n, _)| json(&memory_before, n) != json(&memory_after, n));
    // THREE decisions, never four; nothing is refused when nothing is handed over.
    let decision = match (handed.len(), refusing.len()) {
        (0, _) => "none",
        (_, 0) => "allow",
        _ => "deny",
    };
    // A caller without the lock never delivers `once` (unrecorded, it would come again) and never refuses.
    let lockless = keep(&handed, |n| !is_text(&f.setting("mode", n), "once"));
    let lockless_decision = match lockless.first() {
        Some(_) => "allow",
        None => "none",
    };
    object(vec![
        ("decision", text(decision)),
        ("inject", JsValue::texts(&handed)),
        ("injectLockless", JsValue::texts(&lockless)),
        ("decisionLockless", text(lockless_decision)),
        ("state", JsValue::Object(memory_after)),
        ("changed", JsValue::Bool(changed)),
        ("filteredOut", JsValue::texts(&of(Bin::Target))),
        ("categoryOut", JsValue::texts(&of(Bin::Category))),
        ("crossed", JsValue::Array(crossed)),
    ])
}

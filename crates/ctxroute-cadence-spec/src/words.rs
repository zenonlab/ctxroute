//! What each word of the cadence ACCEPTS, said from the intention: the validity of a value at a
//! stage of the cascade, and the shapes the volume and pressure words read.

use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use std::collections::HashSet;

/// The three cadences: always, once, after a drift.
pub fn is_mode(v: &JsValue) -> bool {
    is_text(v, "smart") || is_text(v, "once") || is_text(v, "dumb")
}
const DRIFT_UNITS: [&str; 2] = ["tool", "turn"];
/// The words a pressure step may name: rhythm words, and nothing else.
pub(crate) const WORDS_OF_RHYTHM: [&str; 5] = ["driftUnit", "enforce", "gap", "mode", "threshold"];

pub(crate) fn key(k: &str) -> JsStr {
    JsStr::from(k)
}

pub(crate) fn field(v: &JsValue, k: &str) -> JsValue {
    prop(v, &key(k))
}

pub(crate) fn is_text(v: &JsValue, text: &str) -> bool {
    matches!(v, JsValue::String(t) if t.eq_ascii(text))
}

pub(crate) fn plain(v: &JsValue) -> Option<&JsObject> {
    v.as_object()
}

/// A whole number of ticks or characters, strictly positive (`% 1 === 0` refuses fractions, NaN
/// and the infinities; `> 0` refuses 0 and -0).
fn whole_above_zero(v: &JsValue) -> bool {
    matches!(v, JsValue::Number(n) if n % 1.0 == 0.0 && *n > 0.0)
}

/// A word: a string holding at least one non-blank character.
fn word(v: &JsValue) -> bool {
    matches!(v, JsValue::String(t) if !t.is_blank())
}

/// A share of the compaction window: a percentage, more than nothing, at most the whole window.
pub fn part_of_the_window(written: &JsValue) -> Option<f64> {
    let JsValue::String(t) = written else { return None };
    let units = t.units();
    let digits = units.strip_suffix(&[u16::from(b'%')])?;
    let is_digit = |u: &u16| (u16::from(b'0')..=u16::from(b'9')).contains(u);
    let (whole, fraction) = match digits.iter().position(|u| *u == u16::from(b'.')) {
        Some(dot) => (&digits[..dot], Some(&digits[dot + 1..])),
        None => (digits, None),
    };
    if whole.is_empty() || !whole.iter().all(is_digit) || fraction.is_some_and(|f| f.is_empty() || !f.iter().all(is_digit)) {
        return None;
    }
    let value: f64 = String::from_utf16_lossy(digits).parse().ok()?;
    (value > 0.0 && value <= 100.0).then_some(value)
}

/// How much of the window `characters` fill; unknown until the window has been observed.
pub(crate) fn filled(characters: f64, window: Option<f64>) -> Option<f64> {
    window.filter(|w| *w > 0.0).map(|w| (characters * 100.0) / w)
}

/// A value is ACCEPTED at a stage only if it is valid FOR THAT SETTING.
pub(crate) fn valid(setting: &str, v: &JsValue) -> bool {
    match setting {
        "mode" => is_mode(v),
        "threshold" => whole_above_zero(v),
        "driftUnit" => DRIFT_UNITS.iter().any(|u| is_text(v, u)),
        // An explicit `false` is a VALUE: the only way to leave a `defaults.{source}.enforce: true`.
        "enforce" => matches!(v, JsValue::Bool(_)),
        "category" => {
            let conditions = conditions_of(v);
            !conditions.is_empty() && conditions.iter().all(|c| c.iter().all(satisfiable))
        }
        "response" => answer_filter_is_well_formed(v),
        "cost" => volume_level_is_well_formed(v),
        "gap" => distance_is_well_formed(v),
        "tiers" => pressure_steps_are_well_formed(v),
        _ => false,
    }
}

/// Steps of pressure: each a distinct part of the window and the rhythm words it changes, the
/// enforcement word also accepting `"lock"`.
fn pressure_steps_are_well_formed(steps: &JsValue) -> bool {
    let Some(list) = steps.as_array() else { return false };
    if list.is_empty() {
        return false;
    }
    let mut parts = HashSet::new();
    for step in list {
        let Some(part) = plain(step).and_then(|_| part_of_the_window(&field(step, "share"))) else { return false };
        if !parts.insert(part.to_bits()) {
            return false;
        }
    }
    list.iter().all(|step| {
        plain(step).is_some_and(|o| {
            o.iter().all(|(w, value)| {
                let w = w.to_utf8_lossy();
                w == "share" || (WORDS_OF_RHYTHM.contains(&w.as_str()) && (valid(&w, value) || (w == "enforce" && is_text(value, "lock"))))
            })
        })
    })
}

/// The highest step the held part reaches; none while the part held is unknown.
pub(crate) fn step_reached_at(steps: &JsValue, held: Option<f64>) -> Option<JsValue> {
    let (list, held) = (steps.as_array()?, held?);
    let part = |s: &JsValue| part_of_the_window(&field(s, "share")).unwrap_or(f64::NAN);
    list.iter().filter(|s| held >= part(s)).max_by(|a, b| part(a).total_cmp(&part(b))).cloned()
}

/// A distance in volume: `chars` (whole, positive) and/or `share` (of the window), nothing else.
fn distance_is_well_formed(d: &JsValue) -> bool {
    let Some(o) = plain(d) else { return false };
    !o.is_empty()
        && o.iter().all(|(n, v)| (n.eq_ascii("chars") && whole_above_zero(v)) || (n.eq_ascii("share") && part_of_the_window(v).is_some()))
}

/// Has the context received enough since the last handover? A part that cannot be measured holds
/// nothing back.
pub(crate) fn far_enough(distance: &JsValue, received_since: f64, window: Option<f64>) -> bool {
    let chars = field(distance, "chars");
    if !matches!(chars, JsValue::Undefined) && received_since < ctxroute_jsops::to_number(&chars) {
        return false;
    }
    let share = field(distance, "share");
    if matches!(share, JsValue::Undefined) {
        return true;
    }
    match filled(received_since, window) {
        None => true,
        Some(part) => part_of_the_window(&share).is_some_and(|wanted| part >= wanted),
    }
}

/// A level of characters: `gesture`/`session` (whole, positive) and/or `share`, nothing else.
fn volume_level_is_well_formed(level: &JsValue) -> bool {
    let Some(o) = plain(level) else { return false };
    !o.is_empty()
        && o.iter().all(|(n, v)| {
            if n.eq_ascii("share") {
                part_of_the_window(v).is_some()
            } else {
                (n.eq_ascii("gesture") || n.eq_ascii("session")) && whole_above_zero(v)
            }
        })
}

/// A filter on the answer: `scope` (a flat word list, or a list of non-empty word lists) and/or
/// `exclude` (a flat word list), each one saying something.
fn answer_filter_is_well_formed(v: &JsValue) -> bool {
    let Some(o) = plain(v) else { return false };
    if o.iter().any(|(n, _)| !n.eq_ascii("scope") && !n.eq_ascii("exclude")) {
        return false;
    }
    let word_list = |l: &JsValue| l.as_array().is_some_and(|l| l.iter().all(word));
    let group = |item: &JsValue| item.as_array().is_some_and(|g| !g.is_empty() && g.iter().all(word));
    let scope = o.get(&key("scope"));
    let scope_ok = scope.is_none_or(|s| word_list(s) || s.as_array().is_some_and(|l| l.iter().all(group)));
    let exclude_ok = o.get(&key("exclude")).is_none_or(word_list);
    let each_says_something = !o.is_empty() && o.iter().all(|(_, v)| v.as_array().is_some_and(|l| !l.is_empty()));
    scope_ok && exclude_ok && each_says_something
}

/// One condition of `category`: the words it names, `-name` forbidding.
pub type Condition = Vec<JsStr>;

/// A `category` value as its CONDITIONS: a lone word is one condition of one word; a flat list is
/// ONE condition (an OR); a list of lists is several (an AND). Blank words are skipped; a mix of
/// words and conditions means nothing.
pub(crate) fn conditions_of(v: &JsValue) -> Vec<Condition> {
    let words = |l: &[JsValue]| l.iter().filter(|w| word(w)).filter_map(|w| w.as_str().cloned()).collect::<Vec<_>>();
    let Some(list) = v.as_array() else {
        return v.as_str().filter(|_| word(v)).map(|w| vec![vec![w.clone()]]).unwrap_or_default();
    };
    let nested: Vec<&[JsValue]> = list.iter().filter_map(JsValue::as_array).collect();
    if nested.is_empty() {
        let single = words(list);
        return if single.is_empty() { Vec::new() } else { vec![single] };
    }
    if nested.len() < list.len() {
        return Vec::new();
    }
    let all: Vec<Condition> = nested.into_iter().map(words).collect();
    if all.iter().any(Vec::is_empty) { Vec::new() } else { all }
}

/// The identity space a name belongs to; None for a name a policy declares.
pub(crate) fn space_of(name: &JsStr) -> Option<&'static str> {
    ["role", "type", "depth"].into_iter().find(|space| name.starts_with(&key(&format!("{space}:"))))
}

pub(crate) fn bare_word(w: &JsStr) -> JsStr {
    if w.starts_with(&key("-")) { w.substring(1, None) } else { w.clone() }
}

/// Could SOME context ever carry this word? A depth never (no harness names a parent), a role is
/// one of two, a type needs a name.
fn satisfiable(w: &JsStr) -> bool {
    let name = bare_word(w);
    if name.is_blank() || name.starts_with(&key("-")) {
        return false;
    }
    match space_of(&name) {
        Some("depth") => false,
        Some("role") => name.eq_ascii("role:main") || name.eq_ascii("role:subagent"),
        Some(_) => !name.substring(5, None).is_blank(),
        None => true,
    }
}

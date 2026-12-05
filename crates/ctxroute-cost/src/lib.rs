//! `cost` (port of `src/cost-pure.js`, same verdicts and the same bytes).
//! `cost` publishes the FACT (how many characters an action delivers) and never reduces a
//! delivery.
//! The unit is the character, the only one the engine knows exactly.
//! WARNING: a level is crossed only when the reading is strictly ABOVE it (a threshold is what
//! still fits).
#![forbid(unsafe_code)]

use ctxroute_jsvalue::{JsObject, JsStr, JsValue, number_to_string};
use std::collections::HashSet;

const LEVELS: [&str; 3] = ["gesture", "session", "share"];

/// The words that arm the volume count (`cost-pure.VOLUME_WORDS`).
pub const VOLUME_WORDS: [&str; 3] = ["cost", "gap", "tiers"];
/// The GLOBAL stage of the volume words, under its config key (`cost` has none).
pub const GLOBAL_VOLUME_KEYS: [&str; 2] = ["defaultGap", "defaultTiers"];

/// `collect-core.volumeWatched`'s per-doc test: the TEXT names a volume word followed by `:`
/// (the cheap filter, applied first as in Node) AND its parsed frontmatter declares that word.
/// `data` is called only when the text passes the filter.
pub fn doc_declares_volume(text: &JsValue, data: impl FnOnce() -> JsValue) -> bool {
    let Some(text) = text.as_str() else { return false };
    VOLUME_WORDS.iter().any(|w| text.includes(&JsStr::from(format!("{w}:").as_str()))) && watched(&JsValue::Object(JsObject::new()), &[data()])
}

/// A share of the compaction window written `"N%"` (0 < N <= 100, decimals allowed), else None.
pub fn percent(v: Option<&JsValue>) -> Option<f64> {
    let text = v?.as_str()?.to_utf8_lossy();
    let digits = text.strip_suffix('%')?;
    let (whole, frac) = match digits.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (digits, None),
    };
    let all_digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(whole) || frac.is_some_and(|f| !all_digits(f)) {
        return None;
    }
    let n: f64 = digits.parse().ok()?;
    (n > 0.0 && n <= 100.0).then_some(n)
}

/// `chars` as a part of the window, in percent; None when the window is unknown.
pub fn share_of(chars: f64, window: Option<f64>) -> Option<f64> {
    window.filter(|w| *w > 0.0).map(|w| (chars * 100.0) / w)
}

/// A declared level: `{"gesture": N}` and/or `{"session": N}`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    pub gesture: Option<f64>,
    pub session: Option<f64>,
    /// The `share` level, already read as a percentage.
    pub share: Option<f64>,
}

/// What an action delivers and what this context already received, in characters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub gesture: f64,
    pub session: f64,
    /// The session as a part of the window; None when absent or unknown (crosses nothing).
    pub share: Option<f64>,
}

fn is_object(v: &JsValue) -> bool {
    matches!(v, JsValue::Object(_) | JsValue::Array(_))
}

/// The refusal of a malformed `cost` (named by `word`), None when well formed.
pub fn form_error(v: &JsValue, word: &str) -> Option<String> {
    let Some(obj) = v.as_object() else {
        return Some(format!(
            "`{word}` must be an INLINE JSON object, e.g. {word}: {{\"gesture\": 40000}} \u{2014} `gesture`/`session` in characters, `share` as \"N%\""
        ));
    };
    let unknown: Vec<String> = obj.iter().map(|(k, _)| k.to_utf8_lossy()).filter(|k| !LEVELS.contains(&k.as_str())).collect();
    if !unknown.is_empty() {
        return Some(format!("`{word}`: unknown key(s) {} (known: gesture, session, share)", unknown.join(", ")));
    }
    if obj.is_empty() {
        return Some(format!("`{word}` must carry `gesture`, `session` and/or `share` \u{2014} an empty threshold says nothing"));
    }
    let whole = |x: &JsValue| x.as_f64().is_some_and(|n| n.is_finite() && n.trunc() == n && n >= 1.0);
    if obj.iter().any(|(k, x)| k.to_utf8_lossy() != "share" && !whole(x)) {
        return Some(format!("`{word}`: `gesture`/`session` must be a whole number of characters, 1 or more"));
    }
    if v.get("share").is_some() && percent(v.get("share")).is_none() {
        return Some(format!("`{word}`: `share` must be a percentage of the compaction window, \"N%\" with 0 < N <= 100"));
    }
    None
}

/// The level a well-formed value declares.
pub fn level_of(v: &JsValue) -> Level {
    let get = |k: &str| v.get(k).and_then(JsValue::as_f64);
    Level { gesture: get("gesture"), session: get("session"), share: percent(v.get("share")) }
}

pub fn total(docs: &[JsStr], size: impl Fn(&JsStr) -> f64) -> f64 {
    // WARNING: never `.sum()`: an empty f64 sum is -0.0 in Rust, Node's reduce from 0 gives +0
    // (SameValue tells them apart, and the reading is a returned value).
    docs.iter().map(size).fold(0.0, |acc, x| acc + x)
}

/// True as soon as ONE declared level is strictly below its reading.
pub fn crossed(level: &Level, reading: &Reading) -> bool {
    level.gesture.is_some_and(|l| reading.gesture > l)
        || level.session.is_some_and(|l| reading.session > l)
        || level.share.is_some_and(|l| reading.share.is_some_and(|r| r > l))
}

/// Is at least one doc above its level really delivered?
pub fn delivers(delivered: &[JsStr], awake: &[JsStr]) -> bool {
    let above: HashSet<&JsStr> = awake.iter().collect();
    delivered.iter().any(|d| above.contains(d))
}

/// Does anything declare `cost` (one of the config's `defaults` stages, a doc)?
pub fn watched(config: &JsValue, decls: &[JsValue]) -> bool {
    let declares = |d: &JsValue| is_object(d) && VOLUME_WORDS.iter().any(|w| d.get(w).is_some());
    let values = |key: &str| -> Vec<&JsValue> {
        match config.get(key) {
            Some(JsValue::Object(o)) => o.iter().map(|(_, v)| v).collect(),
            Some(JsValue::Array(a)) => a.iter().collect(),
            _ => Vec::new(),
        }
    };
    decls.iter().any(declares)
        || values("defaults").into_iter().any(declares)
        || values("skills").into_iter().any(declares)
        || (is_object(config) && GLOBAL_VOLUME_KEYS.iter().any(|k| config.get(k).is_some()))
}

fn label(labels: &impl Fn(&JsStr) -> Option<String>, doc: &JsStr) -> String {
    labels(doc).unwrap_or_else(|| "undefined".into())
}

/// The line a delivered `cost` doc carries: the numbers and the three heaviest docs.
pub fn report(reading: &Reading, docs: &[JsStr], size: impl Fn(&JsStr) -> f64, labels: impl Fn(&JsStr) -> Option<String>) -> String {
    let mut ranked: Vec<&JsStr> = docs.iter().collect();
    ranked.sort_by(|a, b| size(b).partial_cmp(&size(a)).unwrap_or(std::cmp::Ordering::Equal));
    let heaviest: Vec<String> =
        ranked.iter().take(3).map(|d| format!("{} {} c", label(&labels, d), number_to_string(size(d)))).collect();
    let share = reading.share.map(|s| format!(" ({}% of the compaction window)", number_to_string(s.floor()))).unwrap_or_default();
    format!(
        "[cost: this action {} c, since the last compaction {} c{share}, heaviest: {}]",
        number_to_string(reading.gesture),
        number_to_string(reading.session),
        heaviest.join(", ")
    )
}

const GAP_KEYS: [&str; 2] = ["chars", "share"];

/// The refusal of a malformed `gap`, None when well formed.
pub fn gap_form_error(v: &JsValue) -> Option<String> {
    let Some(obj) = v.as_object() else {
        return Some("`gap` must be an INLINE JSON object, e.g. gap: {\"chars\": 20000} \u{2014} `chars` in characters and/or `share` as \"N%\"".into());
    };
    let unknown: Vec<String> = obj.iter().map(|(k, _)| k.to_utf8_lossy()).filter(|k| !GAP_KEYS.contains(&k.as_str())).collect();
    if !unknown.is_empty() {
        return Some(format!("`gap`: unknown key(s) {} (known: chars, share)", unknown.join(", ")));
    }
    if obj.is_empty() {
        return Some("`gap` must carry `chars` and/or `share` \u{2014} an empty gap says nothing".into());
    }
    if let Some(c) = v.get("chars") {
        if !c.as_f64().is_some_and(|n| n.is_finite() && n.trunc() == n && n >= 1.0) {
            return Some("`gap`: `chars` must be a whole number of characters, 1 or more".into());
        }
    }
    if v.get("share").is_some() && percent(v.get("share")).is_none() {
        return Some("`gap`: `share` must be a percentage of the compaction window, \"N%\" with 0 < N <= 100".into());
    }
    None
}

/// Is the distance since the doc's last delivery covered? An unknown window never withholds.
pub fn gap_met(gap: &JsValue, since: f64, window: Option<f64>) -> bool {
    if let Some(chars) = gap.get("chars").and_then(JsValue::as_f64) {
        if since < chars {
            return false;
        }
    }
    let Some(wanted) = gap.get("share").map(|_| percent(gap.get("share")).unwrap_or(0.0)) else { return true };
    share_of(since, window).is_none_or(|s| s >= wanted)
}

/// The tier reached at `share`: the one with the highest share at or below it; None below them
/// all or when the share is unknown.
pub fn active_tier(tiers: &[JsValue], share: Option<f64>) -> Option<&JsValue> {
    let share = share?;
    let mut best: Option<(&JsValue, f64)> = None;
    for tier in tiers {
        if let Some(at) = percent(tier.get("share")) {
            if share >= at && best.is_none_or(|(_, b)| at > b) {
                best = Some((tier, at));
            }
        }
    }
    best.map(|(t, _)| t)
}

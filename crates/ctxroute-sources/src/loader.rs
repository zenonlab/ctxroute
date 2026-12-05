//! The file corpus as ORDERED rules (port of `src/loader.js`): each valid frontmatter gives its
//! rules (per-entry `rules`, else one per `match` pattern) with the cascaded filters, sorted per
//! RULE by `rank` (an entry's own rank, else its doc's, else after every ranked one), then by
//! doc id in code-unit order; the sort is stable.
//! WARNING: `rulesOfDecl` is the ONLY road from a written frontmatter to a decision: an operator
//! missing here is inert in the whole corpus (the `keys` defect of 19/08). `keys` always rides
//! on the rule, even undefined. An invalid frontmatter is inert HERE and red at the lint.

use ctxroute_frontmatter::{parse, validate};
use ctxroute_jsops::{prop, to_js_string, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_match::inherit_filters;
use std::cmp::Ordering;
use std::sync::LazyLock;

// The keys read on every rule of every doc, built ONCE: a literal `"rank".into()` allocated a
// fresh string per read, 12,728 rules times several reads on the real corpus (measured
// 2026-11-26, part of the 0.13 s this file cost a cold process).
static RANK: LazyLock<JsStr> = LazyLock::new(|| JsStr::from("rank"));
static DOC: LazyLock<JsStr> = LazyLock::new(|| JsStr::from("doc"));
static DATA: LazyLock<JsStr> = LazyLock::new(|| JsStr::from("data"));
static PATTERN: LazyLock<JsStr> = LazyLock::new(|| JsStr::from("pattern"));
static RULES: LazyLock<JsStr> = LazyLock::new(|| JsStr::from("rules"));
static MATCH: LazyLock<JsStr> = LazyLock::new(|| JsStr::from("match"));

fn with_filters(head: Vec<(&str, JsValue)>, from: &JsValue, defaults: &JsValue) -> JsObject {
    let mut out = JsObject::new();
    head.into_iter().for_each(|(k, v)| out.insert(k.into(), v));
    inherit_filters(from, defaults).iter().for_each(|(k, v)| out.insert(k.clone(), v.clone()));
    out
}

/// The rules one frontmatter declares (`rank` kept on a per-entry rule that numbers it).
pub fn rules_of_decl(data: &JsValue, doc: &JsValue, defaults: &JsValue) -> Vec<JsValue> {
    if let JsValue::Array(entries) = prop(data, &RULES) {
        return entries
            .iter()
            .map(|r| {
                let mut out = with_filters(vec![("pattern", prop(r, &PATTERN)), ("doc", doc.clone())], r, defaults);
                if let rank @ JsValue::Number(_) = prop(r, &RANK) {
                    out.insert("rank".into(), rank);
                }
                JsValue::Object(out)
            })
            .collect();
    }
    let patterns = match prop(data, &MATCH) {
        JsValue::Undefined => return Vec::new(),
        JsValue::Array(list) => list,
        one => vec![one],
    };
    patterns.iter().map(|p| JsValue::Object(with_filters(vec![("pattern", JsValue::String(to_js_string(p))), ("doc", doc.clone())], data, defaults))).collect()
}

fn rank_of(v: &JsValue) -> Option<f64> {
    match prop(v, &RANK) {
        JsValue::Number(n) => Some(n),
        _ => None,
    }
}

/// `(a.rank - b.rank) || (a.doc < b.doc ? -1 : a.doc > b.doc ? 1 : 0)`: a NaN or zero difference
/// (two infinite ranks) falls through to the doc id.
fn order(a: &(f64, JsValue), b: &(f64, JsValue)) -> Ordering {
    let diff = a.0 - b.0;
    if diff != 0.0 && !diff.is_nan() {
        return if diff < 0.0 { Ordering::Less } else { Ordering::Greater };
    }
    let (da, db) = (to_js_string(&a.1), to_js_string(&b.1));
    da.units().cmp(db.units())
}

/// The ordered rules of already parsed docs (`[{doc, data}]`); a doc without a string id or
/// with an invalid frontmatter is skipped.
pub fn rules_from_parsed(parsed: &JsValue, defaults: &JsValue) -> Vec<JsValue> {
    rules_from(parsed, defaults, true)
}

/// `rules_from_parsed` for docs the caller has ALREADY validated and kept only when valid: the
/// file adapter validates every frontmatter once for its declarations, and validating it again
/// here cost a cold process 48 ms on the real 3,278-doc corpus (measured 2026-11-26).
/// WARNING: hand it an unvalidated doc and an invalid frontmatter becomes rules; the caller owns
/// that filter, with the SAME `validate`.
pub fn rules_from_valid(parsed: &JsValue, defaults: &JsValue) -> Vec<JsValue> {
    rules_from(parsed, defaults, false)
}

fn rules_from(parsed: &JsValue, defaults: &JsValue, check: bool) -> Vec<JsValue> {
    let Some(list) = parsed.as_array() else { return Vec::new() };
    order_rules(list.iter().flat_map(|d| ranked_rules_of(d, defaults, check)).collect())
}

/// ONE already validated doc's share of `rules_from_valid`: its rules, each with its rank, in
/// the doc's own order. Concatenated in corpus order then handed to `order_rules`, they give
/// exactly `rules_from_valid` (a caller may compute the docs in parallel; this crate never does).
/// WARNING: same contract as `rules_from_valid`: the caller validated the doc.
pub fn ranked_rules_of_valid(d: &JsValue, defaults: &JsValue) -> Vec<(f64, JsValue, JsValue)> {
    ranked_rules_of(d, defaults, false)
}

fn ranked_rules_of(d: &JsValue, defaults: &JsValue, check: bool) -> Vec<(f64, JsValue, JsValue)> {
    if !truthy(d) {
        return Vec::new();
    }
    let doc = prop(d, &DOC);
    let data = prop(d, &DATA);
    let (JsValue::String(_), Some(object)) = (&doc, data.as_object()) else { return Vec::new() };
    if check && !validate(object).is_empty() {
        return Vec::new();
    }
    let group_rank = rank_of(&data).unwrap_or(f64::INFINITY);
    rules_of_decl(&data, &doc, defaults).into_iter().map(|r| (rank_of(&r).unwrap_or(group_rank), doc.clone(), r)).collect()
}

/// The ranked rules of every doc, in corpus order, sorted by rank then doc id (stable: equal
/// keys keep corpus order), each rule without its `rank`.
pub fn order_rules(flat: Vec<(f64, JsValue, JsValue)>) -> Vec<JsValue> {
    let mut keyed: Vec<((f64, JsValue), JsValue)> = flat.into_iter().map(|(rank, doc, r)| ((rank, doc), r)).collect();
    keyed.sort_by(|a, b| order(&a.0, &b.0));
    keyed
        .into_iter()
        .map(|(_, r)| match r {
            // Only a rule carrying `rank` is rebuilt without it; any other is already the answer
            // (Node's copy minus `rank` equals the rule when it has no `rank`, keys in order).
            JsValue::Object(o) if o.get(&RANK).is_none() => JsValue::Object(o),
            JsValue::Object(o) => {
                let mut rest = JsObject::new();
                o.iter().filter(|(k, _)| **k != *RANK).for_each(|(k, v)| rest.insert(k.clone(), v.clone()));
                JsValue::Object(rest)
            }
            other => other,
        })
        .collect()
}

/// The ordered rules of a raw corpus (`[{doc, text}]`): every text parsed, then as above.
pub fn rules_from_corpus(docs: &JsValue, defaults: &JsValue) -> Vec<JsValue> {
    let Some(list) = docs.as_array() else { return Vec::new() };
    let parsed = list
        .iter()
        .map(|d| {
            if !truthy(d) {
                return JsValue::Null;
            }
            let mut out = JsObject::new();
            out.insert("doc".into(), prop(d, &DOC));
            out.insert("data".into(), JsValue::Object(parse(&prop(d, &"text".into())).data));
            JsValue::Object(out)
        })
        .collect();
    rules_from_parsed(&JsValue::Array(parsed), defaults)
}

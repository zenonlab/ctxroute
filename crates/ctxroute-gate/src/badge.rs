//! `badgeLabel` (port of `src/badge-label-pure.js`): WHICH NAME the delivered-doc badge shows.
//! One doc: a doc delivered in PIECES reads its registered label first (the `[source:]` tag lives
//! at the END of a doc, so a piece's missing tag says nothing), a whole doc reads its tag first.
//! Several docs: their short names, three at most, then `+N`.
//! WARNING: display is part of the contract. A wrong name here once cost a human a morning
//! (a complete delivery read as an outage).

use crate::label::doc_label;
use ctxroute_budget::{base_id, chunk_part};
use ctxroute_jsops::{prop, to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue};
use std::collections::HashSet;

/// At most this many names, then `+N`.
pub const MAX_NAMES: usize = 3;

/// The file name of a registered label, without folders and without `.md` (`''` when none).
pub fn short_name(id: &JsStr, labels: &JsValue) -> JsStr {
    let raw = if truthy(labels) { prop(labels, id) } else { JsValue::Undefined };
    if !truthy(&raw) {
        return JsStr::new();
    }
    let text = to_js_string(&raw);
    let last = text.units().iter().rposition(|&c| c == 47 || c == 92).map_or(text.clone(), |i| text.slice(i as i64 + 1, None));
    let md = JsStr::from(".md");
    if last.ends_with(&md) { last.slice(0, Some(last.len() as i64 - 3)) } else { last }
}

fn delivered_in_pieces(base: &JsStr, emitted: &JsValue) -> bool {
    emitted.as_array().is_some_and(|ids| {
        ids.iter().any(|id| matches!(id, JsValue::String(s) if &base_id(s) == base) && chunk_part(id).is_some())
    })
}

/// The badge's name for the delivered ids (`labels` = `acc.labels`, `emitted` = the ids this
/// action emitted, `full_doc` = the delivered text).
pub fn badge_label(injected: &[JsStr], labels: &JsValue, emitted: &JsValue, full_doc: &JsValue) -> JsStr {
    let mut seen = HashSet::new();
    let bases: Vec<JsStr> = injected.iter().map(base_id).filter(|b| seen.insert(b.clone())).collect();
    if bases.len() <= 1 {
        let only = bases.first().cloned().unwrap_or_else(|| JsStr::from("undefined"));
        if delivered_in_pieces(&only, emitted) {
            let by_label = short_name(&only, labels);
            return if by_label.is_empty() { doc_label(full_doc) } else { by_label };
        }
        let by_tag = doc_label(full_doc);
        return if by_tag.is_empty() { short_name(&only, labels) } else { by_tag };
    }
    let names: Vec<JsStr> = bases.iter().map(|b| short_name(b, labels)).filter(|n| !n.is_empty()).collect();
    let mut out = JsStr::new();
    for (i, n) in names.iter().take(MAX_NAMES).enumerate() {
        if i > 0 {
            out.push_str(&JsStr::from(" \u{b7} "));
        }
        out.push_str(n);
    }
    if names.len() > MAX_NAMES {
        out.push_str(&JsStr::from(format!(" +{}", names.len() - MAX_NAMES)));
    }
    out
}

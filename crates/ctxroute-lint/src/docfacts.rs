//! A doc can no longer ASSERT what the code contradicts (port of `src/docfacts.js`): every
//! enumerable fact lives in an `<!-- AUTO:name -->` block the code generates; `verify` reports a
//! block absent or stale, `regenerate` rewrites them. The CODE is the authority, never the doc.
//! WARNING: no fact to verify is RED (anti-dormancy): a gate that analyses nothing is green forever.

use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{JsStr, JsValue, object};

pub const CLOSER: &str = "<!-- /AUTO -->";

fn txt(v: &JsValue) -> JsStr {
    v.as_str().cloned().unwrap_or_default()
}

pub fn opener(name: &JsValue) -> JsStr {
    JsStr::from(format!("<!-- AUTO:{} -->", txt(name).to_utf8_lossy()))
}

/// Where the block's content lies: (content start, closer start).
fn block(t: &JsStr, name: &JsValue) -> Option<(usize, usize)> {
    let open = opener(name);
    let start = t.index_of(&open, 0);
    if start < 0 {
        return None;
    }
    let after = start as usize + open.len();
    let end = t.index_of(&CLOSER.into(), after as i64);
    (end >= 0).then_some((after, end as usize))
}

/// `{ found, content }`.
pub fn extract(text: &JsValue, name: &JsValue) -> (bool, JsStr) {
    let t = txt(text);
    match block(&t, name) {
        Some((a, e)) => (true, t.slice(a as i64, Some(e as i64)).trim()),
        None => (false, JsStr::new()),
    }
}

pub fn rewrite(text: &JsValue, name: &JsValue, content: &JsValue) -> JsStr {
    let t = txt(text);
    let Some((a, e)) = block(&t, name) else { return t };
    let mut out = t.slice(0, Some(a as i64));
    out.push_str(&"\n".into());
    out.push_str(&txt(content).trim());
    out.push_str(&"\n".into());
    out.push_str(&t.slice(e as i64, None));
    out
}

/// `{ ok, discrepancies }`.
pub fn verify(text: &JsValue, facts: &JsValue) -> JsValue {
    let list = facts.items();
    let lines = |l: Vec<String>| JsValue::Array(l.iter().map(|d| JsValue::from(d.as_str())).collect());
    if list.is_empty() {
        let d = vec!["ANTI-DORMANCY: no fact to verify. A gate that analyzes nothing is GREEN forever \u{2014} derive the facts from the code, or delete this gate.".to_string()];
        return object(vec![("ok", JsValue::Bool(false)), ("discrepancies", lines(d))]);
    }
    let mut out = Vec::new();
    for f in list {
        let name = JsValue::String(txt(f.field("name")));
        let expected = txt(f.field("content")).trim();
        let (found, content) = extract(text, &name);
        let n = txt(&name).to_utf8_lossy();
        if !found {
            out.push(format!("block \"{n}\" ABSENT from the doc: add {} \u{2026} {CLOSER} where this fact must be read.", opener(&name).to_utf8_lossy()));
            continue;
        }
        if content != expected {
            out.push(format!(
                "block \"{n}\" STALE \u{2014} the code says otherwise.\n  doc  : {}\n  code : {}\n  \u{21d2} regenerate (the CODE is authoritative, never the doc).",
                content.to_utf8_lossy(),
                expected.to_utf8_lossy()
            ));
        }
    }
    object(vec![("ok", JsValue::Bool(out.is_empty())), ("discrepancies", lines(out))])
}

pub fn regenerate(text: &JsValue, facts: &JsValue) -> JsStr {
    let mut out = txt(text);
    for f in facts.items() {
        out = rewrite(&JsValue::String(out), f.field("name"), f.field("content"));
    }
    out
}

/// The words as code spans joined by a middle dot (U+00B7).
pub fn word_list(words: &JsValue) -> String {
    words.items().iter().map(|m| format!("`{}`", to_js_string(m).to_utf8_lossy())).collect::<Vec<_>>().join(" \u{b7} ")
}

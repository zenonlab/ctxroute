//! The FILE source: the frontmatters of the fleet doc corpus. The corpus is parsed ONCE and
//! handed to `rules_from_parsed` (measured 2026-09-18: re-parsing it cost 2.67 ms of an 11 ms
//! request on a single-threaded daemon). No local fail-open: an unreadable corpus is a total
//! failure the gateway swallows.

use ctxroute_frontmatter::{parse, validate};
use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, object};

use crate::{Acc, Collect, MessageCtx};

/// What the corpus alone decides, computed once per corpus snapshot (`Corpus::derived`): every
/// doc's declaration (valid ones only) and body, in corpus order, and the valid docs as the
/// loader's input. The rules also depend on `defaults.file`, so they are kept beside, keyed by it.
pub(crate) struct Parsed {
    /// The declaration of every valid doc and the body of every doc, keyed by doc id in corpus
    /// order: built once, then SHARED with each request's accumulator (a clone is a reference
    /// count; measured 2026-11-27, re-inserting the 3,278 docs cost 2 ms per request).
    decls: ctxroute_jsvalue::JsObject,
    bodies: ctxroute_jsvalue::JsObject,
    valid: JsValue,
    /// Does a doc of the corpus, valid or not, declare a volume word (`volumeWatched`)?
    volume_watched: bool,
    /// The COMPILED rules (`RuleSet`) and the `defaults.file` they were built with.
    rules: std::sync::Mutex<Option<(JsValue, std::sync::Arc<ctxroute_match::RuleSet>)>>,
}

/// One doc parsed and validated on its own (run on every core by `Corpus::derived_each`, which
/// drops the doc's text as soon as this returns).
fn parse_one(d: &JsValue) -> (JsValue, ctxroute_frontmatter::Parsed, bool, bool) {
    let id = prop(d, &"doc".into());
    let text = prop(d, &"text".into());
    let p = parse(&text);
    let ok = validate(&p.data).is_empty();
    let volume = ctxroute_cost::doc_declares_volume(&text, || JsValue::Object(p.data.clone()));
    (id, p, ok, volume)
}

/// The parsed docs kept in corpus order.
fn assemble(docs: Vec<(JsValue, ctxroute_frontmatter::Parsed, bool, bool)>) -> Parsed {
    let (mut decls, mut bodies) = (ctxroute_jsvalue::JsObject::new(), ctxroute_jsvalue::JsObject::new());
    let mut valid = Vec::new();
    let mut volume_watched = false;
    for (id, p, ok, volume) in docs {
        volume_watched |= volume;
        let doc = id.as_str().cloned().unwrap_or_default();
        if ok {
            decls.insert(doc.clone(), JsValue::Object(p.data.clone()));
        }
        bodies.insert(doc, JsValue::String(p.body.clone()));
        // Only a valid doc gives rules, and it was validated just above: the loader is told so.
        if ok {
            valid.push(object(vec![("doc", id), ("data", JsValue::Object(p.data))]));
        }
    }
    Parsed { decls, bodies, valid: JsValue::Array(valid), volume_watched, rules: std::sync::Mutex::new(None) }
}

/// Node's `rootWatched(fileDocsDir, 'docs/')`. The daemon reads it in the snapshot the gate keeps
/// (ONE derivation per root, see `Corpus::read_derived`); a spawned hook walks the corpus again
/// and parses only the docs that pass the text filter, as Node does.
pub(crate) fn volume_watched(cx: &mut Collect) -> Result<bool, ctxroute_journal::ErrorInfo> {
    let dir = ctxroute_paths::runtime::file_docs_dir(cx.host).to_utf8_lossy();
    if !crate::root_exists(cx, &dir) {
        return Ok(false);
    }
    let scandir = |e: std::io::Error| ctxroute_journal::ErrorInfo::from_io(&e, "scandir", &dir);
    if cx.corpus.caching() {
        return Ok(cx.corpus.derived_each(&dir, "docs/", &parse_one, &assemble).map_err(scandir)?.volume_watched);
    }
    let corpus = cx.corpus.read_corpus(&dir, "docs/").map_err(scandir)?;
    Ok(crate::corpus_declares_volume(&corpus))
}

pub(crate) fn collect(cx: &mut Collect, config: &JsValue, payload: &JsValue, acc: &mut Acc) -> Result<(), ctxroute_journal::ErrorInfo> {
    let dir = ctxroute_paths::runtime::file_docs_dir(cx.host).to_utf8_lossy();
    // WARNING: parse_one and assemble read the corpus and nothing else; the config-dependent
    // rules are keyed by `defaults` below. Anything else read inside them would be served stale.
    // WARNING: doc by doc (`derived_each`), never `derived` on the whole corpus: see its memory note.
    let parsed = cx.corpus.derived_each(&dir, "docs/", &parse_one, &assemble).map_err(|e| ctxroute_journal::ErrorInfo::from_io(&e, "scandir", &dir))?;
    // An empty accumulator (this source runs first) takes the shared tables as they are, which
    // is exactly inserting them one by one into empty tables; any other is filled the long way.
    if acc.decls.is_empty() && acc.bodies.is_empty() {
        acc.decls = parsed.decls.clone();
        acc.bodies = parsed.bodies.clone();
    } else {
        parsed.decls.iter().for_each(|(k, v)| acc.decls.insert(k.clone(), v.clone()));
        parsed.bodies.iter().for_each(|(k, v)| acc.bodies.insert(k.clone(), v.clone()));
    }
    // The adapter POSES the per-source filter block; the cascade resolves it, never here.
    let defaults = prop(&prop(config, &"defaults".into()), &"file".into());
    let defaults = if truthy(config) && truthy(&prop(config, &"defaults".into())) && truthy(&defaults) { defaults } else { JsValue::Undefined };
    let rules = {
        let mut memo = parsed.rules.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match memo.as_ref() {
            Some((d, r)) if *d == defaults => r.clone(),
            _ => {
                // Rules per doc, then compiled per rule, on every core (par_map keeps list order);
                // the engine crates stay single-threaded and only expose the per-item work.
                let ordered = ctxroute_sources::loader::order_rules(ctxroute_corpus::par_map(parsed.valid.as_array().unwrap_or_default(), |d| ctxroute_sources::loader::ranked_rules_of_valid(d, &defaults)).into_iter().flatten().collect());
                let r = std::sync::Arc::new(ctxroute_match::RuleSet::from_compiled(ctxroute_corpus::par_map(&ordered, ctxroute_match::compile_rule).into_iter().flatten().collect()));
                *memo = Some((defaults.clone(), r.clone()));
                r
            }
        }
    };
    for doc in rules.select(payload) {
        // A doc whose body is empty after the frontmatter does not exist (protect-files parity).
        if body_is_blank(acc, &doc) {
            continue;
        }
        acc.claim(&doc, "file", fleet_label(&doc));
    }
    Ok(())
}

pub(crate) fn body_is_blank(acc: &Acc, doc: &JsStr) -> bool {
    acc.bodies.get(doc).and_then(JsValue::as_str).is_none_or(|b| b.is_blank())
}

/// The PUBLISHED projection of the fleet root, never the absolute directory (it would print
/// the maintainer's home into every injected document; this repository is public).
pub(crate) fn fleet_label(doc: &JsStr) -> JsStr {
    JsStr::from(format!("{}/{}", ctxroute_paths::runtime::fleet_hooks_label(), doc.to_utf8_lossy()).as_str())
}

/// 'U+1F4C4 doc: <label>', or nothing when the label is empty.
pub(crate) fn message(injected: &[JsStr], ctx: &MessageCtx) -> JsStr {
    let label = ctxroute_gate::badge_label(injected, &JsValue::Object(ctx.acc.labels.clone()), &ctx.emitted, &ctx.full_doc);
    if label.is_empty() { label } else { JsStr::from(format!("\u{1f4c4} doc: {}", label.to_utf8_lossy()).as_str()) }
}

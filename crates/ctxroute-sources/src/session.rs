//! The `session` corpus (port of `src/sources/session.js`): docs delivered once to EVERY context
//! that starts (start, after compaction, sub-agent start). Not a matching source: no trigger, no
//! cadence; an empty body is skipped, `admits` (the category judge) may refuse a doc.
//! WARNING: ordered by `localeCompare` (ICU), never by code unit: `ctxroute_jsops::locale_compare`
//! is that order, proven against Node.

use ctxroute_frontmatter::parse;
use ctxroute_jsops::{locale_compare, prop, to_js_string};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};

pub const SOURCE_ID: &str = "session";

/// One delivered session doc.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionDoc {
    pub doc: JsValue,
    pub body: JsStr,
}

/// The non-empty docs of the corpus (`[{doc, text}]`) that `admits` lets in, in locale order.
pub fn session_docs(corpus: &[JsValue], admits: Option<&dyn Fn(&JsObject) -> bool>) -> Vec<SessionDoc> {
    let mut kept: Vec<SessionDoc> = corpus
        .iter()
        .filter_map(|e| {
            let parsed = parse(&prop(e, &"text".into()));
            let body = parsed.body.trim();
            (!body.is_empty() && admits.is_none_or(|f| f(&parsed.data))).then(|| SessionDoc { doc: prop(e, &"doc".into()), body })
        })
        .collect();
    kept.sort_by(|a, b| locale_compare(to_js_string(&a.doc).units(), to_js_string(&b.doc).units()));
    kept
}

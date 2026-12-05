//! Shared by the frontmatter differentials: value builders and the doc corpus walk.

use ctxroute_jsvalue::JsValue;

pub fn texts(v: Vec<String>) -> JsValue {
    JsValue::Array(v.into_iter().map(|s| JsValue::from(s.as_str())).collect())
}

pub use ctxroute_specdomain::corpus::doc_corpus;

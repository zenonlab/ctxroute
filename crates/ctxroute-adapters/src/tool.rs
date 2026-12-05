//! The TOOL source: the trigger is the EXACT name of a native tool. Same corpus as the file
//! source, read from what `File` already parsed into the accumulator (zero I/O added, so the
//! File -> Tool order is a DEPENDENCY). A doc the file source matched is not pushed again.

use ctxroute_jsvalue::{JsValue, object};

use crate::file::{body_is_blank, fleet_label};
use crate::{Acc, Collect};

pub(crate) fn collect(cx: &mut Collect, payload: &JsValue, acc: &mut Acc) -> Result<(), ctxroute_journal::ErrorInfo> {
    let _ = cx;
    let key = ctxroute_jsvalue::JsStr::from("tool");
    let docs: Vec<JsValue> = acc
        .decls
        .iter()
        .filter(|(_, fm)| matches!(fm, JsValue::Object(o) if o.get(&key).is_some()))
        .filter(|(doc, _)| !body_is_blank(acc, doc))
        .map(|(doc, fm)| object(vec![("doc", JsValue::String(doc.clone())), ("fm", fm.clone())]))
        .collect();
    for m in ctxroute_sources::tool::matching_docs(&docs, payload) {
        let Some(doc) = m.as_str().cloned() else { continue };
        if acc.matched.contains(&doc) {
            continue;
        }
        acc.claim(&doc, "tool", fleet_label(&doc));
    }
    Ok(())
}

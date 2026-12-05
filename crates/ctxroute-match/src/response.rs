//! What a tool ANSWERED, for the `response` setting (port of `src/response-pure.js`): every text
//! of the answer, a JSON text unfolded into its structure (an MCP result arrives as a JSON
//! STRING), bounded by the same MAX_DEPTH; the filters are the file source's own.

use crate::values::{MAX_DEPTH, text_values};
use crate::{filters_refuse, norm};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, parse};

fn structure_of(text: &JsStr) -> Option<JsValue> {
    parse(text).ok().filter(|v| matches!(v, JsValue::Array(_) | JsValue::Object(_)))
}

/// The answer with every JSON text replaced by its structure; `cut` is set when MAX_DEPTH stops
/// an unfolding. WARNING: a `__proto__` key is dropped, as the Node copy (`out[k] = v`) drops it.
pub fn unfold(value: &JsValue, depth: usize, cut: &mut bool) -> JsValue {
    match value {
        JsValue::String(s) => match structure_of(s) {
            None => value.clone(),
            Some(_) if depth >= MAX_DEPTH => {
                *cut = true;
                value.clone()
            }
            Some(structure) => unfold(&structure, depth, cut),
        },
        JsValue::Array(items) => JsValue::Array(items.iter().map(|v| unfold(v, depth + 1, cut)).collect()),
        JsValue::Object(o) => {
            let mut out = JsObject::new();
            for (k, v) in o.iter().filter(|(k, _)| **k != JsStr::from("__proto__")) {
                out.insert(k.clone(), unfold(v, depth + 1, cut));
            }
            JsValue::Object(out)
        }
        other => other.clone(),
    }
}

/// Every normalised text of the answer, payload keys included, and the truncation reason.
pub fn response_values(response: &JsValue) -> (Vec<JsStr>, Option<&'static str>) {
    let mut cut = false;
    let unfolded = unfold(response, 0, &mut cut);
    let t = text_values(&unfolded, Some(&|_: Option<&JsStr>| true));
    let values = t.chunks.iter().map(|c| norm(&JsValue::String(c.clone()))).collect();
    (values, if cut { Some("depth") } else { t.truncated })
}

/// Does the `response` filter refuse this answer? The answer is both universes.
pub fn response_refuses(filter: &JsValue, response: &JsValue) -> bool {
    let (values, _) = response_values(response);
    filters_refuse(filter, &values, &values)
}

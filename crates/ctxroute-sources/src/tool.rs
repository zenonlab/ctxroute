//! The `tool` source (port of `src/sources/tool.js`): a doc names the EXACT native tool it
//! triggers on (`tool: [...]`, `*` = any NAMED tool), then the shared filters decide.
//! WARNING: never a substring match: `tool` is an exact name, the WebFetch/WebSearch blind spot
//! it closes would reopen on a near-miss name.

use ctxroute_frontmatter::{WILDCARD, tool_list};
use ctxroute_jsops::{includes, prop, truthy};
use ctxroute_jsvalue::JsValue;
use ctxroute_match::should_skip_tool;

/// Does a `tool` list target this tool name? `*` targets any non-empty string name only (a
/// degraded payload without a name must not open every wildcard doc).
pub fn targets(names: &[JsValue], tool: &JsValue) -> bool {
    if includes(names, tool) {
        return true;
    }
    includes(names, &JsValue::from(WILDCARD)) && tool.as_str().is_some_and(|s| !s.is_empty())
}

/// `payload && payload[key]`: a falsy payload is its own answer, as the engine's `&&`.
pub fn payload_field(payload: &JsValue, key: &str) -> JsValue {
    if truthy(payload) { prop(payload, &key.into()) } else { payload.clone() }
}

/// `(payload && payload.toolInput) || {}`.
pub fn payload_input(payload: &JsValue) -> JsValue {
    Some(payload_field(payload, "toolInput")).filter(truthy).unwrap_or_else(|| JsValue::Object(Default::default()))
}

/// The docs (`[{doc, fm}]`, validated frontmatters) whose `tool` names this gesture's tool and
/// whose filters admit it, in corpus order.
pub fn matching_docs(docs: &[JsValue], payload: &JsValue) -> Vec<JsValue> {
    let tool = payload_field(payload, "toolName");
    let input = payload_input(payload);
    let mut out = Vec::new();
    for entry in docs {
        let fm = prop(entry, &"fm".into());
        if !truthy(&fm) || !targets(&tool_list(&fm), &tool) || should_skip_tool(&fm, &tool, &input) {
            continue;
        }
        out.push(prop(entry, &"doc".into()));
    }
    out
}

//! The `mcp` source (port of `src/sources/mcp.js`): the candidate docs of an MCP call, global to
//! specific (server, tool, sub-tool), computed paths only; the adapter keeps those that exist.
//! WARNING: the ORDER is part of the semantics (the hierarchy lives in the path).

use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lib::{doc_candidate_paths, server_name};

/// One candidate: its corpus id (`mcp/<relPath>`), label, level and server.
#[derive(Clone, Debug, PartialEq)]
pub struct McpDoc {
    pub doc: JsStr,
    pub source_label: JsStr,
    pub level: &'static str,
    pub server: Option<JsStr>,
}

/// The MCP doc candidates of this call; empty for a non-MCP tool or a filtered server.
pub fn matching_docs(config: &JsValue, payload: &JsValue) -> Vec<McpDoc> {
    let tool = prop(payload, &"toolName".into());
    let input = Some(prop(payload, &"toolInput".into())).filter(truthy).unwrap_or_else(|| JsValue::Object(Default::default()));
    let server = server_name(&tool);
    let server_value = server.clone().map_or(JsValue::Null, JsValue::String);
    doc_candidate_paths(config, &server_value, &tool, &input)
        .into_iter()
        .map(|c| {
            let mut doc = JsStr::from("mcp/");
            doc.push_str(&c.rel_path);
            McpDoc { doc, source_label: c.source_label, level: c.level, server: server.clone() }
        })
        .collect()
}

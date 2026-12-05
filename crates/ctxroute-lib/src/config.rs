//! Decisions read off the configuration: per-server threshold and mode, the framework and
//! notification switches, the target filter, the cadence decision and the MCP doc candidates.
//! WARNING: the `a && a[b] && a[b].c` chains of the engine return the first FALSY value, which
//! a later `Number.isInteger` may accept (`servers: 0` gives a threshold of 0): `and_chain`
//! keeps that, never an Option shortcut.

use crate::ids::{get_by_path, is_safe_path_segment, server_name, tool_suffix};
use ctxroute_jsops::{includes, is_integer, prop, prop_value, strict_equals, to_number, truthy};
use ctxroute_jsvalue::{JsStr, JsValue};

/// `config.servers && config.servers[server] && config.servers[server][field]`.
pub fn and_chain(config: &JsValue, server: &JsValue, field: &str) -> JsValue {
    let servers = prop(config, &"servers".into());
    if !truthy(&servers) {
        return servers;
    }
    let entry = prop_value(&servers, server);
    if !truthy(&entry) {
        return entry;
    }
    prop(&entry, &field.into())
}

/// Effective threshold: `servers.{server}.threshold` > `defaultThreshold` > 4.
pub fn threshold_for(config: &JsValue, server: &JsValue) -> f64 {
    let own = and_chain(config, server, "threshold");
    let global = prop(config, &"defaultThreshold".into());
    [own, global].into_iter().find(is_integer).map_or(4.0, |v| to_number(&v))
}

/// Effective mode: `servers.{server}.mode` || global `mode` || "smart" (any truthy value).
pub fn mode_for(config: &JsValue, server: &JsValue) -> JsValue {
    let own = and_chain(config, server, "mode");
    let global = prop(config, &"mode".into());
    [own, global].into_iter().find(truthy).unwrap_or_else(|| JsValue::from("smart"))
}

/// The global switch: only a literal `false` turns the framework off.
pub fn is_framework_enabled(config: &JsValue) -> bool {
    !strict_equals(&prop(config, &"enabled".into()), &JsValue::Bool(false))
}

/// The visible badge switch: only a literal `false` hides it (never the injection itself).
pub fn should_show_notification(config: &JsValue) -> bool {
    !strict_equals(&prop(config, &"showNotification".into()), &JsValue::Bool(false))
}

fn list_of(v: &JsValue) -> &[JsValue] {
    v.items()
}

/// Is the gesture targeted by `filterList`: `*`, an exact tool name, or its MCP server?
pub fn resolved_target(filter_list: &JsValue, tool: &JsValue) -> bool {
    let list = list_of(filter_list);
    if includes(list, &JsValue::from("*")) {
        return true;
    }
    if tool.as_str().is_some_and(|t| !t.is_empty()) && includes(list, tool) {
        return true;
    }
    server_name(tool).is_some_and(|s| includes(list, &JsValue::String(s)))
}

/// Is the gesture discarded? whitelist: when not targeted; blacklist: when targeted; else never.
pub fn target_excluded(mode: &JsValue, filter_list: &JsValue, tool: &JsValue) -> bool {
    match mode.as_str().map(JsStr::to_utf8_lossy).as_deref() {
        Some("whitelist") => !resolved_target(filter_list, tool),
        Some("blacklist") => resolved_target(filter_list, tool),
        _ => false,
    }
}

/// The FROZEN historical filter (server only, no wildcard), kept for the legacy oracle.
pub fn is_server_active(config: &JsValue, server: &JsValue) -> bool {
    let list = prop(config, &"filterList".into());
    let listed = includes(list_of(&list), server);
    match prop(config, &"filterMode".into()).as_str().map(JsStr::to_utf8_lossy).as_deref() {
        Some("whitelist") => listed,
        Some("blacklist") => !listed,
        _ => true,
    }
}

/// `a >= b` with the abstract relational comparison (two strings compare by code unit).
fn greater_or_equal(a: &JsValue, b: &JsValue) -> bool {
    let primitive = |v: &JsValue| match v {
        JsValue::Array(_) | JsValue::Object(_) => JsValue::String(ctxroute_jsops::to_js_string(v)),
        other => other.clone(),
    };
    match (primitive(a), primitive(b)) {
        (JsValue::String(x), JsValue::String(y)) => x.units() >= y.units(),
        (x, y) => to_number(&x) >= to_number(&y),
    }
}

/// (Re)inject for this server? dumb: always; first call: always; smart: after `threshold`.
pub fn should_inject_for(mode: &JsValue, entry_seen: &JsValue, since: &JsValue, threshold: &JsValue) -> bool {
    let is = |word: &str| strict_equals(mode, &JsValue::from(word));
    if is("dumb") || !truthy(entry_seen) {
        return true;
    }
    is("smart") && greater_or_equal(since, threshold)
}

/// One candidate doc path under docs/mcp/.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub rel_path: JsStr,
    pub source_label: JsStr,
    pub level: &'static str,
}

fn candidate(server: &JsStr, leaf: Option<&JsStr>, level: &'static str) -> Candidate {
    let mut rel = server.clone();
    if let Some(leaf) = leaf {
        rel.push_str(&"/".into());
        rel.push_str(leaf);
    }
    rel.push_str(&".md".into());
    let mut label = JsStr::from("docs/mcp/");
    label.push_str(&rel);
    Candidate { rel_path: rel, source_label: label, level }
}

/// The candidate docs of one MCP call, global to specific: `{server}.md`, `{server}/{tool}.md`,
/// `{server}/{subTool}.md`. WARNING (security): every segment passes `is_safe_path_segment`.
pub fn doc_candidate_paths(config: &JsValue, server: &JsValue, tool: &JsValue, input: &JsValue) -> Vec<Candidate> {
    if !is_safe_path_segment(server) {
        return Vec::new();
    }
    let Some(name) = server.as_str() else { return Vec::new() };
    let mut out = vec![candidate(name, None, "server")];
    let suffix = tool_suffix(tool, Some(name)).filter(|s| is_safe_path_segment(&JsValue::String(s.clone())));
    if let Some(s) = &suffix {
        out.push(candidate(name, Some(s), "tool"));
    }
    let param = and_chain(config, server, "subToolParam");
    let sub = get_by_path(input, &param).filter(|s| is_safe_path_segment(&JsValue::String(s.clone())));
    if let Some(sub) = sub.filter(|s| suffix.as_ref() != Some(s)) {
        out.push(candidate(name, Some(&sub), "subTool"));
    }
    out
}

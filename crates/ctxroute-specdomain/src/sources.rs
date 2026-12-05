//! The exhaustive domains of the `tool`, `mcp` and `skill` sources (`corpsDeGeste`, the tool
//! frontmatters, the mcp configs and sub-tools, the skill entries), copied from the Node test.

use crate::{A, list, s, subsets};
use ctxroute_jsvalue::JsValue;
use ctxroute_jsvalue::{object};

/// `TOOL_NAMES` of the tool-source test.
pub const TOOL_NAMES: [&str; 4] = ["aaa", "bbb", "mcp__srv__outil", ""];
/// The tool names of the skill-source test.
pub const SKILL_TOOL_NAMES: [&str; 5] = ["aaa", "bbb", "mcp__srv__outil", "mcp__srv__autre", ""];
/// The tool names of the mcp-source test.
pub const MCP_NAMES: [&str; 8] = ["mcp__srv__outil", "mcp__srv__", "mcp__srv", "mcp__a_b__c", "mcp__a.b__c", "Read", "", "mcp____x"];

/// `corpsDeGeste()`: the payload bodies, without a tool name.
pub fn bodies() -> Vec<JsValue> {
    let mut out = Vec::new();
    for a in A {
        out.push(object(vec![("file_path", s(&format!("/x/{a}/f.js")))]));
        out.push(object(vec![("args", object(vec![("nested", object(vec![("deep", s(a))]))]))]));
        out.push(object(vec![("command", s(&format!("cd ~/w/{a} && node run.js")))]));
        out.push(object(vec![("command", s(&format!("{a} --exclude bbb")))]));
        out.push(object(vec![]));
    }
    out
}

/// The frontmatters of the tool-source test (flat and grouped scope, exclude).
pub fn tool_fms() -> Vec<JsValue> {
    let tools = [list(&["aaa"]), list(&["aaa", "bbb"]), list(&["*"]), s("aaa")];
    let mut out = Vec::new();
    for tool in &tools {
        for exclude in subsets(&A) {
            for scope in subsets(&A) {
                let mut fm = vec![("tool", tool.clone())];
                if !scope.is_empty() {
                    fm.push(("scope", list(&scope)));
                }
                if scope.len() > 1 {
                    let mut grouped = vec![("tool", tool.clone()), ("scope", JsValue::Array(scope.iter().map(|x| list(&[x])).collect()))];
                    if !exclude.is_empty() {
                        grouped.push(("exclude", list(&exclude)));
                    }
                    out.push(object(grouped));
                }
                if !exclude.is_empty() {
                    fm.push(("exclude", list(&exclude)));
                }
                out.push(object(fm));
            }
        }
    }
    out
}

/// The mcp configs: filterMode x filterList x servers (`undefined` = key absent).
pub fn mcp_configs() -> Vec<JsValue> {
    let modes = [None, Some("whitelist"), Some("blacklist"), Some("other")];
    let lists: [Option<&[&str]>; 5] = [None, Some(&[]), Some(&["srv"]), Some(&["srv", "a_b"]), Some(&["x"])];
    let param = |server: &str, path: &str| object(vec![(server, object(vec![("subToolParam", s(path))]))]);
    let servers = [None, Some(param("srv", "args.tool")), Some(param("srv", "args.deep.tool")), Some(param("a_b", "args.tool"))];
    let mut out = Vec::new();
    for mode in modes {
        for l in lists {
            for server in &servers {
                let mut c = Vec::new();
                if let Some(m) = mode {
                    c.push(("filterMode", s(m)));
                }
                if let Some(l) = l {
                    c.push(("filterList", list(l)));
                }
                if let Some(v) = server {
                    c.push(("servers", v.clone()));
                }
                out.push(object(c));
            }
        }
    }
    out
}

/// The mcp inputs, sub-tool major: `{args:{tool}}`, `{args:{deep:{tool}}}`, `{}` for each.
pub fn mcp_inputs() -> Vec<JsValue> {
    let subs = [s("sub"), s("outil"), s("../evil"), s("a/b"), s("."), JsValue::Number(7.0), object(vec![("obj", JsValue::Number(1.0))]), JsValue::Null, JsValue::Undefined];
    let mut out = Vec::new();
    for sub in subs {
        out.push(object(vec![("args", object(vec![("tool", sub.clone())]))]));
        out.push(object(vec![("args", object(vec![("deep", object(vec![("tool", sub)]))]))]));
        out.push(object(vec![]));
    }
    out
}

/// The skill entries: the 3 dimensions alone and combined, under every filter, then `rules`.
pub fn skill_entries() -> Vec<JsValue> {
    let mut out = Vec::new();
    for exclude in subsets(&A) {
        for scope in subsets(&A) {
            let mut f = Vec::new();
            if !scope.is_empty() {
                f.push(("scope", list(&scope)));
            }
            if !exclude.is_empty() {
                f.push(("exclude", list(&exclude)));
            }
            let with = |head: Vec<(&'static str, JsValue)>| object(head.into_iter().chain(f.iter().cloned()).collect());
            out.push(with(vec![("match", list(&["aaa"]))]));
            out.push(with(vec![("servers", list(&["srv"]))]));
            out.push(with(vec![("servers", list(&["srv/outil"]))]));
            out.push(with(vec![("servers", list(&["srv/sub"]))]));
            out.push(with(vec![("tool", list(&["aaa", "*"]))]));
            out.push(with(vec![("tool", list(&["bbb"]))]));
            out.push(with(vec![("match", list(&["aaa"])), ("servers", list(&["srv"])), ("tool", list(&["bbb"]))]));
        }
    }
    let rule = |fields: Vec<(&str, JsValue)>| object(fields);
    out.push(object(vec![(
        "rules",
        JsValue::Array(vec![rule(vec![("pattern", s("aaa")), ("scope", list(&["bbb"]))]), rule(vec![("pattern", s("ccc")), ("exclude", list(&["bbb"]))])]),
    )]));
    out.push(object(vec![("rules", JsValue::Array(vec![rule(vec![("pattern", s("aaa")), ("scope", JsValue::Array(vec![list(&["aaa"]), list(&["bbb"])]))])]))]));
    out
}

/// The skill inputs: `corpsDeGeste()` plus a sub-tool carrier.
pub fn skill_inputs() -> Vec<JsValue> {
    let mut out = bodies();
    out.push(object(vec![("args", object(vec![("tool", s("sub"))]))]));
    out
}

/// The fixed skill config (one server with a sub-tool parameter).
pub fn skill_config() -> JsValue {
    object(vec![("servers", object(vec![("srv", object(vec![("subToolParam", s("args.tool"))]))]))])
}

/// The skill cwds (`undefined` = no cwd).
pub fn skill_cwds() -> [JsValue; 3] {
    [JsValue::Undefined, s("/w/aaa"), s("/w/ccc")]
}

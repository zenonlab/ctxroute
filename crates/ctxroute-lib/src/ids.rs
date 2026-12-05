//! Names built from payload data: session and scope ids, MCP server and tool names, safe path
//! segments, dotted reads. WARNING: every function here is TOTAL on any JSON value (a payload is
//! attacker-reachable data: `{"toString":0}` once made the Node coercion throw).

use ctxroute_jsops::{prop, to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue};

fn ascii_units(s: &str) -> JsStr {
    JsStr::from(s)
}

/// A cross-OS safe file name from a session id: `[a-zA-Z0-9_-]` kept, `unknown` when empty.
pub fn sanitize_session_id(id: &JsValue) -> JsStr {
    let text = match id {
        JsValue::String(_) | JsValue::Number(_) => to_js_string(id),
        _ => return ascii_units("unknown"),
    };
    let safe: Vec<u16> = text.units().iter().copied().filter(|&u| u8::try_from(u).is_ok_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).collect();
    if safe.is_empty() { ascii_units("unknown") } else { JsStr::from_units(safe) }
}

/// THE store key format: `session` alone, or `session--agent-<agent>` for a sub-agent.
/// WARNING: compose the key ONLY here (a copy in a gate is the founding sub-agent hole).
pub fn scope_id(session: &JsValue, agent: &JsValue) -> JsStr {
    let mut base = sanitize_session_id(session);
    let absent = match agent {
        JsValue::Undefined | JsValue::Null => true,
        JsValue::String(s) => s.is_empty(),
        _ => false,
    };
    if !absent {
        base.push_str(&ascii_units("--agent-"));
        base.push_str(&sanitize_session_id(agent));
    }
    base
}

fn is_segment_unit(u: u16) -> bool {
    u8::try_from(u).is_ok_and(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// The server of `mcp__{server}__{tool}`: segments of `[a-zA-Z0-9-]` joined by single `_`, the
/// SHORTEST such run followed by `__` (the regex is lazy). WARNING: never widen the class: `/`,
/// `\` and `.` once made `mcp__../../etc__x` a doc path outside docs/mcp/.
pub fn server_name(tool: &JsValue) -> Option<JsStr> {
    let s = tool.as_str()?;
    let u = s.units();
    let prefix: Vec<u16> = "mcp__".encode_utf16().collect();
    if !u.starts_with(&prefix) {
        return None;
    }
    let start = prefix.len();
    let mut i = start;
    loop {
        let seg = u[i..].iter().take_while(|&&c| is_segment_unit(c)).count();
        if seg == 0 {
            return None;
        }
        i += seg;
        match (u.get(i), u.get(i + 1)) {
            (Some(95), Some(95)) => return Some(JsStr::from_units(u[start..i].to_vec())),
            (Some(95), Some(_)) => i += 1,
            _ => return None,
        }
    }
}

/// The tool suffix after `mcp__{server}__`, None when the name does not carry that prefix.
pub fn tool_suffix(tool: &JsValue, server: Option<&JsStr>) -> Option<JsStr> {
    let server = server.filter(|s| !s.is_empty())?;
    let name = tool.as_str()?;
    let mut prefix = ascii_units("mcp__");
    prefix.push_str(server);
    prefix.push_str(&ascii_units("__"));
    name.starts_with(&prefix).then(|| name.slice(prefix.len() as i64, None))
}

/// Is this a safe component of a doc path? No separator, no `.`/`..`, no NUL.
/// WARNING (security): never remove; a sub-tool comes from tool_input, i.e. external data.
pub fn is_safe_path_segment(seg: &JsValue) -> bool {
    let Some(s) = seg.as_str() else { return false };
    if s.is_empty() || s == &ascii_units(".") || s == &ascii_units("..") {
        return false;
    }
    !s.units().iter().any(|&u| u == 47 || u == 92 || u == 0)
}

/// A scalar read through a dotted path (`args.tool`), as text; None for anything else.
pub fn get_by_path(obj: &JsValue, path: &JsValue) -> Option<JsStr> {
    let path = path.as_str()?;
    if !truthy(obj) {
        return None;
    }
    let mut acc = obj.clone();
    for key in path.split(&ascii_units(".")) {
        if matches!(acc, JsValue::Undefined | JsValue::Null) {
            break;
        }
        acc = prop(&acc, &key);
    }
    matches!(acc, JsValue::String(_) | JsValue::Number(_)).then(|| to_js_string(&acc))
}

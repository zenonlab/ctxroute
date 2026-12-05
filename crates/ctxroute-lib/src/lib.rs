//! The engine's shared pure decisions (port of `src/lib-pure.js`): ids and scope keys, MCP names
//! and doc candidates, configuration switches, wiring arguments, badges and the refusal notice.
//! WARNING: zero I/O here, ever: consumed by the whole stack, its blast radius is the engine.
#![forbid(unsafe_code)]

mod args;
mod config;
mod ids;

pub use args::{declared_budget, declared_harness, declared_harness_id, parse_frame_args};
pub use config::{
    Candidate, and_chain, doc_candidate_paths, is_framework_enabled, is_server_active, mode_for, resolved_target, should_inject_for, should_show_notification,
    target_excluded, threshold_for,
};
pub use ids::{get_by_path, is_safe_path_segment, sanitize_session_id, scope_id, server_name, tool_suffix};

use ctxroute_jsops::{join, prop, prop_value, strict_equals, to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue};

/// The kernel's two ways of saying "nobody listens at this address". A CLOSED list: any other
/// code (EACCES, a truncated answer) is not a refusal and stays silent.
pub const REFUSAL_CODES: [&str; 2] = ["ECONNREFUSED", "ENOENT"];

/// Part of the contract: its second half stops a reader inferring a cause from a fact.
pub const REFUSAL_NOTICE: &str = "\u{26a0}\u{fe0f} ctxroute: the kernel REFUSED the connection to this framework's state address. That is all this hook observed \u{2014} no cause is claimed. Said once per session.";

/// The user-only badge: `<doc> [ctxroute] server (tool+subTool)`.
pub fn format_system_message(server: &JsValue, levels: &JsValue) -> JsStr {
    let mut out = JsStr::from("\u{1f4c4} [ctxroute] ");
    out.push_str(&to_js_string(server));
    if let Some(l) = levels.as_array().filter(|l| l.len() > 1) {
        out.push_str(&" (".into());
        out.push_str(&join(&l[1..], &"+".into()));
        out.push_str(&")".into());
    }
    out
}

/// THE one join of two badge fragments: `base` first, `addition` trailing behind " . ".
pub fn join_system_message(base: &JsValue, addition: &JsValue) -> JsStr {
    let text = |v: &JsValue| v.as_str().cloned().unwrap_or_default();
    let (b, a) = (text(base), text(addition));
    if a.is_empty() {
        return b;
    }
    if b.is_empty() {
        return a;
    }
    let mut out = b;
    out.push_str(&" \u{b7} ".into());
    out.push_str(&a);
    out
}

/// `{response}` once the tool has run (the shape `gate.decide` reads), None before; total on any input.
pub fn after_answer(data: &JsValue, dialect: &JsValue) -> Option<JsValue> {
    if !truthy(data) || !truthy(dialect) {
        return None;
    }
    let event = prop_value(data, &prop(dialect, &"eventField".into()));
    if !strict_equals(&event, &prop(dialect, &"event".into())) {
        return None;
    }
    Some(ctxroute_jsvalue::object(vec![("response", prop_value(data, &prop(dialect, &"responseField".into())))]))
}

/// The second moment of one action is a second invocation: `<id>-after`; an empty id stays.
pub fn moment_invocation(id: &JsValue, after: &JsValue) -> JsValue {
    if truthy(after) && truthy(id) {
        let mut s = to_js_string(id);
        s.push_str(&"-after".into());
        JsValue::String(s)
    } else {
        id.clone()
    }
}

/// Should this process say it was refused? Once per session, for a kernel refusal only.
pub fn refusal_notice(code: &JsValue, state: &JsValue) -> Option<&'static str> {
    let refused = code.as_str().is_some_and(|c| REFUSAL_CODES.iter().any(|r| c == &JsStr::from(*r)));
    let said = truthy(state) && strict_equals(&prop(state, &"refused".into()), &JsValue::Bool(true));
    (refused && !said).then_some(REFUSAL_NOTICE)
}

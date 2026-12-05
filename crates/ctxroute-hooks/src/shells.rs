//! The hook shells (ports of `src/hooks/*.js`): each one reads the harness payload, calls ONE
//! shared body and answers in its harness's dialect. A shell decides nothing.
//! WARNING: a shell RETURNS the text to print (`None` = silence); printing and leaving belong to
//! the binary's entry point, which goes through ctxroute-shell (`print_then_exit`), never a bare
//! exit that would cut a pipe past 64 KB.
//! WARNING: Node runs a shell's body inside `readStdinJson`'s try: a payload the body cannot
//! read (null, a number) throws there and the process leaves with exit 0 and nothing printed.
//! A shell here answers `None` in that case, which the entry point turns into the same exit.

use ctxroute_journal::Writer;
use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsObject, JsValue, quote};
use ctxroute_paths::runtime::Host;

use crate::guard;

/// `data.<key> || fallback`, or `None` when `data` is null or undefined (the property read
/// throws in Node).
fn read_or(data: &JsValue, key: &str, fallback: JsValue) -> Option<JsValue> {
    if matches!(data, JsValue::Null | JsValue::Undefined) {
        return None;
    }
    Some(Some(prop(data, &key.into())).filter(truthy).unwrap_or(fallback))
}

/// `doc-write-guard.js` (Claude Code, PostToolUse Write|Edit): the written path is
/// `tool_input.file_path`, taken only when it is a string.
pub fn doc_write_guard(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let input = read_or(data, "tool_input", JsValue::Object(JsObject::new()))?;
    let file_path = prop(&input, &"file_path".into());
    let paths = if file_path.as_str().is_some() { vec![file_path] } else { Vec::new() };
    guard::run(h, writer, &paths).map(|v| quote(&v))
}

/// `codex-doc-write-guard.js` (Codex, PostToolUse): the written paths are INSIDE the
/// `apply_patch` text, extracted by the SAME parser as the injection match, so a patch that
/// matches on the way in is guarded on the way out, by construction.
pub fn codex_doc_write_guard(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let tool = read_or(data, "tool_name", JsValue::from(""))?;
    let input = read_or(data, "tool_input", JsValue::Object(JsObject::new()))?;
    let keys = ctxroute_match::profile_words(ctxroute_profile::DEFAULT_PROFILE.path_keys);
    let paths: Vec<JsValue> = ctxroute_match::extract_file_paths(&tool, &input, &keys).into_iter().map(JsValue::String).collect();
    guard::run(h, writer, &paths).map(|v| quote(&v))
}

/// What a hook reads on stdin: a JSON payload, journaled or not when it is not JSON (Node's
/// `readStdinJson` error callback: some shells say it, others only exit 0), or nothing at all
/// (a hook whose stdout becomes context and that never reads stdin).
pub enum Input {
    Json(Option<&'static str>),
    Ignored,
}

/// One wired hook: its name in the wiring, its body, what it reads, and its process deadline.
pub struct Shell {
    pub name: &'static str,
    pub run: fn(&Host, &Writer, &JsValue) -> Option<String>,
    pub input: Input,
    /// `deadline.arm({ ms })` of the Node file; `None` is its bare `arm()`.
    /// WARNING: a shell that waits on something long (wrap-up-stop's judges) MUST carry its own
    /// deadline here: the default would end the process before its work, in silence.
    pub deadline_ms: Option<f64>,
}

/// Every hook `ctxroute hook <name>` answers to.
pub const SHELLS: &[Shell] = &[
    Shell { name: "doc-write-guard", run: doc_write_guard, input: Input::Json(None), deadline_ms: None },
    Shell { name: "codex-doc-write-guard", run: codex_doc_write_guard, input: Input::Json(None), deadline_ms: None },
    Shell { name: "turn-count", run: crate::turn_count::turn_count, input: Input::Json(Some("turn-count")), deadline_ms: None },
    Shell { name: "ctxroute-reset", run: crate::reset::reset, input: Input::Json(Some("ctxroute-reset")), deadline_ms: None },
    Shell { name: "session-inject", run: crate::session::session_inject, input: Input::Json(Some("session-inject")), deadline_ms: None },
    Shell { name: "doc-inject", run: crate::gate::doc_inject, input: Input::Json(None), deadline_ms: None },
    Shell { name: "codex-doc-inject", run: crate::gate::codex_doc_inject, input: Input::Json(None), deadline_ms: None },
    Shell { name: "mod-endpoint", run: crate::mod_endpoint::mod_endpoint, input: Input::Ignored, deadline_ms: None },
    Shell { name: "daemon-ensure", run: crate::daemon_ensure::daemon_ensure, input: Input::Ignored, deadline_ms: None },
    Shell { name: "canary-check", run: crate::canary_check::canary_check, input: Input::Json(Some("canary-check")), deadline_ms: None },
    Shell { name: "wrap-up-observe", run: ctxroute_wrapup_io::wrap_up::wrap_up_observe, input: Input::Json(Some("wrap-up-observe")), deadline_ms: None },
    Shell { name: "wrap-up-touch", run: ctxroute_wrapup_io::wrap_up::wrap_up_touch, input: Input::Json(Some("wrap-up-touch")), deadline_ms: None },
    Shell { name: "wrap-up-stop", run: ctxroute_wrapup_io::wrap_up_stop::wrap_up_stop, input: Input::Json(Some("wrap-up-stop")), deadline_ms: Some(ctxroute_wrapup_io::wrap_up_stop::DEADLINE_MS) },
];

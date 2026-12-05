//! The output forms shared by every gate shell (ports of `denyOutput`, `noticeOutput`,
//! `afterOutput` and `modOutput` from `src/pretool-core.js`): one copy per form, since two
//! copies of one JSON diverge.
//! WARNING: a notice SPEAKS WITHOUT DECIDING: `{systemMessage}` alone, never a
//! `permissionDecision`, which would authorise the call as a side effect.
//! WARNING: after the tool answered there is NO refusal form: the action already ran, so the
//! decision is ignored and the knowledge travels as information.
//! WARNING: the mod's refusal text is `deny_output`'s, byte for byte, taken from it.

use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};

pub const REFUSAL_HEADER: &str = "[ACTION REFUSED \u{2014} read this, then start over]\n\n";

fn text(s: &JsStr) -> JsValue {
    JsValue::String(s.clone())
}

/// `denyOutput(fullDoc)`.
pub fn deny_output(full_doc: &JsStr) -> JsValue {
    let mut reason = JsStr::from(REFUSAL_HEADER);
    reason.push_str(full_doc);
    object(vec![("hookSpecificOutput", object(vec![("hookEventName", "PreToolUse".into()), ("permissionDecision", "deny".into()), ("permissionDecisionReason", JsValue::String(reason))]))])
}

/// `noticeOutput(systemMessage)`.
pub fn notice_output(message: &JsStr) -> JsValue {
    object(vec![("systemMessage", text(message))])
}

fn with_message(mut out: JsObject, message: &JsStr) -> JsValue {
    if !message.is_empty() {
        out.insert("systemMessage".into(), text(message));
    }
    JsValue::Object(out)
}

/// `afterOutput(_decision, fullDoc, systemMessage)`.
pub fn after_output(_decision: &JsValue, full_doc: &JsStr, message: &JsStr) -> JsValue {
    if full_doc.is_empty() {
        return notice_output(message);
    }
    let mut out = JsObject::new();
    out.insert("hookSpecificOutput".into(), object(vec![("hookEventName", "PostToolUse".into()), ("additionalContext", text(full_doc))]));
    with_message(out, message)
}

/// The PreToolUse context form; `decision` names the harness's `permissionDecision`, `None`
/// for a harness that takes none outside a refusal (Codex).
pub fn context_output(decision: Option<&str>, full_doc: &JsStr, message: &JsStr) -> JsValue {
    let mut inner = vec![("hookEventName", JsValue::from("PreToolUse"))];
    if let Some(d) = decision {
        inner.push(("permissionDecision", JsValue::from(d)));
    }
    inner.push(("additionalContext", text(full_doc)));
    let mut out = JsObject::new();
    out.insert("hookSpecificOutput".into(), object(inner));
    with_message(out, message)
}

/// Claude Code's PreToolUse dialect (`output` of `src/hooks/doc-inject.js`), shared by the
/// spawned gate shell and the daemon: a refusal, a notice alone, or the context allowed.
pub fn claude_output(decision: &JsValue, full_doc: &JsStr, message: &JsStr) -> JsValue {
    if *decision == JsValue::from("deny") {
        return deny_output(full_doc);
    }
    if full_doc.is_empty() {
        return notice_output(message);
    }
    context_output(Some("allow"), full_doc, message)
}

/// `modOutput(decision, fullDoc, systemMessage)`.
pub fn mod_output(decision: &JsValue, full_doc: &JsStr, message: &JsStr) -> JsValue {
    let mut out = JsObject::new();
    if *decision == JsValue::from("deny") {
        let reason = prop(&prop(&deny_output(full_doc), &"hookSpecificOutput".into()), &"permissionDecisionReason".into());
        out.insert("deny".into(), reason);
    } else if truthy(&text(full_doc)) {
        out.insert("context".into(), text(full_doc));
    }
    with_message(out, message)
}

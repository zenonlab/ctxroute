//! The validators: a file doc (`validate`), an MCP doc (`validate_mcp`) and a session doc
//! (`validate_session`). WARNING: an invalid frontmatter MUST be RED: a misspelt `match:` is a
//! silent doc, the very bug the frontmatter exists to kill. Messages kept byte for byte.

use crate::forms::{RULE_KEYS, is_match_decl, is_rules_decl, keys_form_error, note_errors, operator_form_errors, text};
use crate::registry::{REGISTRY, setting_errors};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};

pub const TRIGGERS: [&str; 3] = ["match", "rules", "tool"];
pub const INJECT: [&str; 1] = ["never"];
pub const WILDCARD: &str = "*";

/// Every key a file doc may carry: triggers and meta, the per-rule operators, `note`, settings.
pub fn known_keys() -> Vec<&'static str> {
    let mut keys = vec!["match", "mcp", "rules", "tool", "inject"];
    keys.extend(RULE_KEYS.iter().filter(|k| **k != "pattern"));
    keys.push("note");
    keys.extend(REGISTRY.iter().map(|s| s.name));
    keys
}

/// The `tool:` declaration as a list (a string is a list of one).
pub fn tool_list(data: &JsValue) -> Vec<JsValue> {
    match ctxroute_jsops::prop(data, &"tool".into()) {
        s @ JsValue::String(_) => vec![s],
        JsValue::Array(l) => l,
        _ => Vec::new(),
    }
}

fn get<'a>(data: &'a JsObject, k: &str) -> Option<&'a JsValue> {
    data.get_ascii(k)
}

fn non_empty_list(v: Option<&JsValue>) -> bool {
    v.and_then(JsValue::as_array).is_some_and(|l| !l.is_empty())
}

/// The file-corpus validator.
pub fn validate(data: &JsObject) -> Vec<String> {
    let mut errs = Vec::new();
    let has = |k: &str| get(data, k).is_some();
    let declares: Vec<&str> = TRIGGERS.iter().copied().filter(|k| has(k)).collect();
    let silence = get(data, "inject") == Some(&JsValue::from("never"));
    let inert_mcp = has("mcp");
    if inert_mcp {
        errs.push("`mcp:` triggers NOTHING here: an MCP doc is triggered by its PATH (`docs/mcp/{server}.md`), never by a frontmatter key. Move the file, and keep only mode/threshold/driftUnit inside it.".to_string());
    }
    if declares.is_empty() && !silence && !inert_mcp {
        errs.push("no trigger: you need `match` (path), `rules` (per-entry paths) and/or `tool` (exact name of a tool) \u{2014} without one the doc will NEVER be injected. An MCP doc, for its part, is triggered by its PATH (`docs/mcp/{server}.md`), not by a key. If the silence is INTENDED (reference doc), declare it: `inject: never`.".to_string());
    }
    for k in declares.iter().filter(|k| **k != "rules") {
        if !get(data, k).is_some_and(is_match_decl) {
            errs.push(format!("`{k}` empty or badly typed (non-empty string or list) \u{2014} without it the doc will NEVER be injected"));
        }
    }
    let object = JsValue::Object(data.clone());
    if has("tool") && tool_list(&object).contains(&JsValue::from(WILDCARD)) && !non_empty_list(get(data, "scope")) && !non_empty_list(get(data, "exclude")) && !has("cost") {
        errs.push("`tool: [\"*\"]` without `scope` or `exclude`: the doc would be injected on EVERY tool call. Add `scope` (what the command does) or `exclude` (the tools to set aside). For a truly universal doc, use `docs/session/`.".to_string());
    }
    if let Some(rules) = get(data, "rules") {
        errs.extend(is_rules_decl(rules));
        for k in ["match", "scope", "exclude"].into_iter().filter(|k| has(k)) {
            errs.push(format!("`rules` contradicts `{k}` \u{2014} the per-entry rules ALREADY carry pattern/scope/exclude, two truths = drift"));
        }
    }
    if silence && !declares.is_empty() {
        errs.push(format!("`inject: never` contradicts `{}` \u{2014} a doc is triggered OR deliberately mute, never both", declares.join("`/`")));
    }
    if let Some(v) = get(data, "inject").filter(|v| !INJECT.iter().any(|w| *v == &JsValue::from(*w))) {
        errs.push(format!("`inject` invalid: {} (only admitted value: {})", text(v), INJECT.join("|")));
    }
    errs.extend(operator_form_errors(data, ""));
    if let Some(keys) = get(data, "keys")
        && keys_form_error(keys, "keys").is_none()
        && declares.is_empty()
        && !has("scope")
        && !has("exclude")
    {
        errs.push("`keys` alone changes NOTHING: it narrows WHERE `match`/`scope`/`exclude` look. Add the operator it is meant to restrict.".to_string());
    }
    errs.extend(setting_errors(data));
    errs.extend(note_errors(data));
    // Built once per process, joined only when a key is unknown: rebuilding and joining the list
    // for every doc of a 3,278-doc corpus was pure waste (measured 2026-11-26).
    static KNOWN: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(known_keys);
    for (k, _) in data.iter() {
        if !KNOWN.iter().any(|w| k.eq_ascii(w)) {
            errs.push(format!("unknown key: `{k}` (known: {})", KNOWN.join(", ")));
        }
    }
    errs
}

/// The MCP-corpus validator: the path is the trigger, only `note` and the settings are admitted.
pub fn validate_mcp(data: &JsObject) -> Vec<String> {
    let admitted: Vec<&str> = std::iter::once("note").chain(REGISTRY.iter().map(|s| s.name)).collect();
    let listed = admitted.join(", ");
    let mut errs: Vec<String> = data
        .iter()
        .filter(|(k, _)| !admitted.iter().any(|w| *k == &JsStr::from(*w)))
        .map(|(k, _)| format!("unknown key for an MCP doc: `{k}` (admitted: {listed})"))
        .collect();
    errs.extend(setting_errors(data));
    errs.extend(note_errors(data));
    errs
}

/// The session-corpus validator: the folder is the trigger; a setting that means nothing at
/// start is refused WITH its registry reason, never accepted and inert.
pub fn validate_session(data: &JsObject) -> Vec<String> {
    let meaningful: Vec<&str> = REGISTRY.iter().filter(|s| s.at_start.is_none()).map(|s| s.name).collect();
    let mut errs = Vec::new();
    for (k, _) in data.iter() {
        let name = k.to_utf8_lossy();
        if name == "note" || meaningful.contains(&name.as_str()) {
            continue;
        }
        let inherited = ctxroute_jsops::OBJECT_PROTOTYPE_KEYS.contains(&name.as_str());
        errs.push(match REGISTRY.iter().find(|s| s.name == name) {
            Some(s) => format!("`{k}` means nothing in a session doc: {}", s.at_start.unwrap_or_default()),
            // `k in registry` sees Object.prototype too, whose members carry no reason.
            None if inherited => format!("`{k}` means nothing in a session doc: undefined"),
            None => format!("unknown key for a session doc: `{k}` (admitted: note, {} \u{2014} the folder is the trigger)", meaningful.join(", ")),
        });
    }
    errs.extend(setting_errors(data));
    errs.extend(note_errors(data));
    if let Some(start) = get(data, "category").and_then(ctxroute_category::start_error) {
        errs.push(format!("`category` {start}"));
    }
    errs
}

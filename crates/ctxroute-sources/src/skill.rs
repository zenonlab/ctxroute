//! The `skill` source (port of `src/sources/skill.js`): a skill is injected by PERIMETER, on
//! three dimensions in UNION, deduplicated per doc: FILE (`match`/`scope`/`exclude` or per-entry
//! `rules`, through the file source itself), SERVERS (`srv`, `srv/tool`, `srv/sub-tool`) and
//! TOOL (exact name or `*`). WARNING: every dimension goes through the SAME filters (`shouldSkip`):
//! a dimension that ignores them is defect 39, the one the spec-differential exists for.

use crate::tool::{payload_field, payload_input, targets};
use ctxroute_frontmatter::tool_list;
use ctxroute_jsops::{includes, prop, prop_ref, to_js_string, truthy};
use std::borrow::Cow;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_lib::{and_chain, get_by_path, server_name, tool_suffix};
use ctxroute_match::{inherit_filters, matching_docs, should_skip_tool};

pub const DOC_PREFIX: &str = "skill/";

/// `Object.keys(v)`: own enumerable keys (an array or a string lists its indices).
pub fn own_keys(v: &JsValue) -> Vec<JsStr> {
    match v {
        JsValue::Object(o) => o.iter().map(|(k, _)| k.clone()).collect(),
        JsValue::Array(a) => (0..a.len()).map(|i| JsStr::from(i.to_string().as_str())).collect(),
        JsValue::String(s) => (0..s.len()).map(|i| JsStr::from(i.to_string().as_str())).collect(),
        _ => Vec::new(),
    }
}

/// `{...v}`: a copy of the own enumerable properties.
pub fn spread(v: &JsValue) -> JsObject {
    let mut out = JsObject::new();
    if let JsValue::Object(o) = v {
        return o.clone();
    }
    for k in own_keys(v) {
        let value = prop(v, &k);
        out.insert(k, value);
    }
    out
}

/// `or_empty` over a borrowed read: the value stays borrowed when it is truthy.
fn or_empty_ref(v: Cow<'_, JsValue>) -> Cow<'_, JsValue> {
    if truthy(&v) { v } else { Cow::Owned(JsValue::Object(JsObject::new())) }
}

fn or_empty(v: JsValue) -> JsValue {
    if truthy(&v) { v } else { JsValue::Object(JsObject::new()) }
}

fn skills_of(config: &JsValue) -> Cow<'_, JsValue> {
    or_empty_ref(if truthy(config) { prop_ref(config, &"skills".into()) } else { Cow::Borrowed(config) })
}

fn doc_id(name: &JsStr) -> JsStr {
    let mut d = JsStr::from(DOC_PREFIX);
    d.push_str(name);
    d
}

/// The file rules of every skill entry: per-entry `rules` (each carrying the cascaded filters),
/// else one rule per string of `match`.
pub fn skill_rules(config: &JsValue) -> Vec<JsValue> {
    let skills = skills_of(config);
    let defaults = [&"defaults".into(), &"skill".into()].iter().try_fold(config.clone(), |acc, k| truthy(&acc).then(|| prop(&acc, k)));
    let defaults = defaults.filter(truthy).unwrap_or(JsValue::Undefined);
    let mut rules = Vec::new();
    for name in own_keys(&skills) {
        let entry = or_empty_ref(prop_ref(&skills, &name));
        let doc = JsValue::String(doc_id(&name));
        if let JsValue::Array(list) = prop_ref(&entry, &"rules".into()).as_ref() {
            for r in list {
                let mut rule = spread(r);
                rule.insert("doc".into(), doc.clone());
                inherit_filters(r, &defaults).iter().for_each(|(k, v)| rule.insert(k.clone(), v.clone()));
                rules.push(JsValue::Object(rule));
            }
            continue;
        }
        let Cow::Borrowed(JsValue::Array(patterns)) = prop_ref(&entry, &"match".into()) else { continue };
        for pattern in patterns.iter().filter(|p| matches!(p, JsValue::String(_))) {
            let mut rule = JsObject::new();
            rule.insert("pattern".into(), pattern.clone());
            rule.insert("doc".into(), doc.clone());
            inherit_filters(&entry, &defaults).iter().for_each(|(k, v)| rule.insert(k.clone(), v.clone()));
            rules.push(JsValue::Object(rule));
        }
    }
    rules
}

fn file_matches(config: &JsValue, payload: &JsValue) -> Vec<JsStr> {
    let p = or_empty(payload.clone());
    let mut input = spread(&or_empty(prop(&p, &"toolInput".into())));
    input.insert("cwd".into(), prop(&p, &"cwd".into()));
    let mut gesture = spread(&p);
    gesture.insert("toolInput".into(), JsValue::Object(input));
    matching_docs(&JsValue::Array(skill_rules(config)), &JsValue::Object(gesture))
}

/// The SERVERS dimension: an entry naming the server, `server/tool` or `server/sub-tool`.
pub fn server_matches(config: &JsValue, payload: &JsValue) -> Vec<JsStr> {
    let tool = payload_field(payload, "toolName");
    let Some(server) = server_name(&tool) else { return Vec::new() };
    let joined = |tail: &JsValue| {
        let mut s = server.clone();
        s.push_str(&JsStr::from("/"));
        s.push_str(&to_js_string(tail));
        JsValue::String(s)
    };
    let suffix = tool_suffix(&tool, Some(&server)).map_or(JsValue::Null, JsValue::String);
    let server_value = JsValue::String(server.clone());
    let param = if truthy(config) { and_chain(config, &server_value, "subToolParam") } else { config.clone() };
    let input = payload_input(payload);
    let sub = get_by_path(&input, &param).map_or(JsValue::Null, |s| joined(&JsValue::String(s)));
    let wanted = [server_value.clone(), joined(&suffix), sub];
    let skills = skills_of(config);
    let mut out = Vec::new();
    for name in own_keys(&skills) {
        let entry = or_empty_ref(prop_ref(&skills, &name));
        let servers = prop_ref(&entry, &"servers".into());
        let Some(servers) = servers.as_array() else { continue };
        if wanted.iter().any(|w| includes(servers, w)) && !should_skip_tool(&entry, &tool, &input) {
            out.push(doc_id(&name));
        }
    }
    out
}

/// The TOOL dimension: an entry whose `tool` names this tool (exact or `*`).
pub fn tool_matches(config: &JsValue, payload: &JsValue) -> Vec<JsStr> {
    let skills = skills_of(config);
    let tool = payload_field(payload, "toolName");
    let input = payload_input(payload);
    own_keys(&skills)
        .into_iter()
        .filter(|name| {
            let entry = or_empty_ref(prop_ref(&skills, name));
            targets(&tool_list(&entry), &tool) && !should_skip_tool(&entry, &tool, &input)
        })
        .map(|name| doc_id(&name))
        .collect()
}

/// The skills this gesture selects: file, then servers, then tool dimension, each doc once.
pub fn matching_skills(config: &JsValue, payload: &JsValue) -> Vec<JsStr> {
    let mut out: Vec<JsStr> = Vec::new();
    for doc in file_matches(config, payload).into_iter().chain(server_matches(config, payload)).chain(tool_matches(config, payload)) {
        if !out.contains(&doc) {
            out.push(doc);
        }
    }
    out
}

/// The skill name of a `skill/<name>` doc id.
pub fn skill_name_from_doc(doc: &JsValue) -> JsStr {
    to_js_string(doc).slice(DOC_PREFIX.len() as i64, None)
}

/// The fallback body when the skill file is unreadable: a pointer, never a copy.
pub fn pointer_body(name: &JsStr) -> JsStr {
    let name = name.to_utf8_lossy();
    JsStr::from(
        format!(
            "# Project perimeter \u{2192} load the skill `{name}`\n\nYou have entered the perimeter of the skill `{name}`. BEFORE acting: load it via the Skill tool \u{2014} it carries the complete mental model of the project (SINGLE SOURCE). Never copy its content elsewhere."
        )
        .as_str(),
    )
}

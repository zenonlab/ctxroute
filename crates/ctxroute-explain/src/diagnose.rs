//! `diagnose(docId, text, payload)` of `tools/explain.js`: ONE doc's verdict and its reason.
//! WARNING: every "why NOT" comes from a PROBE that re-queries the REAL sources with the rule
//! amputated of ONE operator (`keys`, then the filters, then `scope`), never from a second
//! matching logic: a reason invented here would describe an engine that does not exist. A
//! missing reason is a new probe, never a homemade condition.

use ctxroute_frontmatter::{TRIGGERS, WILDCARD, parse, tool_list, validate};
use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};
use ctxroute_match::{MAX_DEPTH, MAX_SIZE, bash_candidates, extract_file_paths, matching_docs, profile_words, text_values};
use ctxroute_profile::DEFAULT_PROFILE;
use ctxroute_sources::loader::rules_from_corpus;
use ctxroute_sources::tool as tool_source;

use crate::json;

pub struct Diag {
    pub doc: String,
    pub declares: Vec<String>,
    pub injects: bool,
    pub motif: String,
    pub detail: Option<JsValue>,
    pub trap: Option<String>,
}

fn matches_with(rules: &[JsValue], payload: &JsValue) -> bool {
    !matching_docs(&JsValue::Array(rules.to_vec()), payload).is_empty()
}

/// `{ pattern, doc, keys }` (+ `exclude` when `with_exclude`): the rule without its filters.
fn amputated(rules: &[JsValue], with_exclude: bool) -> Vec<JsValue> {
    rules
        .iter()
        .map(|r| {
            let mut o = JsObject::new();
            for k in ["pattern", "doc", "keys"] {
                o.insert(JsStr::from(k), r.field(k).clone());
            }
            if with_exclude && truthy(r.field("exclude")) {
                o.insert(JsStr::from("exclude"), r.field("exclude").clone());
            }
            JsValue::Object(o)
        })
        .collect()
}

/// The rule without its `keys` key at all.
fn sans_keys(rules: &[JsValue]) -> Vec<JsValue> {
    rules.iter().map(|r| with_field(r, "keys", None)).collect()
}

/// A copy of `v` with `key` set (`Some`) or removed (`None`).
fn with_field(v: &JsValue, key: &str, value: Option<JsValue>) -> JsValue {
    let mut o = JsObject::new();
    for (k, x) in v.as_object().into_iter().flat_map(JsObject::iter) {
        if *k != JsStr::from(key) {
            o.insert(k.clone(), x.clone());
        } else if let Some(val) = &value {
            o.insert(k.clone(), val.clone());
        }
    }
    if let (Some(val), None) = (&value, v.as_object().and_then(|x| x.get(&JsStr::from(key)))) {
        o.insert(JsStr::from(key), val.clone());
    }
    JsValue::Object(o)
}

/// `testedContexts(payload)`: the paths, then the shell candidates of a `Bash` command.
pub fn tested_contexts(payload: &JsValue) -> Vec<JsStr> {
    let (tool, input) = (payload.field("toolName"), payload.field("toolInput"));
    let mut out = extract_file_paths(tool, input, &profile_words(DEFAULT_PROFILE.path_keys));
    if let Some(command) = input.field("command").as_str().filter(|c| !c.is_empty()) {
        if tool.as_str().is_some_and(|t| *t == JsStr::from("Bash")) {
            out.extend(bash_candidates(command));
        }
    }
    out
}

/// `/^\s*git\s+/`.
fn is_git(command: &str) -> bool {
    let rest = command.trim_start_matches(|c: char| u16::try_from(u32::from(c)).is_ok_and(ctxroute_jstext_space));
    rest.strip_prefix("git").is_some_and(|r| r.chars().next().is_some_and(|c| u16::try_from(u32::from(c)).is_ok_and(ctxroute_jstext_space)))
}

fn ctxroute_jstext_space(u: u16) -> bool {
    JsStr::from_units(vec![u]).is_blank()
}

pub fn diagnose(doc_id: &str, text: &str, payload: &JsValue) -> Diag {
    let parsed = parse(&JsValue::from(text));
    let fm = JsValue::Object(parsed.data.clone());
    let declares: Vec<String> = TRIGGERS.iter().filter(|k| parsed.data.get(&JsStr::from(**k)).is_some()).map(|k| (*k).to_string()).collect();
    let base = |injects: bool, motif: String| Diag { doc: doc_id.to_string(), declares: declares.clone(), injects, motif, detail: None, trap: None };
    let errs = validate(&parsed.data);
    if !errs.is_empty() {
        let mut d = base(false, "INVALID FRONTMATTER \u{2014} the loader ignores the doc (loader.js), it is dead for ALL payloads".into());
        d.detail = Some(JsValue::Array(errs.iter().map(|e| JsValue::from(e.as_str())).collect()));
        return d;
    }
    if fm.field("inject").as_str().is_some_and(|v| *v == JsStr::from("never")) {
        return base(false, "INTENTIONAL SILENCE (`inject: never`) \u{2014} reference doc, never auto-injected".into());
    }
    if parsed.body.is_blank() {
        return base(false, "EMPTY BODY once the frontmatter is removed \u{2014} filtered by the adapter (protect-files parity)".into());
    }
    let corpus = JsValue::Array(vec![object(vec![("doc", JsValue::from(doc_id)), ("text", JsValue::from(text))])]);
    let rules = rules_from_corpus(&corpus, &JsValue::Undefined);
    if matches_with(&rules, payload) {
        return base(true, "MATCH through the path/the command (`match`/`rules`)".into());
    }
    let tool_name = payload.field("toolName");
    if parsed.data.get(&JsStr::from("tool")).is_some() {
        let entry = |f: JsValue| object(vec![("doc", JsValue::from(doc_id)), ("fm", f)]);
        if !tool_source::matching_docs(&[entry(fm.clone())], payload).is_empty() {
            return base(true, "MATCH through the TOOL NAME (`tool`)".into());
        }
        let names = tool_list(&fm);
        if !tool_source::targets(&names, tool_name) {
            let mut d = base(false, format!("`tool` declared but the received tool is NOT in it \u{2014} declared: {}, received: {}", json(&JsValue::Array(names.clone())), json(tool_name)));
            if names.iter().any(|n| n.as_str().is_some_and(|s| *s == JsStr::from(WILDCARD))) {
                d.trap = Some("\u{26a0}\u{fe0f} `*` IS a wildcard, but it requires a NON-EMPTY tool name \u{2014} here the payload carries none. Check your `--tool`.".into());
            }
            return d;
        }
        let keys = fm.field("keys");
        if !matches!(keys, JsValue::Undefined) && !tool_source::matching_docs(&[entry(with_field(&fm, "keys", Some(JsValue::Undefined)))], payload).is_empty() {
            return base(false, format!("`keys` SILENCED this rule \u{2014} without it, it would inject. Declared: {}", json(keys)));
        }
        if !tool_source::matching_docs(&[entry(with_field(&fm, "scope", Some(JsValue::Undefined)))], payload).is_empty() {
            let mut d = base(false, format!("`scope` NOT SATISFIED \u{2014} expects one of {} in the tool parameters", json(fm.field("scope"))));
            let input = payload.field("toolInput");
            let input = if truthy(input) { input.clone() } else { JsValue::Object(JsObject::new()) };
            if let Some(t) = text_values(&input, None).truncated {
                d.trap = Some(format!("\u{26a0}\u{fe0f} Payload TRUNCATED ({t}) before the scope was evaluated \u{2014} bounds {MAX_DEPTH} depth levels / {MAX_SIZE} characters. The term you are looking for may live in the unread part."));
            }
            return d;
        }
        return base(false, format!("`exclude` REJECTED the tool name \u{2014} excluded: {}", json(fm.field("exclude"))));
    }
    if rules.is_empty() {
        let inert: Vec<&String> = declares.iter().filter(|k| !matches!(k.as_str(), "match" | "rules" | "tool")).collect();
        if !inert.is_empty() {
            let mut d = base(false, format!("INERT TRIGGER HERE: `{}` is consumed by NO source of the file corpus", inert.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("`/`")));
            d.trap = Some("An MCP doc is triggered by its PATH (docs/mcp/{server}.md), never by a frontmatter key. Move the file. Target REFACTOR-PLAN \u{a7}A.".into());
            return d;
        }
        return base(false, "NO usable trigger".into());
    }
    let command = payload.field("toolInput").field("command").as_str().map(JsStr::to_utf8_lossy).unwrap_or_default();
    if tool_name.as_str().is_some_and(|t| *t == JsStr::from("Bash")) && is_git(&command) {
        let mut d = base(false, "GIT COMMAND IGNORED BY CONSTRUCTION (sources/file.js) \u{2014} a file name inside a commit message would produce a false positive".into());
        d.trap = Some("Test with a NON-git command: the silence here says nothing about your rule.".into());
        return d;
    }
    let declared = |k: &str| JsValue::Array(rules.iter().map(|r| r.field(k).clone()).filter(truthy).collect());
    if rules.iter().any(|r| !matches!(prop(r, &JsStr::from("keys")), JsValue::Undefined)) && matches_with(&sans_keys(&rules), payload) {
        let mut d = base(false, format!("`keys` SILENCED this rule \u{2014} without it, it would inject. Declared: {}", json(&declared("keys"))));
        d.trap = Some("\u{26a0}\u{fe0f} `keys` chooses WHICH parameter keys are readable. A `-name` removes one from the default universe; a bare list REPLACES that universe entirely \u{2014} so a whitelist naming only path keys leaves NO command key, and vice versa.".into());
        return d;
    }
    if !matches_with(&amputated(&rules, false), payload) {
        let mut d = base(false, "NO PATTERN matches".into());
        let patterns = JsValue::Array(rules.iter().map(|r| r.field("pattern").clone()).collect());
        let contexts = JsValue::Array(tested_contexts(payload).into_iter().map(JsValue::String).collect());
        d.detail = Some(object(vec![("patterns", patterns), ("testedContexts", contexts)]));
        d.trap = Some("\u{26a0}\u{fe0f} `match` looks at PATHS (+ the POSIX shell command), NEVER at every parameter. To react to a GESTURE: `tool` + `scope`.".into());
        return d;
    }
    if !matches_with(&amputated(&rules, true), payload) {
        return base(false, format!("`exclude` REJECTED the path \u{2014} excluded: {}", json(&declared("exclude"))));
    }
    base(false, format!("`scope` NOT SATISFIED \u{2014} expects one of {} in the tool parameters", json(&declared("scope"))))
}

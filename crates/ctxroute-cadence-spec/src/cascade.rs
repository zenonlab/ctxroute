//! The cascade of every setting, `category` against the context, the global filter by target and
//! the filter on the answer: each said from the intention, never read off the engine.

use crate::words::{Condition, bare_word, conditions_of, field, is_text, key, space_of, valid};
use ctxroute_jsops::{prop_value, to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, parse};
use std::collections::HashSet;

/// The modes of the filter by target the model knows; any other filters nothing.
fn known_filter_mode(mode: &JsValue) -> bool {
    is_text(mode, "whitelist") || is_text(mode, "blacklist") || is_text(mode, "none")
}

/// Which settings read the GLOBAL stage, and under which config key. `enforce` and `category` have
/// none on purpose: a global refusal or restriction would hit the first gesture of every session.
fn global_key(setting: &str) -> Option<&'static str> {
    Some(match setting {
        "mode" => "mode",
        "threshold" => "defaultThreshold",
        "driftUnit" => "defaultDriftUnit",
        "gap" => "defaultGap",
        "tiers" => "defaultTiers",
        _ => return None,
    })
}

/// The framework's own value, which exists with no config at all. A skill is project knowledge
/// (`once`), a doc a guardrail that must come back (`smart`).
fn framework(setting: &str, owner: &JsValue) -> JsValue {
    match setting {
        "mode" => JsValue::String(key(if is_text(owner, "skill") { "once" } else { "smart" })),
        "threshold" => JsValue::Number(4.0),
        "driftUnit" => JsValue::String(key("tool")),
        "enforce" => JsValue::Bool(false),
        "category" => JsValue::Array(Vec::new()),
        _ => JsValue::Null,
    }
}

/// `config || {}`.
fn or_empty(v: &JsValue) -> JsValue {
    if truthy(v) { v.clone() } else { JsValue::Object(Default::default()) }
}

/// `(cfg.defaults && owner && cfg.defaults[owner]) || {}`: the stage of the doc's category.
fn category_stage(cfg: &JsValue, owner: &JsValue) -> JsValue {
    let defaults = field(cfg, "defaults");
    if truthy(&defaults) && truthy(owner) { or_empty(&prop_value(&defaults, owner)) } else { or_empty(&JsValue::Undefined) }
}

/// The effective value of ONE setting for ONE doc: the first authority declaring a VALID value.
pub fn resolve(word: &str, settings: &JsValue, entry: &JsValue, owner: &JsValue) -> JsValue {
    let setting = word;
    let cfg = or_empty(settings);
    if truthy(entry) {
        let own = field(entry, setting);
        if valid(setting, &own) {
            return own;
        }
    }
    let of_category = field(&category_stage(&cfg, owner), setting);
    if valid(setting, &of_category) {
        return of_category;
    }
    if let Some(global) = global_key(setting).filter(|_| !(setting == "mode" && is_text(owner, "skill"))) {
        let value = field(&cfg, global);
        if valid(setting, &value) {
            return value;
        }
    }
    framework(setting, owner)
}

/// The conditions THIS doc requires of its context; empty = unrestricted.
pub fn category_of(config: &JsValue, decl: &JsValue, owner: &JsValue) -> Vec<Condition> {
    conditions_of(&resolve("category", config, decl, owner))
}

/// The strings of a list value, as a set (any other element never equals a word).
fn strings_of(v: &JsValue) -> HashSet<JsStr> {
    let mut carried = HashSet::new();
    for item in v.items() {
        if let JsValue::String(name) = item {
            carried.insert(name.clone());
        }
    }
    carried
}

/// Is this doc EXCLUDED by who the context is? Fail-CLOSED: a condition holds when a wanted name is
/// carried (or nothing is wanted) and no forbidden name is carried or unknowable.
pub fn category_excluded_spec(config: &JsValue, decl: &JsValue, owner: &JsValue, session: &JsValue) -> bool {
    let conditions = category_of(config, decl, owner);
    if conditions.is_empty() {
        return false;
    }
    let context = if session.as_object().is_some() { session.clone() } else { JsValue::Undefined };
    let has = strings_of(&field(&context, "categories"));
    let known = strings_of(&field(&context, "measured"));
    let holds = |condition: &Condition| {
        let (mut wants, mut met, mut vetoed) = (false, false, false);
        for w in condition {
            if w.starts_with(&key("-")) {
                let name = w.substring(1, None);
                if space_of(&name).is_some_and(|space| !known.contains(&key(space))) || has.contains(&name) {
                    vetoed = true;
                }
            } else {
                wants = true;
                met |= has.contains(w);
            }
        }
        !vetoed && (met || !wants)
    };
    !conditions.iter().all(holds)
}

/// Does this doc restrict by IDENTITY? Such an exclusion is the expected shape of a fleet of agents
/// and is never reported.
pub fn restricts_identity(config: &JsValue, decl: &JsValue, owner: &JsValue) -> bool {
    category_of(config, decl, owner).iter().any(|c| c.iter().any(|w| space_of(&bare_word(w)).is_some()))
}

/// The global filter by target: the FIRST stage (category, then global) naming a known mode
/// decides and hands over its OWN list, never a neighbour's.
fn filter_of(config: &JsValue, owner: &JsValue) -> (JsValue, Vec<JsValue>) {
    let cfg = or_empty(config);
    for stage in [category_stage(&cfg, owner), cfg.clone()] {
        let mode = field(&stage, "filterMode");
        if known_filter_mode(&mode) {
            return (mode, field(&stage, "filterList").as_array().map(<[JsValue]>::to_vec).unwrap_or_default());
        }
    }
    (JsValue::String(key("none")), Vec::new())
}

/// The acting tool's MCP server: `mcp__<segments joined by single underscores>__...`.
fn server_of(name: &JsStr) -> Option<JsStr> {
    let u = name.units();
    let underscore = u16::from(b'_');
    if !name.starts_with(&key("mcp__")) {
        return None;
    }
    let mut p = 5;
    loop {
        let start = p;
        while p < u.len() && u[p] != underscore {
            p += 1;
        }
        if p == start {
            return None;
        }
        if u.get(p) == Some(&underscore) && u.get(p + 1) == Some(&underscore) {
            return Some(name.substring(5, Some(p as i64)));
        }
        if u.get(p) != Some(&underscore) {
            return None;
        }
        p += 1;
    }
}

/// Is this doc's TARGET excluded? FAIL-OPEN: an unknown mode filters nothing.
pub fn target_excluded(config: &JsValue, owner: &JsValue, actor: &JsValue) -> bool {
    let (said, listed) = filter_of(config, owner);
    if is_text(&said, "none") {
        return false;
    }
    let item = actor.as_str().cloned().unwrap_or_default();
    let server = server_of(&item);
    let names: HashSet<JsStr> = listed.iter().fold(HashSet::new(), |mut seen, entry| {
        seen.insert(to_js_string(entry));
        seen
    });
    let inside = names.contains(&key("*")) || names.contains(&item) || server.is_some_and(|s| names.contains(&s));
    if is_text(&said, "whitelist") { !inside } else { inside }
}

/// The filter a doc sets on the answer, `null` when it does not wait for one.
pub fn answer_filter_of(config: &JsValue, decl: &JsValue, owner: &JsValue) -> JsValue {
    resolve("response", config, decl, owner)
}

/// What an answer SAYS: every text in it, wherever it sits, lower-cased with backslashes read as
/// slashes; a text that is itself a JSON object or array is read as what it encodes.
fn answer_texts(answer: &JsValue, said: &mut Vec<JsStr>) {
    match answer {
        JsValue::String(t) => match parse(t) {
            Ok(decoded @ (JsValue::Object(_) | JsValue::Array(_))) => answer_texts(&decoded, said),
            _ => said.push(slashed_lower(t)),
        },
        JsValue::Array(items) => items.iter().for_each(|v| answer_texts(v, said)),
        JsValue::Object(o) => o.iter().for_each(|(_, v)| answer_texts(v, said)),
        _ => {}
    }
}

fn slashed_lower(t: &JsStr) -> JsStr {
    JsStr::join(&t.split(&key("\\")), &key("/")).to_lower_case()
}

/// Does the answer satisfy the filter? Every group of `scope` finds one of its words in some text;
/// no word of `exclude` appears in any.
pub fn answer_satisfies(filter: &JsValue, answer: &JsValue) -> bool {
    let mut said = Vec::new();
    answer_texts(answer, &mut said);
    let appears = |w: &JsValue| {
        let needle = slashed_lower(&to_js_string(w));
        said.iter().any(|t| t.includes(&needle))
    };
    let scope = field(filter, "scope").as_array().map(<[JsValue]>::to_vec).unwrap_or_default();
    let grouped = scope.iter().any(|item| item.as_array().is_some());
    let groups: Vec<Vec<JsValue>> = if scope.is_empty() {
        Vec::new()
    } else if grouped {
        scope.iter().map(|item| item.as_array().map_or_else(|| vec![item.clone()], <[JsValue]>::to_vec)).collect()
    } else {
        vec![scope.clone()]
    };
    let excluded = field(filter, "exclude").as_array().is_some_and(|l| l.iter().any(appears));
    !excluded && groups.iter().all(|g| g.iter().any(appears))
}

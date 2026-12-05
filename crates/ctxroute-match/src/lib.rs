//! WHICH file docs a gesture selects (port of `src/sources/file.js`) and what a tool's ANSWER
//! offers the `response` setting (port of `src/response-pure.js`).
//! WARNING: `exclude` is a FOR-ALL over every biting candidate at once (never per candidate: a
//! per-candidate negation is bypassable by how a command is written, the 53 KB leak of
//! 14/08/2026); `scope` is an AND of OR groups. A source answers "which docs", it decides nothing.
#![forbid(unsafe_code)]

mod automaton;
mod keys;
mod response;
mod select;
mod values;

pub use keys::{AXES, KeyDecision, compose_keys, compose_keys_per_axis, inherit_filters, key_decision, trigger_keys};
pub use response::{response_refuses, response_values, unfold};
pub use select::{CompiledRule, RuleSet, compile_rule, matching_docs};
pub use values::{MAX_DEPTH, MAX_SIZE, TextValues, extract_file_paths, key_values, patch_paths, profile_words, text_values};

use ctxroute_jsops::{prop, to_js_string};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_profile::derived_candidates;

/// `norm`: backslashes become slashes, then lower case; null and undefined are empty.
pub fn norm(v: &JsValue) -> JsStr {
    if matches!(v, JsValue::Undefined | JsValue::Null) {
        return JsStr::new();
    }
    let slashed: Vec<u16> = to_js_string(v).units().iter().map(|&u| if u == 92 { 47 } else { u }).collect();
    JsStr::from_units(slashed).to_lower_case()
}

pub(crate) fn norm_text(s: &JsStr) -> JsStr {
    norm(&JsValue::String(s.clone()))
}

/// `scope` as AND groups: a flat list is ONE group; a grouped list wraps lone values.
pub fn scope_groups(scope: &JsValue) -> Option<Vec<Vec<JsValue>>> {
    let list = scope.as_array().filter(|l| !l.is_empty())?;
    if !list.iter().any(|g| matches!(g, JsValue::Array(_))) {
        return Some(vec![list.to_vec()]);
    }
    Some(list.iter().map(|g| g.as_array().map_or_else(|| vec![g.clone()], <[JsValue]>::to_vec)).collect())
}

/// Do the filters refuse: an `exclude` found in the exclude universe, or a `scope` group none of
/// whose values is found?
pub fn filters_refuse(rule: &JsValue, values: &[JsStr], exclude_universe: &[JsStr]) -> bool {
    if let JsValue::Array(excludes) = prop(rule, &"exclude".into())
        && excludes.iter().any(|ex| {
            let n = norm(ex);
            exclude_universe.iter().any(|u| u.includes(&n))
        })
    {
        return true;
    }
    scope_groups(&prop(rule, &"scope".into())).is_some_and(|groups| {
        !groups.iter().all(|g| {
            g.iter().any(|s| {
                let n = norm(s);
                values.iter().any(|v| v.includes(&n))
            })
        })
    })
}

/// Are the filters of `rule` refusing this gesture? `context` = the biting candidates, which
/// join the exclude universe (that is what makes `exclude` reach the triggering context).
pub fn should_skip(rule: &JsValue, context: &[JsStr], input: &JsValue) -> bool {
    skip_with(rule, context.iter().map(norm_text).collect(), input)
}

/// `shouldSkip` with ONE scalar context (the tool name, on the `tool`/`servers` axes): it joins
/// the exclude universe as one normalised value, `undefined` and `null` as the empty text.
pub fn should_skip_tool(rule: &JsValue, tool: &JsValue, input: &JsValue) -> bool {
    skip_with(rule, vec![norm(tool)], input)
}

fn skip_with(rule: &JsValue, context: Vec<JsStr>, input: &JsValue) -> bool {
    let raw = text_values(input, None);
    let rule_keys = prop(rule, &"keys".into());
    let guard = |axis: &str| -> Vec<JsStr> {
        let Some(d) = key_decision(&rule_keys, Some(axis)) else { return raw.chunks.iter().map(norm_text).collect() };
        let own;
        let src = if d.additions.is_empty() {
            &raw
        } else {
            own = text_values(input, Some(&|k: Option<&JsStr>| d.guard(k)));
            &own
        };
        src.chunks.iter().zip(&src.keys).filter(|(_, k)| d.guard(k.as_ref())).map(|(c, _)| norm_text(c)).collect()
    };
    let mut exclude_universe = guard("exclude");
    exclude_universe.extend(context);
    filters_refuse(rule, &guard("scope"), &exclude_universe)
}

/// The command and every candidate derived from it (`explain.js`'s public probe).
pub fn bash_candidates(command: &JsStr) -> Vec<JsStr> {
    std::iter::once(command.clone()).chain(derived_candidates(command)).collect()
}

/// Which of `patterns` (distinct, non-empty) occur in at least one of `texts`: the one-pass
/// automaton `select` uses, exposed for its equivalence test against `includes`.
pub fn patterns_in(patterns: &[JsStr], texts: &[JsStr]) -> Vec<bool> {
    let auto = automaton::Automaton::build(&patterns.iter().map(JsStr::units).collect::<Vec<_>>());
    let mut found = vec![false; patterns.len()];
    for t in texts {
        auto.scan(t.units(), &mut found);
    }
    found
}

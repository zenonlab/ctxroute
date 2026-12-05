//! The FORM of each per-rule operator (scope, exclude, keys, rank), of `response` and of `note`,
//! judged in ONE place for the flat frontmatter and every `rules` entry alike (two copies of one
//! form declaration drift: class 39). Messages are communication, kept byte for byte.

use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};

pub const RULE_KEYS: [&str; 5] = ["pattern", "scope", "exclude", "keys", "rank"];
pub const KEY_AXES: [&str; 3] = ["match", "scope", "exclude"];
pub const KEY_REMOVE: &str = "-";

/// The operators whose form is judged here, in their table order.
pub const OPERATORS: [&str; 4] = ["scope", "exclude", "keys", "rank"];

fn useful(v: &JsValue) -> bool {
    v.as_str().is_some_and(|s| !s.is_blank())
}

fn keys_list_error(v: &JsValue, at: &str) -> Option<String> {
    let Some(list) = v.as_array().filter(|l| !l.is_empty()) else { return Some(format!("`{at}` must be a NON-EMPTY list of key names")) };
    if !list.iter().all(useful) {
        return Some(format!("`{at}`: every entry must be a non-empty string"));
    }
    let remove = JsStr::from(KEY_REMOVE);
    let bare_minus = list.iter().filter_map(JsValue::as_str).any(|k| k.starts_with(&remove) && k.slice(1, None).is_blank());
    bare_minus.then(|| format!("`{at}`: `{KEY_REMOVE}` alone names no key"))
}

/// `keys`: a list (shared by the three axes) or an object per axis.
pub fn keys_form_error(v: &JsValue, at: &str) -> Option<String> {
    let axes = KEY_AXES.join(", ");
    match v {
        JsValue::Array(_) => keys_list_error(v, at),
        JsValue::Object(o) if o.is_empty() => Some(format!("`{at}`: empty object \u{2014} name at least one axis ({axes})")),
        JsValue::Object(o) => {
            if let Some((unknown, _)) = o.iter().find(|(k, _)| !KEY_AXES.iter().any(|a| *k == &JsStr::from(*a))) {
                return Some(format!("`{at}`: unknown axis `{unknown}` (known: {axes})"));
            }
            o.iter().find_map(|(axis, list)| keys_list_error(list, &format!("{at}.{axis}")))
        }
        _ => Some(format!("`{at}` must be a list [a, b] or an object {{{axes}}}")),
    }
}

/// `scope`: flat (one OR group) or grouped (AND of non-empty groups); mixed is refused.
pub fn scope_form_error(v: &JsValue, at: &str) -> Option<String> {
    let Some(list) = v.as_array() else { return Some(format!("`{at}` must be a list [a, b]")) };
    if list.iter().all(useful) {
        return None;
    }
    if list.iter().all(|g| matches!(g, JsValue::Array(_))) {
        let bad = list.iter().filter_map(JsValue::as_array).any(|g| g.is_empty() || !g.iter().all(useful));
        return bad.then(|| format!("`{at}`: each group must be a NON-EMPTY list of non-empty strings"));
    }
    Some(format!(
        "`{at}`: MIXED forms. Choose \u{2014} [\"a\",\"b\"] = a OR b \u{b7} [[\"a\"],[\"b\"]] = a AND b \u{b7} [[\"a\",\"b\"],[\"c\"]] = (a OR b) AND c"
    ))
}

/// The form error of operator `name` on value `v`, named `at`.
pub fn operator_form_error(name: &str, v: &JsValue, at: &str) -> Option<String> {
    match name {
        "scope" => scope_form_error(v, at),
        "exclude" => (!v.as_array().is_some_and(|l| l.iter().all(useful))).then(|| format!("`{at}` must be a list of non-empty strings [a, b]")),
        "keys" => keys_form_error(v, at),
        "rank" => (!matches!(v, JsValue::Number(_))).then(|| format!("`{at}` must be a number")),
        _ => None,
    }
}

/// The form errors of every operator `holder` declares, each named `<prefix><operator>`.
pub fn operator_form_errors(holder: &JsObject, prefix: &str) -> Vec<String> {
    OPERATORS.iter().filter_map(|name| holder.get_ascii(*name).and_then(|v| operator_form_error(name, v, &format!("{prefix}{name}")))).collect()
}

/// `response`: an inline JSON object with a NON-EMPTY `scope` and/or `exclude`, nothing else.
pub fn response_form_error(v: &JsValue) -> Option<String> {
    let JsValue::Object(o) = v else {
        return Some("`response` must be an INLINE JSON object, e.g. response: {\"scope\": [\"posted\"]} \u{2014} `scope` and/or `exclude`".into());
    };
    let unknown: Vec<String> = o.iter().map(|(k, _)| k.to_utf8_lossy()).filter(|k| k != "scope" && k != "exclude").collect();
    if !unknown.is_empty() {
        return Some(format!("`response`: unknown key(s) {} (known: scope, exclude)", unknown.join(", ")));
    }
    if o.is_empty() || o.iter().any(|(_, f)| !f.as_array().is_some_and(|l| !l.is_empty())) {
        return Some("`response` must carry a NON-EMPTY `scope` and/or `exclude` \u{2014} an empty filter only delays the doc to after the answer, a timing nobody chose".into());
    }
    o.iter().find_map(|(k, f)| operator_form_error(&k.to_utf8_lossy(), f, &format!("response.{k}")))
}

/// `note`: a text, or a list of texts; its CONTENT is never judged (it would become config).
pub fn note_errors(data: &JsObject) -> Vec<String> {
    match data.get_ascii("note") {
        None | Some(JsValue::String(_)) => Vec::new(),
        Some(JsValue::Array(l)) if l.iter().all(|x| matches!(x, JsValue::String(_))) => Vec::new(),
        Some(_) => vec!["`note` must be a text, or a list of texts".into()],
    }
}

/// `match`/`tool`: a non-blank string, or a non-empty list of them.
pub fn is_match_decl(v: &JsValue) -> bool {
    match v {
        JsValue::String(s) => !s.is_blank(),
        JsValue::Array(l) => !l.is_empty() && l.iter().all(useful),
        _ => false,
    }
}

/// The per-entry structure of `rules`.
pub fn is_rules_decl(rules: &JsValue) -> Vec<String> {
    let Some(list) = rules.as_array().filter(|l| !l.is_empty()) else {
        return vec!["`rules` must be a non-empty INLINE JSON list. Copy this format: rules: [{\"pattern\":\"foo.js\"},{\"pattern\":\"bar.js\",\"scope\":[\"project\"]}]  (NOT a YAML block `- pattern:`)".into()];
    };
    let mut errs = Vec::new();
    for (i, r) in list.iter().enumerate() {
        let JsValue::Object(entry) = r else {
            errs.push(format!("`rules[{i}]` must be an object {{pattern, scope?, exclude?}}"));
            continue;
        };
        if !entry.get_ascii("pattern").is_some_and(useful) {
            errs.push(format!("`rules[{i}].pattern` missing or empty \u{2014} the rule would NEVER match"));
        }
        errs.extend(operator_form_errors(entry, &format!("rules[{i}].")));
        let known = RULE_KEYS.join(", ");
        errs.extend(entry.iter().filter(|(k, _)| !RULE_KEYS.iter().any(|r| *k == &JsStr::from(*r))).map(|(k, _)| format!("`rules[{i}]`: unknown key `{k}` (known: {known})")));
    }
    errs
}

/// `${v}` of a template literal.
pub fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

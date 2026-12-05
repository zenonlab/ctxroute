//! Rule crossings across the fleet (port of `src/collisions.js`): two rules of different docs
//! whose patterns are equal or one contains the other, with overlapping scopes and no exclude of
//! the parent neutralising the child, sorted into three levels. NEVER a gate: whether a crossing
//! is a duplicate or an intended parent/child is a judgement for an agent.

use ctxroute_jsops::{strict_equals, to_js_string};
use ctxroute_jsvalue::{JsStr, JsValue, object};

/// `(s == null ? '' : String(s))`, backslashes as slashes, lower case.
pub fn norm(s: &JsValue) -> JsStr {
    let text = if matches!(s, JsValue::Undefined | JsValue::Null) { JsStr::new() } else { to_js_string(s) };
    JsStr::join(&text.split(&"\\".into()), &"/".into()).to_lower_case()
}

pub fn is_folder_pattern(p: &JsValue) -> bool {
    norm(p).ends_with(&"/".into())
}

pub fn is_contained(short: &JsValue, long: &JsValue) -> bool {
    let (s, l) = (norm(short), norm(long));
    s != l && l.includes(&s)
}

fn scope_of(r: &JsValue) -> Option<Vec<JsStr>> {
    r.field("scope").as_array().filter(|a| !a.is_empty()).map(|a| a.iter().map(norm).collect())
}

pub fn scopes_overlap(a: &JsValue, b: &JsValue) -> bool {
    match (scope_of(a), scope_of(b)) {
        (Some(sa), Some(sb)) => sa.iter().any(|s| sb.contains(s)),
        _ => true,
    }
}

pub fn exclude_neutralizes(parent: &JsValue, child: &JsValue) -> bool {
    let Some(ex) = parent.field("exclude").as_array() else { return false };
    let cp = norm(child.field("pattern"));
    ex.iter().any(|e| cp.includes(&norm(e)))
}

fn or_null(v: &JsValue) -> JsValue {
    if ctxroute_jsops::truthy(v) { v.clone() } else { JsValue::Null }
}

fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

/// Every crossing, in rule order (`i < j`).
pub fn find_collisions(rules: &[JsValue]) -> Vec<JsValue> {
    let mut out = Vec::new();
    for (i, a) in rules.iter().enumerate() {
        for b in &rules[i + 1..] {
            if strict_equals(a.field("doc"), b.field("doc")) {
                continue;
            }
            let (pa, pb) = (a.field("pattern"), b.field("pattern"));
            let (kind, p1, p2) = if is_contained(pa, pb) {
                ("containment", a, b)
            } else if is_contained(pb, pa) {
                ("containment", b, a)
            } else if norm(pa) == norm(pb) {
                ("same-pattern", a, b)
            } else {
                continue;
            };
            if !scopes_overlap(p1, p2) || (kind == "containment" && exclude_neutralizes(p1, p2)) {
                continue;
            }
            let (x, y) = (text(p1.field("pattern")), text(p2.field("pattern")));
            let (classification, hint) = if kind == "containment" && is_folder_pattern(p1.field("pattern")) {
                ("probable_parent_child", format!("The folder pattern \"{x}\" encompasses \"{y}\". Often legitimate (parent context + child detail injected together)."))
            } else if kind == "containment" {
                ("ambiguous", format!("Pattern \"{x}\" strictly contained in \"{y}\". Duplicate or intentional parent/child?"))
            } else {
                ("potential_duplicate", format!("Two docs with the identical pattern \"{x}\" and overlapping scopes. To be decided by an agent (0-human)."))
            };
            out.push(object(vec![
                ("classification", JsValue::from(classification)),
                ("pattern_a", p1.field("pattern").clone()),
                ("doc_a", p1.field("doc").clone()),
                ("scope_a", or_null(p1.field("scope"))),
                ("pattern_b", p2.field("pattern").clone()),
                ("doc_b", p2.field("doc").clone()),
                ("scope_b", or_null(p2.field("scope"))),
                ("hint", JsValue::from(hint.as_str())),
            ]));
        }
    }
    out
}

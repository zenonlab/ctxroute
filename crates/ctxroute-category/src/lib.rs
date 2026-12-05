//! `category`: the language's ONE word for WHO is acting (port of `src/category-pure.js`).
//! (1) the FACTS a context carries: categories a policy DECLARED plus the identity DERIVED from the
//!   harness payload (`role:main` / `role:subagent` / `type:<agent_type>`), never guessed;
//! (2) what a doc's declaration REQUIRES of them: flat = one OR group, grouped = AND of groups,
//!   `-x` SUBTRACTS (never an OR of negatives), fail-closed on an unmeasured negative.
//! WARNING: `role:`, `type:`, `depth:` and a leading `-` are reserved: a declared category spelled
//! that way is dropped (a policy never forges an identity) and refused in a declaration.
#![forbid(unsafe_code)]

use ctxroute_jsvalue::{JsStr, JsValue};

mod store;
pub use store::{categories_of, with_categories};

const ROLES: [&str; 2] = ["main", "subagent"];
const FORM: &str = "empty or badly typed (a non-empty string, a list of them, or a list of non-empty lists of them \u{2014} never both forms mixed)";

/// Where a harness writes an agent's identity (`harness-profile.IDENTITY.<harness>`).
#[derive(Clone, Debug, Default)]
pub struct Identity {
    pub id_field: Option<JsStr>,
    pub type_field: Option<JsStr>,
    pub sends_agent_id: bool,
}

impl Identity {
    /// A profile entry (`{idField, typeField, sendsAgentId}`) as the category judge reads it: an
    /// object only, `sendsAgentId === true` only.
    pub fn from_value(v: &JsValue) -> Option<Identity> {
        let o = v.as_object()?;
        let text = |k: &str| o.get(&JsStr::from(k)).and_then(JsValue::as_str).cloned();
        Some(Identity { id_field: text("idField"), type_field: text("typeField"), sends_agent_id: o.get(&JsStr::from("sendsAgentId")) == Some(&JsValue::Bool(true)) })
    }
}

/// The categories a context carries and the reserved namespaces that are MEASURED.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub categories: Vec<JsStr>,
    pub measured: Vec<&'static str>,
}

fn non_empty(s: &JsStr) -> bool {
    !s.is_blank()
}

fn non_empty_value(v: &JsValue) -> Option<&JsStr> {
    v.as_str().filter(|s| non_empty(s))
}

/// The reserved namespace of a category name, None for a declared name.
pub fn namespace_of(name: &JsStr) -> Option<&'static str> {
    ["role", "type", "depth"].into_iter().find(|ns| name.starts_with(&JsStr::from(format!("{ns}:"))))
}

/// The groups a declaration stands for, read TOLERANTLY (blank and non-string elements dropped);
/// None when nothing usable is left or the form mixes lists and strings.
pub fn groups_of(raw: &JsValue) -> Option<Vec<Vec<JsStr>>> {
    let clean = |list: &[JsValue]| list.iter().filter_map(non_empty_value).cloned().collect::<Vec<_>>();
    match raw {
        JsValue::String(s) => non_empty(s).then(|| vec![vec![s.clone()]]),
        JsValue::Array(items) => {
            let lists: Vec<&[JsValue]> = items.iter().filter_map(JsValue::as_array).collect();
            if lists.is_empty() {
                let flat = clean(items);
                return (!flat.is_empty()).then(|| vec![flat]);
            }
            if lists.len() != items.len() {
                return None;
            }
            let groups: Vec<Vec<JsStr>> = lists.into_iter().map(clean).collect();
            groups.iter().all(|g| !g.is_empty()).then_some(groups)
        }
        _ => None,
    }
}

/// (negative, name) of a literal.
fn literal(lit: &JsStr) -> (bool, JsStr) {
    if lit.starts_with(&JsStr::from("-")) { (true, lit.slice(1, None)) } else { (false, lit.clone()) }
}

/// Why one literal can never be satisfied, or None.
fn literal_error(lit: &JsStr) -> Option<String> {
    let (_, name) = literal(lit);
    let l = lit.to_utf8_lossy();
    if !non_empty(&name) {
        return Some(format!("\"{l}\": a negative needs a category after \"-\""));
    }
    if name.starts_with(&JsStr::from("-")) {
        return Some(format!("\"{l}\": a negative is written with ONE leading \"-\""));
    }
    match namespace_of(&name) {
        Some("depth") => Some(format!("\"{l}\": no harness names a sub-agent's parent, so no depth fact ever exists")),
        Some("role") if !ROLES.iter().any(|r| name.slice(5, None) == JsStr::from(*r)) => {
            Some(format!("\"{l}\": a role is role:main or role:subagent"))
        }
        Some("type") if !non_empty(&name.slice(5, None)) => Some(format!("\"{l}\": a type needs a name after \"type:\"")),
        _ => None,
    }
}

/// Why an author's declaration is refused (strict: a blank element is a typo), or None.
pub fn declaration_error(raw: &JsValue) -> Option<String> {
    let Some(groups) = groups_of(raw) else { return Some(FORM.into()) };
    if let JsValue::Array(items) = raw {
        let flat = items.iter().flat_map(|v| match v {
            JsValue::Array(inner) => inner.iter().collect::<Vec<_>>(),
            other => vec![other],
        });
        if !flat.into_iter().all(|v| non_empty_value(v).is_some()) {
            return Some(FORM.into());
        }
    }
    groups.iter().flatten().find_map(literal_error)
}

/// The groups a cascade stage offers, None when absent or not satisfiable.
pub fn take_declaration(raw: &JsValue) -> Option<Vec<Vec<JsStr>>> {
    groups_of(raw).filter(|g| g.iter().flatten().all(|lit| literal_error(lit).is_none()))
}

/// Why a declaration cannot hold in a SESSION doc (only identity is known at start), or None.
pub fn start_error(raw: &JsValue) -> Option<String> {
    let groups = groups_of(raw).unwrap_or_default();
    let named = groups.iter().flatten().find(|lit| namespace_of(&literal(lit).1).is_none())?;
    Some(format!(
        "\"{}\": nothing is declared yet when a context starts \u{2014} a session doc can only restrict by identity (role:, type:)",
        named.to_utf8_lossy()
    ))
}

/// The categories a context carries: declared ones (reserved spellings dropped) plus identity.
pub fn context_facts(declared: &[JsValue], payload: &JsValue, identity: Option<&Identity>) -> Facts {
    let mut categories: Vec<JsStr> = declared
        .iter()
        .filter_map(non_empty_value)
        .filter(|c| !c.starts_with(&JsStr::from("-")) && namespace_of(c).is_none())
        .cloned()
        .collect();
    let mut measured = Vec::new();
    fn field(f: &Option<JsStr>) -> Option<&JsStr> {
        f.as_ref().filter(|s| non_empty(s))
    }
    let read = |f: &JsStr| match payload {
        JsValue::Object(o) => o.get(f).and_then(non_empty_value).cloned(),
        _ => None,
    };
    if let Some(id) = identity
        && let Some(id_field) = field(&id.id_field)
    {
        if read(id_field).is_some() {
            categories.push(JsStr::from("role:subagent"));
            measured.push("role");
            if let Some(t) = field(&id.type_field).and_then(read) {
                categories.push(JsStr::concat(&[&JsStr::from("type:"), &t]));
                measured.push("type");
            }
        } else if id.sends_agent_id {
            categories.push(JsStr::from("role:main"));
            measured.extend(["role", "type"]);
        }
    }
    let mut seen = std::collections::HashSet::new();
    categories.retain(|c| seen.insert(c.clone()));
    Facts { categories, measured }
}

/// The facts `admits` reads from a RAW context value, as Node's `new Set(f.categories)` does:
/// a bare list or a string is no context (its `.categories` is undefined), so it carries
/// nothing. A `categories` string is iterated by code point; any other non-list is empty
/// (Node would throw on a non-iterable: own data never builds one, decision D18).
pub fn facts_of(raw: &JsValue) -> Facts {
    let field = |k: &str| raw.field(k).clone();
    let names = |v: JsValue| -> Vec<JsStr> {
        match v {
            JsValue::Array(a) => a.into_iter().filter_map(|x| if let JsValue::String(s) = x { Some(s) } else { None }).collect(),
            JsValue::String(s) => s.to_utf8_lossy().chars().map(|c| JsStr::from(c.to_string())).collect(),
            _ => Vec::new(),
        }
    };
    let measured = names(field("measured")).iter().filter_map(|m| ["role", "type", "depth"].into_iter().find(|ns| *m == JsStr::from(*ns))).collect();
    Facts { categories: names(field("categories")), measured }
}

/// Does a context satisfy a declaration's groups? Total: no facts = fail-closed.
pub fn admits(groups: &[Vec<JsStr>], facts: Option<&Facts>) -> bool {
    let empty = Facts::default();
    let f = facts.unwrap_or(&empty);
    let carried = |n: &JsStr| f.categories.contains(n);
    let known = |n: &JsStr| namespace_of(n).is_none_or(|ns| f.measured.contains(&ns));
    groups.iter().all(|group| {
        let lits: Vec<(bool, JsStr)> = group.iter().map(literal).collect();
        let positives: Vec<&JsStr> = lits.iter().filter(|(neg, _)| !neg).map(|(_, n)| n).collect();
        let positive_met = positives.is_empty() || positives.iter().any(|n| carried(n));
        positive_met && lits.iter().filter(|(neg, _)| *neg).all(|(_, n)| known(n) && !carried(n))
    })
}

/// Does a declaration name an IDENTITY fact (its exclusions are silent, never a badge)?
pub fn names_identity(groups: &[Vec<JsStr>]) -> bool {
    groups.iter().flatten().any(|lit| namespace_of(&literal(lit).1).is_some())
}

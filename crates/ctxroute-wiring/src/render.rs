//! Declarations to a harness document (ports of `render`, `blocksOf`, `place`, `serialize` and
//! the TOML writer of `src/wiring-dialect.js`). A declaration carrying a field the harness has
//! no key for, or a matcher the harness cannot write, is REFUSED: dropping it would run a wiring
//! that differs from what was declared, with no error and no log.

use ctxroute_jsops::same_value_zero;
use ctxroute_jsvalue::{Indent, JsObject, JsStr, JsValue, stringify};

use crate::dialect::{DECLARATION_FIELDS, EVENT_PLACEHOLDER, is};
use crate::js::{dialect_fail, field_at, has_own, text};
use ctxroute_jsvalue::{object};
use ctxroute_jsvalue::quote;

fn entry_of(x: &JsValue, d: &JsValue) -> Result<JsValue, String> {
    let layout = d.field("layout");
    let events = d.field("events");
    let mut e = JsObject::new();
    if let Some(k) = layout.field("eventKey").as_str() {
        e.insert(k.clone(), field_at(events, x.field("event")).clone());
    }
    let matcher = x.field("matcher");
    if is(layout.field("matcherIn"), "entry") && !matches!(matcher, JsValue::Null) {
        e.insert(ctxroute_jsops::to_js_string(layout.field("matcherKey")), matcher.clone());
    }
    for f in DECLARATION_FIELDS {
        let v = x.field(f);
        if matches!(v, JsValue::Undefined) {
            continue;
        }
        let Some(k) = layout.field("fields").field(f).as_str() else {
            return dialect_fail(format!(
                "a declaration carries `{f}` and {} names no key for it \u{2014} writing the document anyway would DROP it: the harness would run a wiring that differs from what was declared, with no error and no log. Declare `harness.layout.fields.{f}`, or stop generating that field for this harness",
                quote(d.field("name"))
            ));
        };
        e.insert(k.clone(), v.clone());
    }
    Ok(JsValue::Object(e))
}

fn blocks_of(group: &[&JsValue], d: &JsValue) -> Result<Vec<JsValue>, String> {
    let layout = d.field("layout");
    let mut by_matcher: Vec<(JsValue, Vec<&JsValue>)> = Vec::new();
    for x in group {
        let k = match x.field("matcher") {
            JsValue::Null => JsValue::from(""),
            m => m.clone(),
        };
        match by_matcher.iter_mut().find(|(m, _)| same_value_zero(m, &k)) {
            Some((_, list)) => list.push(x),
            None => by_matcher.push((k, vec![x])),
        }
    }
    let mut out = Vec::new();
    for (m, list) in by_matcher {
        let mut block = JsObject::new();
        if !is(&m, "") {
            block.insert(ctxroute_jsops::to_js_string(layout.field("matcherKey")), m);
        }
        let entries = list.iter().map(|x| entry_of(x, d)).collect::<Result<Vec<_>, _>>()?;
        block.insert(ctxroute_jsops::to_js_string(layout.field("entriesKey")), JsValue::Array(entries));
        out.push(JsValue::Object(block));
    }
    Ok(out)
}

fn place(node: &mut JsObject, path: &[JsStr], value: JsValue) {
    let Some((first, rest)) = path.split_first() else { return };
    if rest.is_empty() {
        node.insert(first.clone(), value);
        return;
    }
    // Each branch places its list at a distinct full path of one length: no prefix conflict, so
    // an intermediate node is always an object this function created.
    let mut child = match node.get(first) {
        Some(JsValue::Object(o)) => o.clone(),
        _ => JsObject::new(),
    };
    place(&mut child, rest, value);
    node.insert(first.clone(), JsValue::Object(child));
}

fn sort_events(list: &mut [JsValue]) {
    list.sort_by(|a, b| match (a, b) {
        (JsValue::Undefined, JsValue::Undefined) => std::cmp::Ordering::Equal,
        (JsValue::Undefined, _) => std::cmp::Ordering::Greater,
        (_, JsValue::Undefined) => std::cmp::Ordering::Less,
        _ => ctxroute_jsops::to_js_string(a).units().cmp(ctxroute_jsops::to_js_string(b).units()),
    });
}

/// `{ document, skipped, skippedEvents }`.
pub fn render(declarations: &JsValue, d: &JsValue) -> Result<JsValue, String> {
    let list = match declarations.as_array() {
        Some(l) if !l.is_empty() => l,
        _ => return dialect_fail("nothing to render \u{2014} an empty declaration set produces an empty document, and an empty document agrees with a harness where the framework was never wired"),
    };
    if !crate::js::is_objectish(d) || !ctxroute_jsops::truthy(d.field("layout")) {
        return dialect_fail("render was given no validated dialect");
    }
    let layout = d.field("layout");
    let events = d.field("events");
    let (kept, skipped): (Vec<&JsValue>, Vec<&JsValue>) = list.iter().partition(|x| has_own(events, x.field("event")));
    let mut skipped_events: Vec<JsValue> = Vec::new();
    for x in &skipped {
        let ev = x.field("event");
        if !skipped_events.iter().any(|e| same_value_zero(e, ev)) {
            skipped_events.push(ev.clone());
        }
    }
    sort_events(&mut skipped_events);
    if kept.is_empty() {
        let names: Vec<String> = skipped_events.iter().map(text).collect();
        return dialect_fail(format!(
            "{} declares none of the events this manifest's consumers use ({}) \u{2014} every path would be skipped and the document would be empty, which is indistinguishable from an unwired machine",
            quote(d.field("name")),
            names.join(", ")
        ));
    }
    if is(layout.field("matcherIn"), "none") {
        let matched = kept.iter().filter(|x| !matches!(x.field("matcher"), JsValue::Null)).count();
        if matched > 0 {
            return dialect_fail(format!(
                "{matched} declaration(s) carry a matcher and {} declares `matcherIn: \"none\"` \u{2014} dropping it would widen the hook from a named tool to EVERY tool call, silently. Declare where this harness writes a matcher, or stop declaring one in the manifest",
                quote(d.field("name"))
            ));
        }
    }
    let per_event = matches!(layout.field("perEvent"), JsValue::Bool(true));
    let mut branches: Vec<(JsValue, Vec<&JsValue>)> = Vec::new();
    for x in kept {
        let branch = if per_event { field_at(events, x.field("event")).clone() } else { JsValue::Null };
        match branches.iter_mut().find(|(b, _)| same_value_zero(b, &branch)) {
            Some((_, group)) => group.push(x),
            None => branches.push((branch, vec![x])),
        }
    }
    let container = layout.field("container").items();
    let mut document = JsObject::new();
    for (branch, group) in branches {
        let value = if is(layout.field("grouping"), "flat") { group.iter().map(|x| entry_of(x, d)).collect::<Result<Vec<_>, _>>()? } else { blocks_of(&group, d)? };
        let path: Vec<JsStr> = container.iter().map(|seg| ctxroute_jsops::to_js_string(if is(seg, EVENT_PLACEHOLDER) { &branch } else { seg })).collect();
        place(&mut document, &path, JsValue::Array(value));
    }
    Ok(object(vec![
        ("document", JsValue::Object(document)),
        ("skipped", JsValue::Array(skipped.into_iter().cloned().collect())),
        ("skippedEvents", JsValue::Array(skipped_events)),
    ]))
}

/// The document in the harness's syntax.
pub fn serialize(document: &JsValue, format: &JsValue) -> Result<String, String> {
    if is(format, "json") {
        return Ok(format!("{}\n", stringify(document, Indent::Spaces(2)).unwrap_or_default()));
    }
    if is(format, "toml") {
        return crate::toml::toml(document);
    }
    dialect_fail(format!(
        "no writer for format {} \u{2014} the format was accepted and nothing can write it, which is an accepted-and-inert capability, the shape of defect this framework refuses",
        quote(format)
    ))
}

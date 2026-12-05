//! The harness dialect (ports of `dialect`, `layoutOf`, `spliceObstacle` in
//! `src/wiring-dialect.js`): WHAT varies between harnesses (format, event names, document
//! layout, write mode) is DECLARED in the manifest and validated here; no harness name appears
//! in this logic. Every refusal is named: a guessed shape is a document the harness reads as
//! nothing, with no error and no log.

use std::collections::HashMap;

use ctxroute_jsvalue::{JsStr, JsValue};

use crate::js::{dialect_fail, is_objectish, is_plain, keys, non_empty};
use ctxroute_jsvalue::{object};
use ctxroute_jsvalue::quote;

pub const EVENT_PLACEHOLDER: &str = "{event}";
pub const DECLARATION_FIELDS: [&str; 5] = ["type", "command", "url", "timeout", "statusMessage"];
pub const KNOWN_FORMATS: [&str; 2] = ["json", "toml"];
pub const KNOWN_WRITE_MODES: [&str; 2] = ["splice", "fragment"];
pub const KNOWN_GROUPINGS: [&str; 2] = ["blocks", "flat"];
pub const KNOWN_MATCHER_PLACES: [&str; 3] = ["block", "entry", "none"];

pub fn is(v: &JsValue, word: &str) -> bool {
    v.as_str().is_some_and(|t| *t == JsStr::from(word))
}

fn one_of(v: &JsValue, list: &[&str]) -> bool {
    list.iter().any(|w| is(v, w))
}

/// The validated dialect `{ name, format, write, events, layout }`.
pub fn dialect(manifest: &JsValue) -> Result<JsValue, String> {
    if !is_objectish(manifest) {
        return dialect_fail("unreadable manifest");
    }
    let h = manifest.field("harness");
    if !is_plain(h) {
        return dialect_fail("`harness` is missing \u{2014} a manifest declares WHICH harness it wires (format, events, layout, write mode). There is no default: assuming one product's shape for another writes a document that harness reads as nothing at all, with no error and no log");
    }
    let name = h.field("name");
    if non_empty(name).is_none() {
        return dialect_fail("`harness.name` is a non-empty string \u{2014} every refusal below quotes it, and a refusal that cannot name the harness sends the reader to the wrong file");
    }
    let format = h.field("format");
    if !one_of(format, &KNOWN_FORMATS) {
        return dialect_fail(format!(
            "`harness.format` must be one of {}, got {} \u{2014} an unknown format is REFUSED, never written in the one we happen to know: a harness handed a document in the wrong syntax runs NOTHING and says nothing. Adding a format is adding a CODEC (one entry in `knownFormats` and its writer), never a branch per product",
            KNOWN_FORMATS.join(" | "),
            quote(format)
        ));
    }
    let write = h.field("write");
    if !is_plain(write) {
        return dialect_fail(format!(
            "`harness.write` is an object declaring at least `mode` ({}) \u{2014} whether this tool may edit the operator's only copy of their configuration is not a thing to leave unsaid",
            KNOWN_WRITE_MODES.join(" | ")
        ));
    }
    let mode = write.field("mode");
    if !one_of(mode, &KNOWN_WRITE_MODES) {
        return dialect_fail(format!("`harness.write.mode` must be one of {}, got {}", KNOWN_WRITE_MODES.join(" | "), quote(mode)));
    }
    if is(mode, "fragment") && non_empty(write.field("reason")).is_none() {
        return dialect_fail("`harness.write.reason` is a non-empty string when the mode is `fragment` \u{2014} the ABSENCE of the write mode is a declared fact with a cause, never an omission somebody will later mistake for one");
    }
    let events = h.field("events");
    if !is_plain(events) {
        return dialect_fail("`harness.events` maps this framework's event names to the harness's own \u{2014} a harness that names its events differently, or lacks one entirely, is a DIALECT fact and it is declared here");
    }
    let names = keys(events);
    if names.is_empty() {
        return dialect_fail("`harness.events` is empty \u{2014} every consumer would be skipped and the generated wiring would be EMPTY, which is indistinguishable from a harness where the framework was never wired");
    }
    let mut spoken_names: HashMap<JsStr, JsStr> = HashMap::new();
    for canonical in names {
        let spoken = events.field(&canonical.to_utf8_lossy()).clone();
        let Some(spoken) = non_empty(&spoken).cloned() else {
            return dialect_fail(format!("`harness.events.{}` is a non-empty string", canonical.to_utf8_lossy()));
        };
        if let Some(first) = spoken_names.get(&spoken) {
            let q = |t: &JsStr| quote(&JsValue::String(t.clone()));
            return dialect_fail(format!(
                "`harness.events` speaks both {} and {} as {} \u{2014} two distinct moments of an agent's life would silently share one branch of the document. Declare the one this harness really has, and let the other be skipped and named",
                q(first),
                q(&canonical),
                q(&spoken)
            ));
        }
        spoken_names.insert(spoken, canonical);
    }
    let layout = layout_of(h, name)?;
    Ok(object(vec![("name", name.clone()), ("format", format.clone()), ("write", write.clone()), ("events", events.clone()), ("layout", layout)]))
}

fn key(l: &JsValue, name: &str, required: bool) -> Result<JsValue, String> {
    match l.field(name) {
        JsValue::Undefined if required => dialect_fail(format!("`harness.layout.{name}` is required for this layout")),
        JsValue::Undefined => Ok(JsValue::Undefined),
        v if non_empty(v).is_some() => Ok(v.clone()),
        _ => dialect_fail(format!("`harness.layout.{name}` is a non-empty string")),
    }
}

fn layout_of(h: &JsValue, name: &JsValue) -> Result<JsValue, String> {
    let l = h.field("layout");
    if !is_plain(l) {
        return dialect_fail(format!("`harness.layout` is missing for {} \u{2014} the shape of a wiring document is the whole of what differs between harnesses, and it is not guessed", quote(name)));
    }
    let container = l.field("container");
    let segments = match container.as_array() {
        Some(list) if !list.is_empty() && list.iter().all(|s| non_empty(s).is_some()) => list,
        _ => return dialect_fail("`harness.layout.container` is a non-empty list of non-empty strings \u{2014} the path in the document where our declarations live"),
    };
    let placeholders = segments.iter().filter(|s| is(s, EVENT_PLACEHOLDER)).count();
    if placeholders > 1 {
        return dialect_fail(format!("`harness.layout.container` carries {placeholders} `{EVENT_PLACEHOLDER}` segments \u{2014} a declaration belongs to exactly one event, so exactly one segment may branch on it"));
    }
    let per_event = placeholders == 1;
    let grouping = l.field("grouping");
    if !one_of(grouping, &KNOWN_GROUPINGS) {
        return dialect_fail(format!(
            "`harness.layout.grouping` must be one of {}, got {} \u{2014} `blocks` nests entries under a matcher-carrying block, `flat` writes one object per declaration",
            KNOWN_GROUPINGS.join(" | "),
            quote(grouping)
        ));
    }
    let matcher_in = match l.field("matcherIn") {
        JsValue::Undefined => JsValue::from("none"),
        v => v.clone(),
    };
    if !one_of(&matcher_in, &KNOWN_MATCHER_PLACES) {
        return dialect_fail(format!("`harness.layout.matcherIn` must be one of {}, got {}", KNOWN_MATCHER_PLACES.join(" | "), quote(l.field("matcherIn"))));
    }
    if is(grouping, "blocks") && !is(&matcher_in, "block") {
        return dialect_fail(format!(
            "`harness.layout.grouping: \"blocks\"` requires `matcherIn: \"block\"` (got {}) \u{2014} the block level exists to carry the matcher; one that carries nothing is an empty nesting nobody can read back",
            quote(&matcher_in)
        ));
    }
    if is(grouping, "flat") && is(&matcher_in, "block") {
        return dialect_fail("`harness.layout.grouping: \"flat\"` has no block to write a matcher into \u{2014} declare `matcherIn: \"entry\"`, or `\"none\"` if this harness has no matchers at all");
    }
    let entries_key = key(l, "entriesKey", is(grouping, "blocks"))?;
    let matcher_key = key(l, "matcherKey", !is(&matcher_in, "none"))?;
    let event_key = key(l, "eventKey", !per_event)?;
    if per_event && !matches!(event_key, JsValue::Undefined) {
        return dialect_fail(format!("`harness.layout.eventKey` may not be declared when `container` already branches on `{EVENT_PLACEHOLDER}` \u{2014} that would write one fact in two places"));
    }
    let fields = l.field("fields");
    if !is_plain(fields) {
        return dialect_fail("`harness.layout.fields` maps this framework's declaration fields to the harness's own key names");
    }
    for f in keys(fields) {
        let f_text = f.to_utf8_lossy();
        if !DECLARATION_FIELDS.contains(&f_text.as_str()) {
            return dialect_fail(format!(
                "`harness.layout.fields.{f_text}` names no field this framework generates ({}) \u{2014} an unknown mapping is a typo that would silently never apply",
                DECLARATION_FIELDS.join(", ")
            ));
        }
        if non_empty(fields.field(&f_text)).is_none() {
            return dialect_fail(format!("`harness.layout.fields.{f_text}` is a non-empty string"));
        }
    }
    Ok(object(vec![
        ("container", container.clone()),
        ("perEvent", JsValue::Bool(per_event)),
        ("grouping", grouping.clone()),
        ("matcherIn", matcher_in),
        ("entriesKey", entries_key),
        ("matcherKey", matcher_key),
        ("eventKey", event_key),
        ("fields", fields.clone()),
    ]))
}

/// Why this dialect cannot be spliced in place, or `None` when it can.
pub fn splice_obstacle(d: &JsValue) -> Option<String> {
    let layout = d.field("layout");
    let format = d.field("format");
    if !is(format, "json") {
        return Some(format!(
            "its wiring is `{}`, and an in-place edit re-reads the file and compares it BYTE FOR BYTE with what was intended \u{2014} a comparison only a format we can rewrite losslessly supports. Rewriting a commented document through a parser destroys the operator's comments, which are theirs and not ours",
            crate::js::text(format)
        ));
    }
    let grouping = layout.field("grouping");
    if !is(grouping, "blocks") {
        return Some(format!("its declarations are `{}`, and the splice replaces entries inside matcher-carrying blocks", crate::js::text(grouping)));
    }
    let container = layout.field("container").items();
    if !matches!(layout.field("perEvent"), JsValue::Bool(true)) || container.len() != 2 || !is(&container[1], EVENT_PLACEHOLDER) {
        let path: Vec<String> = container.iter().map(crate::js::text).collect();
        return Some(format!("its container is `{}`, and the splice walks a container that branches on the event at its second segment", path.join(".")));
    }
    None
}

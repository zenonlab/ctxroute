//! The splice (ports of `byBlock`, `splice`, `ownedBy`): replace OUR declarations inside a wiring
//! file we do not own, leaving every other entry where it was. An owned entry is known by
//! `node <root>/`, by `<program> ` when the binary form is wired, or by its frame coordinates;
//! new entries land where the removed ones stood, a
//! foreign entry that merely MENTIONS the root is reported as a suspect, never touched.
//! WARNING: JS edits blocks by reference; here a block is addressed by (event, original index),
//! so an emptied block that receives entries again is re-appended exactly as Node re-appends it.

use std::collections::HashMap;

use ctxroute_jsvalue::{Indent, JsObject, JsStr, JsValue, stringify};

use crate::coords::{frame_coordinates, mentions_segment};
use crate::js::{manifest_fail, n, non_empty, s};
use crate::plan::token_of;
use ctxroute_jsvalue::{object};

/// Declarations grouped by `event \0 matcher`, in first-seen order.
pub fn by_block(declarations: &[JsValue]) -> Vec<(String, Vec<JsValue>)> {
    let mut groups: Vec<(String, Vec<JsValue>)> = Vec::new();
    for d in declarations {
        let matcher = d.field("matcher");
        let m = if matches!(matcher, JsValue::Null) { String::new() } else { crate::js::text(matcher) };
        let key = format!("{}\u{0}{m}", crate::js::text(d.field("event")));
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, list)) => list.push(d.clone()),
            None => groups.push((key, vec![d.clone()])),
        }
    }
    groups
}

/// Ours: `node <root>/...` (the Node form), `<program> ...` (the binary form, when a program
/// is given), or anything carrying frame coordinates in a URL.
/// WARNING: BOTH command forms are owned at once (expand/contract): a settings.json written by
/// Node holds the Node form, and ONE `--write` of the binary must REPLACE those declarations by
/// the binary ones. Owning only the new form would leave every Node declaration running beside
/// its replacement, which is the split brain the manifest exists to remove. A binary installed
/// at another path earlier is NOT owned here: its entries mention the framework's name and are
/// refused as suspects, loudly, never kept in silence.
fn owned_by(entry: &JsValue, root: &JsStr, program: Option<&str>) -> bool {
    let prefix = JsStr::from(format!("node {}/", root.to_utf8_lossy()));
    let command = entry.field("command").as_str();
    let ours = |p: &JsStr| command.is_some_and(|c| c.starts_with(p));
    ours(&prefix)
        || program.is_some_and(|p| ours(&JsStr::from(format!("{p} "))))
        || (entry.field("url").as_str().is_some() && frame_coordinates(entry).is_some())
}

struct Shape {
    root_key: JsStr,
    entries: JsStr,
    matcher: JsStr,
}

fn shape_of(shape: &JsValue) -> Result<Shape, String> {
    let pick = |k: &str, default: &str| -> Result<JsStr, String> {
        match shape.field(k) {
            JsValue::Undefined => Ok(default.into()),
            v => non_empty(v).cloned().map_or_else(
                || manifest_fail(format!("the splice was given no `{k}` \u{2014} it decides which entries of a file we do not own are DELETED, and a wrong name there empties the wrong branch")),
                Ok,
            ),
        }
    };
    Ok(Shape { root_key: pick("rootKey", "hooks")?, entries: pick("entriesKey", "hooks")?, matcher: pick("matcherKey", "matcher")? })
}

fn entries_of<'a>(block: &'a JsValue, key: &JsStr) -> Option<&'a Vec<JsValue>> {
    match block {
        JsValue::Object(o) => match o.get(key) {
            Some(JsValue::Array(a)) => Some(a),
            _ => None,
        },
        _ => None,
    }
}

fn set_entries(block: &mut JsValue, key: &JsStr, list: Vec<JsValue>) {
    if let JsValue::Object(o) = block {
        o.insert(key.clone(), JsValue::Array(list));
    }
}

/// `{ settings, removed, written, suspects }` (the Node port: owns the Node form only).
pub fn splice(settings: &JsValue, declarations: &JsValue, root: &JsValue, shape: &JsValue) -> Result<JsValue, String> {
    splice_owning(settings, declarations, root, None, shape)
}

/// `splice`, also owning the commands that start with `program ` (the binary form).
pub fn splice_owning(settings: &JsValue, declarations: &JsValue, root: &JsValue, program: Option<&str>, shape: &JsValue) -> Result<JsValue, String> {
    let sh = shape_of(shape)?;
    let JsValue::Object(top) = settings else { return manifest_fail("the target settings is not a JSON object") };
    let Some(root) = non_empty(root).cloned() else { return manifest_fail("no framework root supplied to the splice") };
    let decls = match declarations.as_array() {
        Some(list) if !list.is_empty() => list,
        _ => return manifest_fail("nothing to splice \u{2014} an empty declaration set would unwire the framework instead of updating it"),
    };
    let Some(JsValue::Object(hooks)) = top.get(&sh.root_key) else {
        return manifest_fail(format!(
            "the target declares no `{}` section \u{2014} this is probably not the wiring file you think it is, and a wiring is never created out of nothing here",
            sh.root_key.to_utf8_lossy()
        ));
    };
    let token = token_of(&root);
    let mut suspects = Vec::new();
    let mut removed = 0usize;
    // Live events in order: (event, [(original index, block)]); emptied blocks kept aside by id.
    let mut events: Vec<(JsStr, Vec<(usize, JsValue)>)> = Vec::new();
    let mut emptied: HashMap<(JsStr, usize), JsValue> = HashMap::new();
    let mut targets: HashMap<String, (JsStr, usize, usize)> = HashMap::new();
    for (event, value) in hooks.iter() {
        let blocks: Vec<JsValue> = value.as_array().map(<[JsValue]>::to_vec).unwrap_or_default();
        let mut live = Vec::new();
        for (index, mut block) in blocks.into_iter().enumerate() {
            if let Some(entries) = entries_of(&block, &sh.entries).cloned() {
                let mut kept = Vec::new();
                for entry in entries {
                    if owned_by(&entry, &root, program) {
                        removed += 1;
                        let m = block.as_object().and_then(|o| o.get(&sh.matcher)).and_then(JsValue::as_str).map(JsStr::to_utf8_lossy).unwrap_or_default();
                        targets.entry(format!("{}\u{0}{m}", event.to_utf8_lossy())).or_insert((event.clone(), index, kept.len()));
                        continue;
                    }
                    let text = JsStr::from(stringify(&entry, Indent::None).unwrap_or_default());
                    if mentions_segment(&text, &root) || mentions_segment(&text, &token) {
                        suspects.push(entry.clone());
                    }
                    kept.push(entry);
                }
                let empty = kept.is_empty();
                set_entries(&mut block, &sh.entries, kept);
                if empty {
                    emptied.insert((event.clone(), index), block);
                    continue;
                }
            }
            live.push((index, block));
        }
        if !live.is_empty() {
            events.push((event.clone(), live));
        }
    }
    for (key, group) in by_block(&decls.to_vec()) {
        let (event, matcher) = key.split_once('\u{0}').map(|(e, m)| (JsStr::from(e), m.to_string())).unwrap_or_default();
        let entries: Vec<JsValue> = group.iter().map(entry_of).collect();
        if let Some((ev, index, at)) = targets.get(&key).cloned() {
            let slot = events.iter_mut().find(|(e, _)| *e == ev).and_then(|(_, list)| list.iter_mut().find(|(i, _)| *i == index));
            if let Some((_, block)) = slot {
                insert_at(block, &sh.entries, at, entries);
                continue;
            }
            let mut block = emptied.remove(&(ev.clone(), index)).unwrap_or_else(|| object(vec![]));
            insert_at(&mut block, &sh.entries, at, entries);
            push_block(&mut events, &event, (index, block));
            continue;
        }
        let mut block = JsObject::new();
        if !matcher.is_empty() {
            block.insert(sh.matcher.clone(), s(&matcher));
        }
        block.insert(sh.entries.clone(), JsValue::Array(entries));
        push_block(&mut events, &event, (usize::MAX, JsValue::Object(block)));
    }
    let mut new_hooks = JsObject::new();
    for (event, list) in events {
        new_hooks.insert(event, JsValue::Array(list.into_iter().map(|(_, b)| b).collect()));
    }
    let mut next = top.clone();
    next.insert(sh.root_key.clone(), JsValue::Object(new_hooks));
    Ok(object(vec![("settings", JsValue::Object(next)), ("removed", n(removed as f64)), ("written", n(decls.len() as f64)), ("suspects", JsValue::Array(suspects))]))
}

fn insert_at(block: &mut JsValue, key: &JsStr, at: usize, entries: Vec<JsValue>) {
    let mut list = entries_of(block, key).cloned().unwrap_or_default();
    let at = at.min(list.len());
    list.splice(at..at, entries);
    set_entries(block, key, list);
}

fn push_block(events: &mut Vec<(JsStr, Vec<(usize, JsValue)>)>, event: &JsStr, block: (usize, JsValue)) {
    match events.iter_mut().find(|(e, _)| e == event) {
        Some((_, list)) => list.push(block),
        None => events.push((event.clone(), vec![block])),
    }
}

/// `{ type, command?, url?, timeout, statusMessage? }` in that order.
fn entry_of(d: &JsValue) -> JsValue {
    let mut e = vec![("type", d.field("type").clone())];
    for k in ["command", "url"] {
        if !matches!(d.field(k), JsValue::Undefined) {
            e.push((k, d.field(k).clone()));
        }
    }
    e.push(("timeout", d.field("timeout").clone()));
    if !matches!(d.field("statusMessage"), JsValue::Undefined) {
        e.push(("statusMessage", d.field("statusMessage").clone()));
    }
    object(e)
}

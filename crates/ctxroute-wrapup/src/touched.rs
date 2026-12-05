//! The files a session wrote and the judges that cover it (ports of `touchedOf`, `withTouched`,
//! `judgesFor`, `judgeInput`). A judge is selected by the SKILL matcher on the cwd AND on every
//! written file (matched as an edit of it, through the path key the shell names), so a session
//! started elsewhere still meets the judge of the project it wrote in. No path key = `touched`
//! unknown (`null`), never an empty list.

use std::collections::{HashMap, HashSet};

use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_sources::skill::{matching_skills, skill_name_from_doc};

use crate::js::{is_plain, is_true, js, n, plain_or_empty, spread_with};
use crate::observe::observation_of;
use crate::settings::JUDGE_CONTRACT_VERSION;
use ctxroute_jsvalue::{object};

pub const MAX_TOUCHED: usize = 1000;

fn files_of(raw: &JsValue) -> Option<Vec<JsStr>> {
    if !is_plain(raw) {
        return None;
    }
    let list = raw.field("files").as_array()?;
    Some(list.iter().filter_map(|f| f.as_str().filter(|t| !t.is_empty()).cloned()).collect())
}

fn touched_value(files: &[JsStr], complete: bool) -> JsValue {
    object(vec![("files", JsValue::Array(files.iter().cloned().map(js).collect())), ("complete", JsValue::Bool(complete))])
}

/// `{ files, complete }` (only an explicit `complete: true` is complete), or `null`.
pub fn touched_of(raw: &JsValue) -> JsValue {
    match files_of(raw) {
        Some(files) => touched_value(&files, is_true(raw.field("complete"))),
        None => JsValue::Null,
    }
}

/// The state with the newly written paths added, or `null` when nothing changed (no disk write).
/// Past `MAX_TOUCHED` files the list stops and says `complete: false`, once.
pub fn with_touched(state: &JsValue, written: &JsValue) -> JsValue {
    let base = plain_or_empty(state);
    let st = JsValue::Object(base.clone());
    let known = files_of(&st);
    let mut complete = known.is_none() || is_true(st.field("complete"));
    let mut files = known.unwrap_or_default();
    let mut seen: HashSet<JsStr> = files.iter().cloned().collect();
    let mut changed = false;
    for p in written.items() {
        let Some(p) = p.as_str().filter(|t| !t.is_empty() && !seen.contains(*t)) else { continue };
        if files.len() >= MAX_TOUCHED {
            changed = changed || complete;
            complete = false;
            continue;
        }
        seen.insert(p.clone());
        files.push(p.clone());
        changed = true;
    }
    if !changed {
        return JsValue::Null;
    }
    spread_with(&base, vec![("files", JsValue::Array(files.into_iter().map(js).collect())), ("complete", JsValue::Bool(complete))])
}

fn hits(config: &JsValue, event: &JsValue, cwd: &JsValue, input: JsObject) -> HashSet<JsStr> {
    let payload = object(vec![("toolName", event.clone()), ("toolInput", JsValue::Object(input)), ("cwd", cwd.clone())]);
    matching_skills(config, &payload).into_iter().map(|doc| skill_name_from_doc(&js(doc))).collect()
}

/// `[{ name, command, touched }]` in the judges' own order: each judge whose perimeter holds the
/// cwd or at least one written file, with the written files of ITS perimeter.
pub fn judges_for(judges: &JsValue, cwd: &JsValue, event: &JsValue, touched: &JsValue, path_key: &JsValue) -> JsValue {
    let key = path_key.as_str().filter(|k| !k.is_empty());
    let t = key.and_then(|_| files_of(touched).map(|files| (files, is_true(touched.field("complete")))));
    let config = object(vec![("skills", judges.clone())]);
    let by_cwd = hits(&config, event, cwd, JsObject::new());
    let mut files_by: HashMap<JsStr, Vec<JsStr>> = HashMap::new();
    if let (Some((files, _)), Some(key)) = (&t, key) {
        for file in files {
            let mut input = JsObject::new();
            input.insert(key.clone(), js(file.clone()));
            for name in hits(&config, event, cwd, input) {
                files_by.entry(name).or_default().push(file.clone());
            }
        }
    }
    let mut out = Vec::new();
    for (name, judge) in judges.as_object().map(|o| o.iter().collect::<Vec<_>>()).unwrap_or_default() {
        let files = files_by.remove(name).unwrap_or_default();
        if !by_cwd.contains(name) && files.is_empty() {
            continue;
        }
        let touched = t.as_ref().map_or(JsValue::Null, |(_, complete)| touched_value(&files, *complete));
        out.push(object(vec![("name", js(name.clone())), ("command", judge.field("command").clone()), ("touched", touched)]));
    }
    JsValue::Array(out)
}

/// What a judge reads on stdin (contract v2).
pub fn judge_input(facts: &JsValue) -> JsValue {
    object(vec![
        ("version", n(JUDGE_CONTRACT_VERSION)),
        ("sessionId", facts.field("sessionId").clone()),
        ("cwd", facts.field("cwd").clone()),
        ("context", observation_of(facts.field("observation"))),
        ("atPercent", facts.field("atPercent").clone()),
        ("nudges", facts.field("nudges").clone()),
        ("touched", touched_of(facts.field("touched"))),
    ])
}

//! The CLOSED registry of journals (port of `src/log-journals-pure.js`): one entry = one file and
//! its vocabulary, each event with its severity. A journal or an event is added HERE, or the
//! writer refuses it. Built per call, never at load (a table computed at import runs under no
//! test).

use ctxroute_jsvalue::{JsStr, JsValue, object};

use crate::lifecycle::EVENTS;
use crate::settings::{KEPT_FILES_BOUNDS, MAX_BYTES_BOUNDS};

pub fn journals() -> JsValue {
    let mut daemon: Vec<(&str, JsValue)> = EVENTS.iter().map(|e| (*e, JsValue::from("event"))).collect();
    daemon.extend([("request", JsValue::from("debug")), ("daemon-error", JsValue::from("error")), ("logging-refused", JsValue::from("error"))]);
    let hooks = vec![
        ("hook-error", JsValue::from("error")),
        ("hook-trace", JsValue::from("debug")),
        ("logging-refused", JsValue::from("error")),
        ("cost-crossed", JsValue::from("event")),
        ("cost-lost", JsValue::from("error")),
        ("tier-crossed", JsValue::from("event")),
    ];
    let journal = |file: &str, events: Vec<(&str, JsValue)>| object(vec![("file", JsValue::from(file)), ("events", object(events))]);
    object(vec![("daemon", journal("ctxroute-daemon.log", daemon)), ("hooks", journal("ctxroute-hooks.log", hooks))])
}

/// The figure no config can exceed: every journal at its maximum generations and size.
pub fn worst_case() -> (f64, f64) {
    let count = journals().as_object().map_or(0, |o| o.iter().count()) as f64;
    let files = count * KEPT_FILES_BOUNDS.1;
    (files, files * MAX_BYTES_BOUNDS.1)
}

/// The journal named `journal`, or `None` (the type guard is a public contract: `['daemon']`
/// must not pass).
pub fn journal_of(journal: &JsValue) -> Option<JsValue> {
    let name = journal.as_str()?;
    journals().as_object()?.get(name).cloned()
}

pub fn severity_of(journal: &JsValue, event: &JsValue) -> Option<JsValue> {
    let j = journal_of(journal)?;
    let name: &JsStr = event.as_str()?;
    j.field("events").as_object()?.get(name).cloned()
}

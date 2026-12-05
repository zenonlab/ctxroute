//! The ONE writer of ctxroute's journals (port of `src/log.js`): `write(journal, event, fields)`
//! appends one line to the journal's file under the state directory, at the adopter's `logging`
//! level, rotating by size first. The decisions are `ctxroute_log` (pure, judged against Node);
//! this crate only stats, renames and appends.
//! WARNING: FAIL-OPEN THROUGHOUT. A full disk, a read-only directory or a locked file costs a
//! line, never the caller: every path returns `false` instead of failing. Housekeeping never
//! breaks the thing it observes.
//! The settings are re-read live (cached on the config's path, size and mtime), so a level change
//! needs no restart; an invalid `logging` block is said ONCE per file and process as a
//! `logging-refused` line, then the defaults apply.
#![forbid(unsafe_code)]

mod report;
mod rotate;

pub mod lifecycle;

pub use report::{ErrorInfo, io_code};

use std::collections::HashSet;
use std::io::Write as _;
use std::path::Path;
use std::sync::Mutex;

use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object, parse};
use ctxroute_log::{journals, settings};
use ctxroute_paths::runtime::{self, Host};

/// What one call may override, as `log.write`'s `opts`.
#[derive(Default)]
pub struct WriteOpts {
    /// Write here instead of the journal's own file.
    pub file: Option<JsStr>,
    /// The instant to record (`opts.now()`); the system clock otherwise.
    pub now: Option<String>,
    /// Settings merged over the defaults, never validated (`{ ...DEFAULTS, ...o.settings }`).
    pub settings: Option<JsValue>,
}

/// One per process: Node keeps this state at module level.
pub struct Writer<'a> {
    pub host: &'a Host<'a>,
    pub pid: u32,
    cached: Mutex<Option<(String, JsValue)>>,
    refusals_said: Mutex<HashSet<String>>,
    reported: Mutex<HashSet<String>>,
}


/// `{ ...a, ...b }` over plain objects.
fn spread(a: &JsValue, b: &JsValue) -> JsValue {
    let mut out = JsObject::new();
    for v in [a, b] {
        if let JsValue::Object(o) = v {
            for (k, x) in o.iter() {
                out.insert(k.clone(), x.clone());
            }
        }
    }
    JsValue::Object(out)
}

/// `Object.keys(j.events)`.
fn vocabulary(j: &JsValue) -> JsValue {
    let keys = j.field("events").as_object().map(|o| o.iter().map(|(k, _)| JsValue::String(k.clone())).collect()).unwrap_or_default();
    JsValue::Array(keys)
}

impl<'a> Writer<'a> {
    pub fn new(host: &'a Host<'a>, pid: u32) -> Writer<'a> {
        Writer { host, pid, cached: Mutex::new(None), refusals_said: Mutex::new(HashSet::new()), reported: Mutex::new(HashSet::new()) }
    }

    /// `log.settings()`: `{ ok, settings, refusal? }` from the live config, defaults when it
    /// cannot be read or parsed.
    pub fn settings(&self) -> JsValue {
        let read = || -> Option<(String, JsValue)> {
            let file = runtime::config_path(self.host).ok()?;
            let meta = std::fs::metadata(file.to_utf8_lossy()).ok()?;
            let mtime = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64() * 1000.0);
            let key = format!("{}|{}|{}", file.to_utf8_lossy(), meta.len(), mtime);
            if let Some((k, r)) = self.cached.lock().ok()?.as_ref() {
                if *k == key {
                    return Some((key, r.clone()));
                }
            }
            let text = (self.host.read)(&file)?;
            let config = parse(&JsStr::from(text.as_str())).ok()?;
            Some((key, settings::resolve_logging(&config)))
        };
        match read() {
            Some((key, result)) => {
                if let Ok(mut c) = self.cached.lock() {
                    *c = Some((key, result.clone()));
                }
                result
            }
            None => {
                if let Ok(mut c) = self.cached.lock() {
                    *c = None;
                }
                settings::resolve_logging(&object(vec![]))
            }
        }
    }

    /// `log.journalPath(journal)`: where that journal is written, `None` for an unknown one.
    pub fn journal_path(&self, journal: &str) -> Result<Option<JsStr>, String> {
        let Some(j) = journals::journal_of(&JsValue::from(journal)) else { return Ok(None) };
        let state = runtime::state_dir(self.host)?;
        let file = j.field("file").as_str().cloned().unwrap_or_default();
        Ok(Some(self.host.join(&[&state, &file])))
    }

    /// `log.enabled(journal, event)`: would a line be written at the current level?
    pub fn enabled(&self, journal: &str, event: &str) -> bool {
        match journals::severity_of(&JsValue::from(journal), &JsValue::from(event)) {
            Some(severity) => settings::admits(self.settings().field("settings").field("level"), &severity),
            None => false,
        }
    }

    /// `log.write(journal, event, fields, opts)`: `true` when the line reached the disk.
    pub fn write(&self, journal: &str, event: &str, fields: &JsValue, opts: &WriteOpts) -> bool {
        self.try_write(journal, event, fields, opts).unwrap_or(false)
    }

    fn try_write(&self, journal: &str, event: &str, fields: &JsValue, o: &WriteOpts) -> Option<bool> {
        let (jv, ev) = (JsValue::from(journal), JsValue::from(event));
        let (Some(j), Some(severity)) = (journals::journal_of(&jv), journals::severity_of(&jv, &ev)) else { return Some(false) };
        let resolved = match &o.settings {
            None => self.settings(),
            Some(over) => object(vec![("ok", JsValue::Bool(true)), ("settings", spread(&settings::defaults_value(), over))]),
        };
        let chosen = resolved.field("settings").clone();
        if !settings::admits(chosen.field("level"), &severity) {
            return Some(false);
        }
        let clock = || o.now.clone().unwrap_or_else(ctxroute_time::iso_now);
        let vocabulary = vocabulary(&j);
        let record = |at: String, event: &str, fields: JsValue| settings::format_record(&object(vec![("at", JsValue::from(at.as_str())), ("event", JsValue::from(event)), ("fields", fields), ("vocabulary", vocabulary.clone())]));
        let Some(line) = record(clock(), event, fields.clone()) else { return Some(false) };
        let file = match &o.file {
            Some(f) if !f.is_empty() => f.clone(),
            _ => self.host.join(&[&runtime::state_dir(self.host).ok()?, &j.field("file").as_str().cloned().unwrap_or_default()]),
        };
        let path_text = file.to_utf8_lossy();
        let path = Path::new(&path_text);
        std::fs::create_dir_all(path.parent()?).ok()?;
        let mut text = line.to_utf8_lossy() + "\n";
        if resolved.field("ok") != &JsValue::Bool(true) {
            let refusal = resolved.field("refusal").clone();
            let key = format!("{path_text}|{}", refusal.as_str().map(|r| r.to_utf8_lossy()).unwrap_or_default());
            if self.refusals_said.lock().ok()?.insert(key) {
                let said = record(clock(), "logging-refused", object(vec![("reason", refusal), ("pid", JsValue::Number(f64::from(self.pid)))]));
                if let Some(said) = said {
                    text = said.to_utf8_lossy() + "\n" + &text;
                }
            }
        }
        if !rotate::rotate_if_due(path, &chosen) {
            return Some(false);
        }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        f.write_all(text.as_bytes()).ok()?;
        Some(true)
    }
}


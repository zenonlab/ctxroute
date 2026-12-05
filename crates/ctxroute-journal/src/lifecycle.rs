//! The daemon's lifecycle journal (port of `src/lifecycle-log.js`): a thin door over `write` that
//! keeps the daemon's closed always-on vocabulary. `request` is NOT in it: the per-request trace
//! is reachable only through `write("daemon", "request", ...)`, at level `debug`.

use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_log::lifecycle;

use crate::{WriteOpts, Writer};

pub const FILE_NAME: &str = "ctxroute-daemon.log";

/// What one record may override, as `lifecycle.record`'s `opts`.
#[derive(Default)]
pub struct RecordOpts {
    pub file: Option<JsStr>,
    pub now: Option<String>,
    /// A ceiling for this record only, merged over the defaults.
    pub max_bytes: Option<JsValue>,
}

impl Writer<'_> {
    /// `lifecycle.logPath()`.
    pub fn lifecycle_path(&self) -> Result<Option<JsStr>, String> {
        self.journal_path("daemon")
    }

    /// `lifecycle.record(event, fields, opts)`: `false` for an event outside the vocabulary.
    pub fn record(&self, event: &str, fields: &JsValue, o: RecordOpts) -> bool {
        let known = lifecycle::events_value().as_array().is_some_and(|all| all.iter().any(|e| e.as_str().is_some_and(|s| *s == JsStr::from(event))));
        if !known {
            return false;
        }
        let settings = o.max_bytes.map(|m| object(vec![("maxBytes", m)]));
        self.write("daemon", event, fields, &WriteOpts { file: o.file, now: o.now, settings })
    }
}

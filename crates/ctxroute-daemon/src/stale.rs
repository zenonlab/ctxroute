//! The daemon never serves code that differs from the disk (port of `src/stale-code.js`,
//! decision D5): the code this process runs is ONE file, its own executable. Its bytes are
//! recorded at start (a SHA-256 digest); a check compares them with the disk now, through the
//! pure verdict of `ctxroute-daemon-model`. The kernel watch of the executable's directory makes
//! a replaced binary end the daemon with exit 90 even when nobody asks it anything.
//! WARNING: the cheap path (same length and modification time as recorded) is the ONLY shortcut,
//! and it can only say "unchanged": any difference in either rehashes the file before deciding.
//! WARNING: a binary that cannot be read at start is recorded as NOTHING: the verdict is then
//! stale at the first check, never "probably fine".

use std::path::PathBuf;
use std::time::{Instant, SystemTime};

use ctxroute_daemon_model::stale::{Observation, Verdict, verdict};
use ctxroute_jsvalue::{JsValue, object};

pub const KERNEL_NAMED_NOTHING: &str = "<unnamed>";

/// What the kernel said changed (Node's `{ eventType, filename, dir }` of `fs.watch`).
#[derive(Clone, Debug, Default)]
pub struct Change {
    pub event_type: Option<String>,
    pub filename: Option<String>,
    pub dir: Option<String>,
}

impl Change {
    /// `kernelFields(change)`.
    pub fn fields(&self) -> Vec<(&'static str, JsValue)> {
        let text = |v: &Option<String>| JsValue::from(v.as_deref().filter(|s| !s.is_empty()).unwrap_or(KERNEL_NAMED_NOTHING));
        vec![("kernelEvent", text(&self.event_type)), ("file", text(&self.filename)), ("dir", text(&self.dir))]
    }
}

pub struct OwnCode {
    pub file: PathBuf,
    recorded: Option<String>,
    meta: Option<(u64, SystemTime)>,
    started: Instant,
}

fn meta(file: &PathBuf) -> std::io::Result<(u64, SystemTime)> {
    let m = std::fs::metadata(file)?;
    Ok((m.len(), m.modified()?))
}

fn digest(file: &PathBuf) -> std::io::Result<String> {
    std::fs::read(file).map(|bytes| ctxroute_sha256::hex(&bytes))
}

impl OwnCode {
    /// Records the running executable.
    pub fn record() -> OwnCode {
        let file = std::env::current_exe().unwrap_or_default();
        OwnCode { recorded: digest(&file).ok(), meta: meta(&file).ok(), file, started: Instant::now() }
    }

    /// `staleCode.count()`: the files this process vouches for.
    pub fn count(&self) -> usize {
        usize::from(self.recorded.is_some())
    }

    fn observe(&self) -> Vec<Observation> {
        let Some(recorded) = &self.recorded else { return Vec::new() };
        let file = self.file.to_string_lossy().into_owned();
        if meta(&self.file).ok() == self.meta {
            return vec![Observation { file, recorded: Some(recorded.clone()), current: Some(recorded.clone()), error: None }];
        }
        match digest(&self.file) {
            Ok(now) => vec![Observation { file, recorded: Some(recorded.clone()), current: Some(now), error: None }],
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![Observation { file, recorded: Some(recorded.clone()), current: None, error: None }],
            Err(e) => {
                let code = ctxroute_journal::io_code(&e).unwrap_or_else(|| e.to_string());
                vec![Observation { file, recorded: Some(recorded.clone()), current: None, error: Some(code) }]
            }
        }
    }

    /// `staleCode.check()`.
    pub fn check(&mut self) -> Verdict {
        verdict(&self.observe())
    }

    fn uptime_ms(&self) -> f64 {
        self.started.elapsed().as_millis() as f64
    }

    /// The `stale-code-exit` line: `staleCodeFields` + the verdict's first reason.
    pub fn exit_fields(&self, v: &Verdict, change: Option<&Change>) -> JsValue {
        let mut fields = vec![("pid", JsValue::Number(f64::from(std::process::id()))), ("code", JsValue::Number(90.0)), ("uptimeMs", JsValue::Number(self.uptime_ms()))];
        fields.extend(change.cloned().unwrap_or_default().fields());
        fields.push(("checked", JsValue::Number(v.checked as f64)));
        fields.push(("reason", JsValue::from(v.reasons.first().map_or("unknown", String::as_str))));
        fields.push(("more", if v.reasons.len() > 1 { JsValue::Number((v.reasons.len() - 1) as f64) } else { JsValue::Null }));
        object(fields)
    }

    /// The `code-unchanged` line.
    pub fn unchanged_fields(&self, v: &Verdict, change: &Change) -> JsValue {
        let mut fields = vec![("pid", JsValue::Number(f64::from(std::process::id())))];
        fields.extend(change.fields());
        fields.push(("checked", JsValue::Number(v.checked as f64)));
        object(fields)
    }

    /// The directory the kernel watches for this process's code.
    pub fn dir(&self) -> Option<PathBuf> {
        self.file.parent().map(PathBuf::from)
    }
}

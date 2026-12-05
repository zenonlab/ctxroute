//! The sweep of `state/` (port of `src/state-eviction.js`): lists the files, asks
//! `ctxroute_store_model::eviction::plan_eviction` which to remove, removes them and reports what
//! it removed, what it could not, and what no declared prefix owns.
//! WARNING: the only duration is DERIVED from the hook deadline (x 10): after it every process that
//! could still read a `plan-` file is dead, killed by our own timer. A durable key is NEVER aged
//! out (count ceiling only), and an unclassified name is NEVER removed, only reported. Directories
//! (`.lock-*`) are skipped.

use std::path::Path;

use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_paths::runtime;
use ctxroute_store_model::eviction::{Entry, Options, age_bound, plan_eviction};

/// The hook deadline every shell arms (`deadline.DEFAULT_MS`).
pub const HOOK_DEADLINE_MS: f64 = 30_000.0;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Swept {
    pub removed: Vec<String>,
    pub unclassified: Vec<String>,
    pub failed: Vec<String>,
}

#[derive(Default)]
pub struct SweepOpts {
    pub dir: Option<String>,
    pub now: Option<f64>,
    pub max_age_ms: Option<f64>,
}

pub fn sweep(w: &Writer, o: &SweepOpts) -> Swept {
    let mut out = Swept::default();
    let dir = match &o.dir {
        Some(d) => d.clone(),
        None => match runtime::state_dir(w.host) {
            Ok(d) => d.to_utf8_lossy(),
            Err(_) => return out,
        },
    };
    let Ok(listing) = ctxroute_sys::dir::read_dir(&dir) else { return out };
    let entries: Vec<Entry> = listing
        .flatten()
        .filter_map(|e| {
            let meta = std::fs::metadata(e.path()).ok()?;
            let mtime_ms = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64() * 1000.0;
            meta.is_file().then(|| Entry { name: e.file_name().to_string_lossy().into_owned(), mtime_ms })
        })
        .collect();
    let now = o.now.unwrap_or_else(|| ctxroute_time::now_ms() as f64);
    let plan = match plan_eviction(&entries, Options { now: Some(now), max_age_ms: o.max_age_ms.unwrap_or_else(|| age_bound(HOOK_DEADLINE_MS)), max_ephemeral: None, max_durable: None }) {
        Ok(p) => p,
        Err(e) => {
            w.hook_error("state-eviction", &ErrorInfo { error: e, code: None, at: None });
            return out;
        }
    };
    for name in plan.remove {
        match std::fs::remove_file(Path::new(&dir).join(&name)) {
            Ok(()) => out.removed.push(name),
            Err(_) => out.failed.push(name),
        }
    }
    out.unclassified = plan.unclassified;
    out
}

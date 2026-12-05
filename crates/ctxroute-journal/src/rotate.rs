//! Rotation by size BEFORE a write: every rename overwrites its target and generations past
//! `keptFiles` are removed (`ctxroute_log::settings::rotation_plan`), so the journal's disk is
//! bounded by construction. The decision is re-taken UNDER the lock: another writer may have
//! rotated between the first look and the lock.
//! WARNING: an unreadable size is 0, so nothing rotates and the line is still written (losing
//! the trace of a death is worse than an oversized file).

use std::path::Path;

use ctxroute_jsvalue::{JsValue, object};
use ctxroute_lock::{Options, with_lock};
use ctxroute_log::settings;

fn size_of(file: &Path) -> f64 {
    std::fs::metadata(file).map_or(0.0, |m| m.len() as f64)
}

fn due(file: &Path, chosen: &JsValue) -> bool {
    settings::should_rotate(&object(vec![("sizeBytes", JsValue::Number(size_of(file))), ("maxBytes", chosen.field("maxBytes").clone())]))
}

fn suffix(v: &JsValue) -> String {
    v.as_str().map(|s| s.to_utf8_lossy()).unwrap_or_default()
}

/// `false` when Node would THROW out of the rotation (a generation it cannot remove), which
/// makes the write report `false`; a lock timeout or a failed rename still writes, as in Node.
pub fn rotate_if_due(file: &Path, chosen: &JsValue) -> bool {
    if !due(file, chosen) {
        return true;
    }
    let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else { return true };
    let lock_dir = dir.join(format!(".lock-log-{}", name.to_string_lossy()));
    let base = file.as_os_str().to_string_lossy().into_owned();
    with_lock(
        &lock_dir,
        || {
            if !due(file, chosen) {
                return true;
            }
            let plan = settings::rotation_plan(chosen.field("keptFiles"));
            for s in plan.field("remove").as_array().unwrap_or_default() {
                let target = format!("{base}{}", suffix(s));
                // `fs.rmSync(p, { force: true })`: an absent file is fine, anything else throws.
                match std::fs::remove_file(&target) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return false,
                    _ => {}
                }
            }
            for pair in plan.field("rename").as_array().unwrap_or_default() {
                let p = pair.as_array().unwrap_or_default();
                if let [from, to] = p {
                    let _ = std::fs::rename(format!("{base}{}", suffix(from)), format!("{base}{}", suffix(to)));
                }
            }
            true
        },
        &Options::default(),
    )
    .unwrap_or(true)
}

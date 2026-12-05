//! The durable per-scope store on disk (port of `src/session-store.js`): one JSON file per key,
//! `<state>/<prefix><sanitized id>.json`, written to a unique temporary file then RENAMED over the
//! target, so a reader sees the old whole file or the new whole file, never a half.
//! WARNING: Windows refuses a rename while a reader holds the target (EPERM/EBUSY); the rename is
//! retried at once, never after a delay (nothing local announces the reader's close), and an
//! exhausted retry removes its temporary file and REPORTS the lost write (`hook_error`), never
//! silently. A reader that meets ENOENT while a temporary of that key exists is between a
//! writer's unlink and rename: it reads again.

use std::path::Path;

use ctxroute_jsvalue::{Indent, JsStr, JsValue, object, parse, stringify};
use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_lib::sanitize_session_id;
use ctxroute_paths::runtime::{self, Host};

pub const RENAME_RETRIES: usize = 20;

/// The disk store of one process: where `state/` is, and who reports a lost write.
pub struct DiskStore<'a> {
    pub host: &'a Host<'a>,
    pub writer: &'a Writer<'a>,
}

fn empty() -> JsValue {
    object(vec![])
}

/// `${dest}.${pid}.${random base 36}.tmp`: unique per writer, recognisable by `is_tmp_of`.
pub fn tmp_file_for(dest: &str) -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    let (mut n, mut tag) = (h.finish(), String::new());
    while n > 0 {
        tag.insert(0, char::from_digit((n % 36) as u32, 36).unwrap_or('0'));
        n /= 36;
    }
    format!("{dest}.{}.{tag}.tmp", std::process::id())
}

pub fn is_tmp_of(dest: &str, name: &str) -> bool {
    let base = Path::new(dest).file_name().map(|b| b.to_string_lossy().into_owned()).unwrap_or_default();
    name.starts_with(&(base + ".")) && name.ends_with(".tmp")
}

fn write_in_flight(dest: &str) -> bool {
    let Some(dir) = Path::new(dest).parent() else { return false };
    let Ok(names) = ctxroute_sys::dir::read_dir(dir) else { return false };
    names.flatten().any(|e| is_tmp_of(dest, &e.file_name().to_string_lossy()))
}

/// `readThrough`: the parsed file, `{}` when absent, unreadable or not JSON; ENOENT while a
/// write is in flight reads again, at most `RENAME_RETRIES` times.
pub fn read_through(read: &dyn Fn(&str) -> std::io::Result<String>, dest: &str, in_flight: &dyn Fn(&str) -> bool) -> JsValue {
    for _ in 0..RENAME_RETRIES {
        match read(dest) {
            Ok(text) => return parse(&JsStr::from(text.as_str())).unwrap_or_else(|_| empty()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if !in_flight(dest) {
                    return empty();
                }
            }
            Err(_) => return empty(),
        }
    }
    empty()
}

fn read_text(p: &str) -> std::io::Result<String> {
    std::fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned())
}

impl DiskStore<'_> {
    pub fn store_file(&self, prefix: &str, session_id: &JsValue) -> Result<JsStr, String> {
        let name = format!("{prefix}{}.json", sanitize_session_id(session_id).to_utf8_lossy());
        Ok(self.host.join(&[&runtime::state_dir(self.host)?, &JsStr::from(name.as_str())]))
    }

    pub fn load_state(&self, prefix: &str, session_id: &JsValue) -> JsValue {
        match self.store_file(prefix, session_id) {
            Ok(f) => read_through(&read_text, &f.to_utf8_lossy(), &write_in_flight),
            Err(_) => empty(),
        }
    }

    pub fn save_state(&self, prefix: &str, session_id: &JsValue, state: &JsValue) {
        let Ok(dest) = self.store_file(prefix, session_id).map(|d| d.to_utf8_lossy()) else { return };
        let tmp = tmp_file_for(&dest);
        let attempt = || -> Result<Option<String>, ErrorInfo> {
            let dir = Path::new(&dest).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
            std::fs::create_dir_all(&dir).map_err(|e| ErrorInfo::from_io(&e, "mkdir", &dir))?;
            let text = stringify(state, Indent::None).ok_or_else(|| ErrorInfo { error: "The \"data\" argument must be of type string. Received undefined".into(), code: Some("ERR_INVALID_ARG_TYPE".into()), at: None })?;
            std::fs::write(&tmp, text).map_err(|e| ErrorInfo::from_io(&e, "open", &tmp))?;
            let mut last = None;
            for _ in 0..RENAME_RETRIES {
                match std::fs::rename(&tmp, &dest) {
                    Ok(()) => return Ok(None),
                    Err(e) => last = Some(e),
                }
            }
            std::fs::remove_file(&tmp).map_err(|e| ErrorInfo::from_io(&e, "unlink", &tmp))?;
            Ok(Some(last.as_ref().and_then(ctxroute_journal::io_code).unwrap_or_default()))
        };
        match attempt() {
            Ok(None) => {}
            Ok(Some(code)) => {
                let lost = ErrorInfo { error: format!("state write lost: rename failed {RENAME_RETRIES} times ({prefix})"), code: Some(code).filter(|c| !c.is_empty()), at: None };
                self.writer.hook_error("session-store", &lost);
            }
            Err(info) => {
                self.writer.hook_error("session-store", &info);
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }

    /// Removes every `<prefix>*.json` of the state directory (or of `listing`); the count of
    /// files removed. An empty prefix removes NOTHING: every key starts with "".
    pub fn purge_by_prefix(&self, key_prefix: &str, listing: Option<Vec<String>>) -> usize {
        if key_prefix.is_empty() {
            return 0;
        }
        let Ok(dir) = runtime::state_dir(self.host).map(|d| d.to_utf8_lossy()) else { return 0 };
        let names = match listing {
            Some(l) => l,
            None => match ctxroute_sys::dir::read_dir(&dir) {
                Ok(rd) => rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect(),
                Err(_) => return 0,
            },
        };
        names
            .iter()
            .filter(|f| f.starts_with(key_prefix) && f.ends_with(".json"))
            .filter(|f| match std::fs::remove_file(Path::new(&dir).join(f)) {
                Ok(()) => true,
                Err(e) => e.kind() == std::io::ErrorKind::NotFound,
            })
            .count()
    }
}

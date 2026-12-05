//! The PreCompact reset (port of `src/hooks/ctxroute-reset.js`): a compaction empties the real
//! context, so every per-scope store of that scope restarts from zero, whatever its mode.
//! WARNING: the keys come from the ONE store registry (`STATE_STORES`), never a list written
//! here; each key is purged under the lock that owns it (`lock_dir_for_key`), grouped so one
//! lock is taken once.
//! WARNING: a master purge (no `agent_id`) sweeps every file STARTING with the key, so the
//! sub-agents of that session restart too; a sub-agent purges its own key only, except the
//! ephemeral `plan-` store, whose keys carry an invocation suffix.
//! WARNING: on the client lane the owner purges its memory too (`/purge`), after the disk.
//! WARNING: fail-open everywhere, and every failure said in the hooks journal; never a block.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsValue, object};
use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_paths::runtime::{self, Host};
use ctxroute_store::resolve::lock_dir_for_key;
use ctxroute_store_model::STATE_STORES;

use crate::client::client_lane;
use crate::state_client;

const HOOK: &str = "ctxroute-reset";

fn say(writer: &Writer, error: String) {
    writer.hook_error(HOOK, &ErrorInfo { error, code: None, at: None });
}

/// The keys of the scope, grouped by their lock in first-seen order.
fn keys_by_lock(h: &Host, data: &JsValue) -> Result<(Vec<String>, Vec<(PathBuf, Vec<(&'static str, String)>)>), String> {
    if matches!(data, JsValue::Null | JsValue::Undefined) {
        let what = if *data == JsValue::Null { "null" } else { "undefined" };
        return Err(format!("Cannot read properties of {what} (reading 'session_id')"));
    }
    let scoped = ctxroute_lib::scope_id(&prop(data, &"session_id".into()), &prop(data, &"agent_id".into())).to_utf8_lossy();
    let (mut keys, mut groups): (Vec<String>, Vec<(PathBuf, Vec<(&'static str, String)>)>) = (Vec::new(), Vec::new());
    let mut index: BTreeMap<PathBuf, usize> = BTreeMap::new();
    for store in STATE_STORES.iter() {
        let key = format!("{}{scoped}", store.prefix);
        keys.push(key.clone());
        let lock = lock_dir_for_key(h, &key)?;
        let at = *index.entry(lock.clone()).or_insert_with(|| {
            groups.push((lock, Vec::new()));
            groups.len() - 1
        });
        groups[at].1.push((store.prefix, key));
    }
    Ok((keys, groups))
}

fn purge_group(h: &Host, agent: bool, group: &[(&'static str, String)]) -> Result<(), String> {
    let dir = runtime::state_dir(h)?.to_utf8_lossy();
    let listing: Vec<String> = ctxroute_sys::dir::read_dir(&dir).map_err(|e| e.to_string())?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let remove = |name: &str| match std::fs::remove_file(std::path::Path::new(&dir).join(name)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    };
    for (prefix, key) in group {
        if agent && *prefix != ctxroute_store_model::EPHEMERAL_PREFIX {
            remove(&format!("{key}.json"))?;
        } else {
            for f in listing.iter().filter(|f| f.starts_with(key.as_str()) && f.ends_with(".json")) {
                remove(f)?;
            }
        }
    }
    Ok(())
}

/// The shell: silent by contract.
pub fn reset(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let (keys, groups) = keys_by_lock(h, data).unwrap_or_else(|e| {
        say(writer, e);
        (Vec::new(), Vec::new())
    });
    let agent = truthy(&prop(data, &"agent_id".into()));
    for (lock, group) in &groups {
        // Lock unavailable = this group not purged (fail-open).
        if let Some(Err(e)) = ctxroute_lock::with_lock(lock, || purge_group(h, agent, group), &ctxroute_lock::Options::default()) {
            say(writer, e);
            break;
        }
    }
    if let Some(lane) = client_lane(&h.argv).filter(|_| !keys.is_empty()) {
        let payload = object(vec![("keys", JsValue::Array(keys.iter().map(|k| JsValue::from(k.as_str())).collect()))]);
        if let Err(e) = state_client::request(h, ctxroute_profile::ROUTES.purge, &payload, lane.socket_path.as_deref()) {
            say(writer, e);
        }
    }
    None
}

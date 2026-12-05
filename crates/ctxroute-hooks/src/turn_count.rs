//! The turn counter (port of `src/hooks/turn-count.js`, UserPromptSubmit): one tick per human
//! turn for the `driftUnit: turn` cadence, under the turn lock; on the client lane the owner
//! counts and this shell only asks.
//! WARNING: MUTE by contract: plain stdout on this event becomes CONTEXT. The ONE thing ever
//! printed is `{systemMessage}` alone, when the KERNEL refused the connection to the state
//! address, once per session: a declaration on the `http` transport runs NOTHING when the
//! authority is unreachable, and this real process is the only one placed to see it. It says
//! what it observed, never why, and it never decides anything.
//! WARNING: no new store: the `refused` flag lives in the scope's existing `turn-count-` record,
//! so a compaction (which purges it) brings the notice back once per context.
//! WARNING: fail-open twice over: the lock's fallback and the catch; a witness never costs a turn.

use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsValue, object, quote};
use ctxroute_journal::{ErrorInfo, Writer, io_code};
use ctxroute_paths::runtime::Host;
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::{Resolved, turn_lock_dir};

use crate::client::client_lane;
use crate::state_client;

pub const STORE_PREFIX: &str = "turn-count-";
const HOOK: &str = "turn-count";

fn failure(error: String) -> ErrorInfo {
    ErrorInfo { error, code: None, at: None }
}

/// `sayTheRefusal(error, sessionId, config)`: the notice to print, if any.
fn say_the_refusal(h: &Host, writer: &Writer, error: Option<&std::io::Error>, session: &JsValue, config: &JsValue) -> Option<String> {
    if !ctxroute_lib::should_show_notification(config) {
        return None;
    }
    let disk = DiskStore { host: h, writer };
    let store = Resolved::Disk(&disk);
    let lock_dir = match turn_lock_dir(h, session) {
        Ok(d) => d,
        Err(e) => {
            writer.hook_error(HOOK, &failure(e));
            return None;
        }
    };
    let code = error.map_or(JsValue::Null, |e| io_code(e).map_or(JsValue::Undefined, |c| JsValue::from(c.as_str())));
    // Lock unavailable = nothing said this turn (fail-open).
    let said = store.with_lock(
        &lock_dir,
        || {
            let state = store.load_state(STORE_PREFIX, session);
            let message = ctxroute_lib::refusal_notice(&code, &state)?;
            let mut next = state.spread();
            next.insert("refused".into(), JsValue::Bool(true));
            store.save_state(STORE_PREFIX, session, &JsValue::Object(next));
            Some(message)
        },
        &ctxroute_lock::Options::default(),
    );
    said.flatten().map(|m| quote(&object(vec![("systemMessage", JsValue::from(m))])))
}

/// The body under the outer catch: `Err` is the failure Node's catch journals.
fn body(h: &Host, writer: &Writer, data: &JsValue) -> Result<Option<String>, String> {
    let config = ctxroute_adapters::load_config(h);
    if !ctxroute_lib::is_framework_enabled(&config) {
        return Ok(None);
    }
    // The eviction never fails the hook: its own failures are journaled inside.
    ctxroute_store::eviction::sweep(writer, &ctxroute_store::eviction::SweepOpts::default());
    if matches!(data, JsValue::Null | JsValue::Undefined) {
        let what = if *data == JsValue::Null { "null" } else { "undefined" };
        return Err(format!("Cannot read properties of {what} (reading 'session_id')"));
    }
    let session = JsValue::String(ctxroute_lib::scope_id(&prop(data, &"session_id".into()), &prop(data, &"agent_id".into())));
    if let Some(lane) = client_lane(&h.argv) {
        let payload = object(vec![("prefix", JsValue::from(STORE_PREFIX)), ("scope", session.clone())]);
        let reply = state_client::request(h, ctxroute_profile::ROUTES.turn, &payload, lane.socket_path.as_deref())?;
        if reply.response.as_ref().is_some_and(truthy) {
            return Ok(None);
        }
        return Ok(say_the_refusal(h, writer, reply.error.as_ref(), &session, &config));
    }
    let disk = DiskStore { host: h, writer };
    let store = Resolved::Disk(&disk);
    let lock_dir = turn_lock_dir(h, &session)?;
    // Lock unavailable = turn not counted (fail-open).
    store.with_lock(&lock_dir, || ctxroute_store::turn::bump(&store, STORE_PREFIX, &session), &ctxroute_lock::Options::default());
    Ok(None)
}

/// The shell: the notice to print, or silence.
pub fn turn_count(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    body(h, writer, data).unwrap_or_else(|e| {
        writer.hook_error(HOOK, &failure(e));
        None
    })
}

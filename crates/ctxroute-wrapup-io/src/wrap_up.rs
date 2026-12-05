//! Ports of `src/hooks/wrap-up-observe.js` (the sensor mod's measure of the context window) and
//! `src/hooks/wrap-up-touch.js` (PostToolUse: the files the SESSION wrote), the two recorders of
//! the opt-in `wrapUp` component. Each writes ONE store under its key's lock and prints nothing.
//! WARNING: off unless the framework AND `wrapUp` are enabled; no config is the framework's
//! defaults, so the option stays off.
//! WARNING: a lock that cannot be taken SKIPS the record (fail-open): a missed observation or a
//! missed written file is never worth blocking the agent's action.
//! WARNING: `touched-` is keyed by the SESSION alone (sub-agents included): a judge reads what
//! the whole session wrote inside its perimeter.

use ctxroute_jsops::prop;
use ctxroute_journal::{ErrorInfo, WriteOpts, Writer};
use ctxroute_jsvalue::{JsValue, object};
use ctxroute_paths::runtime::Host;
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::{Resolved, lock_dir_for_key};

pub const OBSERVE_PREFIX: &str = "wrap-up-";
pub const TOUCH_PREFIX: &str = "touched-";
/// The volume record of the context (`ctxroute_store_model::STATE_STORES`), READ here, never written.
const COST_PREFIX: &str = "cost-";

fn wrap_up_on(config: &JsValue) -> bool {
    ctxroute_wrapup::settings::settings_of(&prop(config, &"wrapUp".into())).field("enabled") == &JsValue::Bool(true)
}

fn enabled(config: &JsValue) -> bool {
    ctxroute_lib::is_framework_enabled(config) && wrap_up_on(config)
}

fn fail(error: String) -> ErrorInfo {
    ErrorInfo { error, code: None, at: None }
}

/// Under the key's lock: `next(state)` is the state to save, or None to leave it. `Ok(false)`
/// when nothing was saved, the lock unavailable included.
fn update(h: &Host, writer: &Writer, prefix: &str, scope: &JsValue, next: impl FnOnce(&JsValue) -> Option<JsValue>) -> Result<bool, ErrorInfo> {
    let disk = DiskStore { host: h, writer };
    let store = Resolved::Disk(&disk);
    let key = format!("{prefix}{}", ctxroute_jsops::to_js_string(scope).to_utf8_lossy());
    let lock = lock_dir_for_key(h, &key).map_err(fail)?;
    let saved = store.with_lock(
        &lock,
        || match next(&store.load_state(prefix, scope)) {
            Some(v) => {
                store.save_state(prefix, scope, &v);
                true
            }
            None => false,
        },
        &ctxroute_lock::Options::default(),
    );
    Ok(saved.unwrap_or(false))
}

/// `wrap-up-observe.record(data, config)`.
/// WARNING: TWO READERS OF THE WINDOW: `wrapUp`, and the words that read a SHARE of it
/// (`cost.share`, `gap`, `tiers`), armed when the context counts its volume, i.e. when its `cost-`
/// record exists (written only when a volume word is declared). Read without a lock: a read never
/// needed it. Neither reader: NOTHING is written, as before.
pub fn record_observation(h: &Host, writer: &Writer, data: &JsValue, config: &JsValue) -> Result<bool, ErrorInfo> {
    if !ctxroute_lib::is_framework_enabled(config) {
        return Ok(false);
    }
    let observation = ctxroute_wrapup::observe::observation_of(&prop(data, &"context".into()));
    if observation == JsValue::Null {
        return Ok(false);
    }
    let scope = JsValue::String(ctxroute_lib::scope_id(&prop(data, &"session_id".into()), &prop(data, &"agent_id".into())));
    if !wrap_up_on(config) {
        let disk = DiskStore { host: h, writer };
        let counted = Resolved::Disk(&disk).load_state(COST_PREFIX, &scope);
        if counted.as_object().is_none_or(|o| o.is_empty()) {
            return Ok(false);
        }
    }
    update(h, writer, OBSERVE_PREFIX, &scope, |state| Some(ctxroute_wrapup::observe::with_observation(state, &observation)))
}

/// `wrap-up-touch.writtenPaths(data)`: every declared path parameter, resolved on the gesture's
/// working directory (the process's when the payload has none).
pub fn written_paths(h: &Host, data: &JsValue) -> Vec<JsValue> {
    let input = match prop(data, &"tool_input".into()) {
        v @ (JsValue::Object(_) | JsValue::Array(_)) => v,
        _ => JsValue::Object(ctxroute_jsvalue::JsObject::new()),
    };
    let base = match prop(data, &"cwd".into()) {
        JsValue::String(s) if !s.is_empty() => s,
        _ => h.cwd.clone(),
    };
    let params = ctxroute_profile::WRAP_UP.iter().find(|w| w.harness == "claudeCode").and_then(|w| w.touch).unwrap_or(&[]);
    params
        .iter()
        .filter_map(|k| match prop(&input, &(*k).into()) {
            JsValue::String(v) if !v.is_empty() => Some(JsValue::String(h.resolve(&[&base, &v]))),
            _ => None,
        })
        .collect()
}

/// `wrap-up-touch.record(data, config)`.
pub fn record_touched(h: &Host, writer: &Writer, data: &JsValue, config: &JsValue) -> Result<bool, ErrorInfo> {
    if !enabled(config) {
        return Ok(false);
    }
    let written = written_paths(h, data);
    if written.is_empty() {
        return Ok(false);
    }
    let scope = JsValue::String(ctxroute_lib::scope_id(&prop(data, &"session_id".into()), &JsValue::Undefined));
    let written = JsValue::Array(written);
    update(h, writer, TOUCH_PREFIX, &scope, |state| Some(ctxroute_wrapup::touched::with_touched(state, &written)).filter(|v| *v != JsValue::Null))
}

fn shell(writer: &Writer, hook: &str, recorded: Result<bool, ErrorInfo>) -> Option<String> {
    match recorded {
        Ok(recorded) => {
            if writer.enabled("hooks", "hook-trace") {
                let fields = object(vec![("hook", hook.into()), ("recorded", JsValue::Bool(recorded)), ("pid", JsValue::Number(f64::from(std::process::id())))]);
                writer.write("hooks", "hook-trace", &fields, &WriteOpts::default());
            }
        }
        Err(e) => {
            writer.hook_error(hook, &e);
        }
    }
    None
}

/// The `wrap-up-observe` shell.
pub fn wrap_up_observe(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let config = ctxroute_adapters::load_config(h);
    shell(writer, "wrap-up-observe", record_observation(h, writer, data, &config))
}

/// The `wrap-up-touch` shell (`data || {}`).
pub fn wrap_up_touch(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let config = ctxroute_adapters::load_config(h);
    let data = if ctxroute_jsops::truthy(data) { data.clone() } else { JsValue::Object(ctxroute_jsvalue::JsObject::new()) };
    shell(writer, "wrap-up-touch", record_touched(h, writer, &data, &config))
}

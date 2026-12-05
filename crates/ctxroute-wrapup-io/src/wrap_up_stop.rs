//! Port of `src/hooks/wrap-up-stop.js` (Claude Code `Stop`): when the context is full enough and
//! not settled, runs the adopter's judges on what the session wrote and REFUSES the end of turn
//! (`decision: block`) with the knowledge the agent must write down; a bound on the nudges keeps
//! a session from being trapped.
//! WARNING: the judges run OUTSIDE the lock (they may take minutes); the decision is taken under
//! the key's lock on a state RE-READ there, so two ends of turn never both nudge.
//! WARNING: the sensor that stops reporting is said to the human ONCE (`sensorSilenceSaid`),
//! never every turn; a lock that cannot be taken defers it to a later end of turn.
//! WARNING: the refusal text is bounded by the harness's hook output; what overflows goes to a
//! report file under `state/wrap-up-reports`, evicted past MAX_REPORTS.

use ctxroute_jsops::{prop, to_js_string, truthy};
use ctxroute_journal::{ErrorInfo, WriteOpts, Writer};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object, quote};
use ctxroute_paths::runtime::{Host, config_path, state_dir};
use ctxroute_profile::{HOOK_OUTPUT_BUDGET, WRAP_UP};
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::{Resolved, lock_dir_for_key};
use ctxroute_wrapup::{observe, settings, touched, verdict};

use crate::judge_runner::run_judges;
use crate::wrap_up::{OBSERVE_PREFIX, TOUCH_PREFIX};

const HOOK: &str = "wrap-up-stop";
const TURN_PREFIX: &str = "turn-count-";
/// `(MAX_JUDGE_TIMEOUT_SECONDS + 30) * 1000`: the hook outlives its slowest judge.
pub const DEADLINE_MS: f64 = (settings::MAX_JUDGE_TIMEOUT_SECONDS + 30.0) * 1000.0;

fn fail(error: String) -> ErrorInfo {
    ErrorInfo { error, code: None, at: None }
}

/// `output(decision, reason, notices, showNotices)` in Claude Code's forcing dialect.
pub fn output(block: Option<&JsStr>, notices: &[Option<String>], show: bool) -> Option<JsValue> {
    let f = &WRAP_UP.iter().find(|w| w.harness == "claudeCode")?.forcing;
    let mut out = JsObject::new();
    if let Some(reason) = block {
        out.insert(f.decision_field.into(), f.block_value.into());
        out.insert(f.reason_field.into(), JsValue::String(reason.clone()));
    }
    let said: Vec<&str> = notices.iter().flatten().filter(|n| !n.is_empty()).map(String::as_str).collect();
    if show && !said.is_empty() {
        out.insert(f.notice_field.into(), JsValue::from(said.join("\n").as_str()));
    }
    (!out.is_empty()).then_some(JsValue::Object(out))
}

/// `messageOf(settings, configPath)`: the text, and the problem to say when the file failed.
fn message_of(h: &Host, s: &JsValue, config_path: &JsStr) -> (JsValue, Option<String>) {
    if let Some(text) = s.field("message").as_str() {
        return (JsValue::String(text.clone()), None);
    }
    if let Some(file) = s.field("messageFile").as_str() {
        // `path.resolve(path.dirname(configPath), file)`: resolving `..` on the config path is
        // the same folder for every path but the empty one, whose dirname is `.`.
        let file = if config_path.is_empty() { h.resolve(&[file]) } else { h.resolve(&[config_path, &"..".into(), file]) }.to_utf8_lossy();
        return match std::fs::read(&file) {
            Ok(bytes) => (JsValue::from(String::from_utf8_lossy(&bytes).as_ref()), None),
            Err(_) => (JsValue::from(settings::default_message().as_str()), Some(format!("ctxroute wrapUp: message file unreadable ({file}), the default message was used."))),
        };
    }
    (JsValue::from(settings::default_message().as_str()), None)
}

/// `writeReport(reportPath, text)`: the report, then the eviction of the oldest past MAX_REPORTS.
fn write_report(path: &str, text: &JsValue) -> Result<(), ErrorInfo> {
    let file = std::path::Path::new(path);
    let dir = file.parent().ok_or_else(|| fail(format!("no folder for {path}")))?;
    let dir_s = dir.to_string_lossy().into_owned();
    std::fs::create_dir_all(dir).map_err(|e| ErrorInfo::from_io(&e, "mkdir", &dir_s))?;
    std::fs::write(file, to_js_string(text).to_utf8_lossy()).map_err(|e| ErrorInfo::from_io(&e, "open", path))?;
    let mut entries = Vec::new();
    for entry in ctxroute_sys::dir::read_dir(dir).map_err(|e| ErrorInfo::from_io(&e, "scandir", &dir_s))?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") {
            let mtime = entry.metadata().and_then(|m| m.modified()).map_err(|e| ErrorInfo::from_io(&e, "stat", &name))?;
            let ms = mtime.duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0);
            entries.push(object(vec![("name", JsValue::from(name.as_str())), ("mtimeMs", JsValue::Number(ms))]));
        }
    }
    for name in verdict::reports_to_evict(&JsValue::Array(entries), verdict::MAX_REPORTS) {
        let _ = std::fs::remove_file(dir.join(name.to_utf8_lossy()));
    }
    Ok(())
}

struct Ctx<'a> {
    h: &'a Host<'a>,
    store: Resolved<'a>,
}

impl Ctx<'_> {
    /// Under the key's lock; `None` when the lock was unavailable (fail-open).
    fn locked<T>(&self, key: &str, f: impl FnOnce() -> T) -> Result<Option<T>, ErrorInfo> {
        let lock = lock_dir_for_key(self.h, key).map_err(fail)?;
        Ok(self.store.with_lock(&lock, f, &ctxroute_lock::Options::default()))
    }
}

/// `saySilentSensor`: the sensor's silence, said once.
fn say_silent_sensor(cx: &Ctx, s: &JsValue, before: &JsValue, scope: &JsValue, config: &JsValue) -> Result<Option<JsValue>, ErrorInfo> {
    if !ctxroute_lib::should_show_notification(config) {
        return Ok(None);
    }
    let turns = prop(&cx.store.load_state(TURN_PREFIX, scope), &"turns".into());
    if !observe::sensor_silent(s, before, &turns) {
        return Ok(None);
    }
    let key = format!("{OBSERVE_PREFIX}{}", to_js_string(scope).to_utf8_lossy());
    let said = cx.locked(&key, || {
        let state = cx.store.load_state(OBSERVE_PREFIX, scope);
        if !observe::sensor_silent(s, &state, &turns) {
            return false;
        }
        // `{ ...state, sensorSilenceSaid: true }`: the store hands back an object or `{}`.
        let mut next = match state {
            JsValue::Object(o) => o,
            _ => JsObject::new(),
        };
        next.insert("sensorSilenceSaid".into(), JsValue::Bool(true));
        cx.store.save_state(OBSERVE_PREFIX, scope, &JsValue::Object(next));
        true
    })?;
    Ok(if said == Some(true) { output(None, &[Some(observe::sensor_silence_notice(&turns))], true) } else { None })
}

/// `handle(data, config, configPath)`.
pub fn handle(h: &Host, writer: &Writer, data: &JsValue, config: &JsValue, config_path: &JsStr) -> Result<Option<JsValue>, ErrorInfo> {
    if !ctxroute_lib::is_framework_enabled(config) {
        return Ok(None);
    }
    let s = settings::settings_of(&prop(config, &"wrapUp".into()));
    if s.field("enabled") != &JsValue::Bool(true) {
        return Ok(None);
    }
    let field = |k: &str| prop(data, &k.into());
    let scope = JsValue::String(ctxroute_lib::scope_id(&field("session_id"), &field("agent_id")));
    let disk = DiskStore { host: h, writer };
    let cx = Ctx { h, store: Resolved::Disk(&disk) };
    let before = cx.store.load_state(OBSERVE_PREFIX, &scope);
    if !observe::is_due(&s, &before) {
        return say_silent_sensor(&cx, &s, &before, &scope, config);
    }
    let cwd = match field("cwd") {
        JsValue::String(c) if !c.is_empty() => c,
        _ => h.cwd.clone(),
    };
    let record = cx.store.load_state(TOUCH_PREFIX, &JsValue::String(ctxroute_lib::scope_id(&field("session_id"), &JsValue::Undefined)));
    let mut seen = touched::touched_of(&record);
    if !truthy(&seen) {
        seen = object(vec![("files", JsValue::Array(Vec::new())), ("complete", JsValue::Bool(true))]);
    }
    let event = field("hook_event_name");
    let event = if truthy(&event) { to_js_string(&event) } else { JsStr::new() };
    let path_key = WRAP_UP.iter().find(|w| w.harness == "claudeCode").and_then(|w| w.touch).and_then(|t| t.first()).copied().unwrap_or("");
    let judges = touched::judges_for(s.field("judges"), &JsValue::String(cwd.clone()), &JsValue::String(event), &seen, &path_key.into());
    let observation = observe::observation_of(before.field("observation"));
    let nudges = match before.field("nudges") {
        JsValue::Number(n) if n.fract() == 0.0 && n.is_finite() => *n,
        _ => 0.0,
    };
    let jobs: Vec<(JsValue, JsValue)> = judges
        .as_array()
        .unwrap_or(&[])
        .iter()
        .map(|j| {
            let facts = object(vec![
                ("sessionId", scope.clone()),
                ("cwd", JsValue::String(cwd.clone())),
                ("observation", observation.clone()),
                ("atPercent", s.field("atPercent").clone()),
                ("nudges", JsValue::Number(nudges)),
                ("touched", j.field("touched").clone()),
            ]);
            (j.clone(), touched::judge_input(&facts))
        })
        .collect();
    let timeout_ms = s.field("judgeTimeoutSeconds").as_f64().unwrap_or(settings::DEFAULT_JUDGE_TIMEOUT_SECONDS) * 1000.0;
    let runs = run_judges(jobs, &cwd.to_utf8_lossy(), timeout_ms as u64);
    let verdicts = JsValue::Array(runs.iter().map(verdict::verdict_of).collect());
    let key = format!("{OBSERVE_PREFIX}{}", to_js_string(&scope).to_utf8_lossy());
    let decision = cx.locked(&key, || {
        let state = cx.store.load_state(OBSERVE_PREFIX, &scope);
        if !observe::is_due(&s, &state) {
            return None;
        }
        let d = verdict::decide(&s, &state, &verdicts);
        cx.store.save_state(OBSERVE_PREFIX, &scope, d.field("nextState"));
        Some(d)
    })?;
    let Some(Some(decision)) = decision else { return Ok(None) };
    let show = ctxroute_lib::should_show_notification(config);
    if decision.field("action") != &JsValue::from("block") {
        let notice = decision.field("notice").as_str().map(JsStr::to_utf8_lossy);
        return Ok(output(None, &[notice], show));
    }
    let (text, problem) = message_of(h, &s, config_path);
    let folder = state_dir(h).map_err(fail)?;
    let name = format!("{}.md", ctxroute_lib::sanitize_session_id(&scope).to_utf8_lossy());
    let report = h.join(&[&folder, &"wrap-up-reports".into(), &name.as_str().into()]);
    let budget = HOOK_OUTPUT_BUDGET.iter().find(|(k, _)| *k == "claudeCode").map_or(0.0, |(_, f)| match f {
        ctxroute_profile::Fact::Value(n) => f64::from(*n),
        _ => 0.0,
    });
    let percent = observation.field("percent").clone();
    let r = verdict::reason_of(&text, &percent, decision.field("failing"), decision.field("broken"), budget, &JsValue::String(report.clone()));
    if !matches!(r.field("overflow"), JsValue::Null | JsValue::Undefined) {
        write_report(&report.to_utf8_lossy(), r.field("overflow"))?;
    }
    let spent = to_js_string(decision.field("nextState").field("nudges")).to_utf8_lossy();
    let pct = to_js_string(&percent).to_utf8_lossy();
    let max = to_js_string(s.field("maxNudges")).to_utf8_lossy();
    let said = format!("ctxroute wrapUp: context {pct}% full, the agent is asked to write its session knowledge down (nudge {spent}/{max}).");
    let reason = r.field("reason").as_str().cloned().unwrap_or_default();
    Ok(output(Some(&reason), &[problem, Some(said)], show))
}

/// The shell: decide, journal the decision at the debug level, print the answer.
pub fn wrap_up_stop(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    let path = config_path(h).unwrap_or_default();
    let config = ctxroute_adapters::load_config(h);
    let data = if truthy(data) { data.clone() } else { JsValue::Object(JsObject::new()) };
    match handle(h, writer, &data, &config, &path) {
        Ok(out) => {
            if writer.enabled("hooks", "hook-trace") {
                let decision = match &out {
                    None => JsValue::from("silent"),
                    Some(o) => Some(prop(o, &"decision".into())).filter(truthy).unwrap_or_else(|| "notice".into()),
                };
                let fields = object(vec![("hook", HOOK.into()), ("decision", decision), ("pid", JsValue::Number(f64::from(std::process::id())))]);
                writer.write("hooks", "hook-trace", &fields, &WriteOpts::default());
            }
            out.map(|o| quote(&o))
        }
        Err(e) => {
            writer.hook_error(HOOK, &e);
            None
        }
    }
}

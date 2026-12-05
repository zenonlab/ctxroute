//! When the daemon runs and who starts it (port of `src/lifecycle-pure.js`): `http.lifecycle`
//! (`auto` resolves per platform: Windows `login`, elsewhere `on-demand`), `http.idleSeconds`,
//! the Windows supervisor probe and the one notice an outage deserves.
//! WARNING: a refused declaration STOPS the daemon's start; it never falls back to `auto` quietly.

use ctxroute_jsops::is_integer;
use ctxroute_jsvalue::JsValue;
use ctxroute_jsvalue::{quote};

pub const MODES: [&str; 3] = ["auto", "on-demand", "login"];
pub const DEFAULT_MODE: &str = "auto";
pub const DEFAULT_IDLE_SECONDS: f64 = 1800.0;
pub const MAX_IDLE_SECONDS: f64 = 86400.0;
pub const WINDOWS_TASK_NAME: &str = "ctxroute-http";

/// Node's `process.platform` for this build (`win32`, `linux`, `darwin`, else the OS name).
pub fn node_platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    }
}

fn refusal(key: &str, value: &JsValue, why: &str) -> String {
    format!("`http.{key}` = {} is refused. {why}", quote(value))
}

/// `{ mode, reason, refusal }`.
#[derive(Clone, Debug, PartialEq)]
pub struct Mode {
    pub mode: String,
    pub reason: String,
    pub refusal: Option<String>,
}

pub fn resolve_mode(declared: &JsValue, platform: &str, os_version: &str) -> Mode {
    let value = if matches!(declared, JsValue::Undefined | JsValue::Null) { JsValue::from(DEFAULT_MODE) } else { declared.clone() };
    let Some(word) = value.as_str().map(|w| w.to_utf8_lossy()).filter(|w| MODES.contains(&w.as_str())) else {
        return Mode { mode: String::new(), reason: String::new(), refusal: Some(refusal("lifecycle", declared, &format!("It must be one of {}.", MODES.join(", ")))) };
    };
    if word != "auto" {
        return Mode { mode: word, reason: "declared in the configuration".into(), refusal: None };
    }
    if platform == "win32" {
        return Mode {
            mode: "login".into(),
            reason: format!("auto: on Windows ({os_version}) nothing holds the socket and third parties can pause Task Scheduler, so the daemon stays up from login"),
            refusal: None,
        };
    }
    Mode { mode: "on-demand".into(), reason: format!("auto: on {platform} the supervisor holds the socket, so an idle exit costs nothing"), refusal: None }
}

/// `{ ms, refusal }`: the idle window, refused outside 1..=86400 whole seconds.
pub fn idle_window(declared: &JsValue) -> (f64, Option<String>) {
    if matches!(declared, JsValue::Undefined | JsValue::Null) {
        return (DEFAULT_IDLE_SECONDS * 1000.0, None);
    }
    if !is_integer(declared) {
        return (0.0, Some(refusal("idleSeconds", declared, "It must be a whole number of seconds.")));
    }
    let seconds = declared.as_f64().unwrap_or(0.0);
    if !(1.0..=MAX_IDLE_SECONDS).contains(&seconds) {
        return (0.0, Some(refusal("idleSeconds", declared, &format!("It must lie between 1 and {MAX_IDLE_SECONDS}."))));
    }
    (seconds * 1000.0, None)
}

/// Nothing arrived since the timer was armed => `exit`, else `rearm`.
pub fn idle_verdict(seen_at_arm: u64, seen_now: u64) -> &'static str {
    if seen_at_arm == seen_now { "exit" } else { "rearm" }
}

/// The command asking the OS supervisor to start the daemon (Windows only).
pub fn ensure_command(platform: &str) -> Option<(&'static str, Vec<String>)> {
    (platform == "win32").then(|| ("schtasks", vec!["/run".into(), "/tn".into(), WINDOWS_TASK_NAME.into()]))
}

pub fn supervisor_query(platform: &str) -> Option<(&'static str, Vec<String>)> {
    (platform == "win32").then(|| ("schtasks", vec!["/query".into(), "/tn".into(), WINDOWS_TASK_NAME.into(), "/xml".into()]))
}

/// `{ verdict: armed | disarmed | unmeasured, reason }`.
#[derive(Clone, Debug, PartialEq)]
pub struct Supervisor {
    pub verdict: &'static str,
    pub reason: String,
}

pub fn supervisor_verdict(platform: &str, task_xml: Option<&str>) -> Supervisor {
    let s = |verdict, reason: String| Supervisor { verdict, reason };
    if platform != "win32" {
        return s("unmeasured", format!("no supervisor probe exists for {platform} yet"));
    }
    let Some(xml) = task_xml else {
        return s(
            "unmeasured",
            format!("the scheduler returned no task \"{WINDOWS_TASK_NAME}\" \u{2014} if the daemon is supervised another way, nothing here can judge it (service/install-windows.ps1 registers it)"),
        );
    };
    let settings = xml.find("<Settings>").and_then(|open| xml[open..].find("</Settings>").map(|close| &xml[open..open + close]));
    let Some(settings) = settings else { return s("unmeasured", "the task definition carries no <Settings> block".into()) };
    if settings.contains("<Enabled>false</Enabled>") {
        return s(
            "disarmed",
            format!(
                "the scheduled task \"{WINDOWS_TASK_NAME}\" is DISABLED \u{2014} nothing can start the daemon. A security suite's \"do not disturb\" / game mode pausing scheduled tasks is a known cause (README, \"Known issues\"); re-enable the task and exempt it there."
            ),
        );
    }
    s("armed", format!("the scheduled task \"{WINDOWS_TASK_NAME}\" is enabled"))
}

/// The one line said to the user: only when the start failed, the daemon refused, and the
/// supervisor is disarmed (a task disabled under a live daemon is routine, never announced).
pub fn ensure_notice(run_status: i64, supervisor: &Supervisor, daemon_refused: bool) -> Option<String> {
    if run_status == 0 || !daemon_refused || supervisor.verdict != "disarmed" {
        return None;
    }
    Some(format!("ctxroute: the daemon could not be started \u{2014} {} Until then, agents act WITHOUT the knowledge ctxroute delivers.", supervisor.reason))
}

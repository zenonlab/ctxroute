//! What the doctor says it did NOT measure, and how it reads the wiring file (ports of
//! `OPTIONAL_GROUPS`, `reducedNotice`, `codexAfterFinding`, `readSettingsThrough` in
//! `src/doctor-wiring-pure.js`). "I could not measure" is never "it is healthy": every skipped
//! group is named with what it leaves unmeasured.

use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, object};

use crate::scan::hook_events_of;

pub struct Group {
    pub flag: &'static str,
    pub missing: &'static str,
}

pub const OPTIONAL_GROUPS: [Group; 4] = [
    Group {
        flag: "--settings",
        missing: "the installation (is any MCP server documented?) and the ENTIRE harness wiring: gate, PreCompact reset, session gate, write guard, turn counter, canary, frame coordinates, declared bandwidth, lane coherence",
    },
    Group { flag: "--codex-hooks", missing: "the Codex wiring: its six channels, the anti-double-injection rule and the context ceiling" },
    Group { flag: "--codex-config", missing: "the Codex feature flag (`hooks = true` present, deprecated `codex_hooks` absent)" },
    Group { flag: "--deployed", missing: "whether the code actually SERVING PRODUCTION matches this repository, file for file, under `src/`" },
];

fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

/// The notice lines for every optional group the run skipped (empty when none was skipped).
pub fn reduced_notice(input: &JsValue) -> Vec<String> {
    let given = input.field("flagsGiven").items();
    let skipped: Vec<&Group> = OPTIONAL_GROUPS.iter().filter(|g| !given.iter().any(|f| f.as_str().is_some_and(|t| *t == JsStr::from(g.flag)))).collect();
    if skipped.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![format!("\u{26a0}\u{fe0f} REDUCED MEASUREMENT \u{2014} {} check(s) ran, and that is NOT the whole framework.", text(input.field("ranCount")))];
    for g in &skipped {
        lines.push(format!("   \u{2022} `{}` not given \u{21d2} NOT MEASURED: {}", g.flag, g.missing));
    }
    let wiring_skipped = skipped.iter().any(|g| g.flag == OPTIONAL_GROUPS[0].flag);
    let path = input.field("settingsPath");
    if wiring_skipped && !matches!(path, JsValue::Null) {
        let p = text(path);
        if truthy(input.field("settingsExists")) {
            lines.push(format!("   \u{1f534} {p} EXISTS and was NOT read. The wiring lives outside this repository: nothing in it can see a dead hook."));
            lines.push(format!("      Measure it: node tools/doctor.js --settings \"{p}\""));
        } else {
            lines.push(format!("   \u{2139} no settings.json at {p} \u{2014} a clean clone and CI legitimately have none."));
        }
    }
    lines.push("   \u{1f6d1} \"I could not measure\" is never \"it is healthy\".".into());
    lines
}

/// When the after-answer moment is on, is the Codex shell ALSO filed under that event?
pub fn codex_after_finding(raw: &JsStr, file: &JsStr, wanted_after: &JsValue) -> JsValue {
    if matches!(wanted_after, JsValue::Null) {
        return JsValue::Null;
    }
    let event = text(ctxroute_profile::harness_profile_value().field("AFTER_ANSWER").field("codex").field("event"));
    let f = file.to_utf8_lossy();
    let w = text(wanted_after);
    object(vec![
        ("kind", JsValue::from("check")),
        ("name", JsValue::from(format!("the CODEX shell ({f}) is ALSO wired after the tool answered ({event})").as_str())),
        ("ok", JsValue::Bool(hook_events_of(raw, file).contains(&JsStr::from(event.as_str())))),
        (
            "detail",
            JsValue::from(format!("ctxroute-config.json asks for afterFrames: {w}, the Codex wiring names {f} under no {event} section: every doc waiting for an answer (`response`) never reaches Codex.").as_str()),
        ),
    ])
}

/// Why a read failed: Node's `code` (`ENOENT` = not there YET), `name` and `message`.
pub struct ReadFailure {
    pub code: Option<String>,
    pub name: Option<String>,
    pub message: String,
}

/// Read the wiring, waiting on a REAL filesystem signal while it does not exist yet (never a
/// fixed delay): `{ raw }`, or `{ raw: null, detail }` once unreadable or given up.
pub fn read_settings_through(
    read: &mut dyn FnMut(&str) -> Result<String, ReadFailure>,
    path: &str,
    next_signal: &mut dyn FnMut(),
    give_up: &mut dyn FnMut() -> bool,
) -> JsValue {
    loop {
        match read(path) {
            Ok(raw) => return object(vec![("raw", JsValue::from(raw.as_str()))]),
            Err(e) if e.code.as_deref() != Some("ENOENT") => {
                let what = [e.code.as_deref(), e.name.as_deref()].into_iter().flatten().find(|t| !t.is_empty()).unwrap_or("error");
                let detail = format!("settings.json unreadable ({what}): {}", e.message);
                return object(vec![("raw", JsValue::Null), ("detail", JsValue::from(detail.as_str()))]);
            }
            Err(_) => {
                if give_up() {
                    let detail = format!("settings.json not found (gave up waiting for a real filesystem signal): {path}");
                    return object(vec![("raw", JsValue::Null), ("detail", JsValue::from(detail.as_str()))]);
                }
                next_signal();
            }
        }
    }
}

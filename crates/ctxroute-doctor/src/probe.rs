//! The END-TO-END probe (port of `probe()`, tools/doctor.js): every path of the framework is
//! spawned for real (`ctxroute hook <name>`, this very binary) on a throwaway fleet, and each one
//! must prove a REAL EFFECT: the sentinel injected, the stores DELETED, the counter incremented,
//! the canary's BOTH verdicts. A plain exit 0 proves nothing (the 2026-07-19 hole).
//! WARNING: total isolation through CTXROUTE_CONFIG_PATH / DOCS_DIR / FILEDOCS_DIR / STATE_DIR
//! (a temp dir, removed at the end): the probe never touches the shipped files or the real state,
//! and purges nothing (CTXROUTE_GC_PROBABILITY=0).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, parse, quote};

use crate::out::Out;

const SENTINEL: &str = "DOCTOR_PROBE_SENTINEL";
pub(crate) const FILE_SENTINEL: &str = "DOCTOR_PROBE_FILE_SENTINEL";
const SESSION_SENTINEL: &str = "DOCTOR_PROBE_SESSION_SENTINEL";
const SKILL_SENTINEL: &str = "DOCTOR_PROBE_SKILL_SENTINEL";
const CONFIG: &str = r#"{"mode":"dumb","filterMode":"none","servers":{},"skills":{"doctorProbeSkill":{"match":["doctor-probe-skill-target"],"servers":["doctorprobesrv"],"mode":"dumb"}}}"#;

pub(crate) struct Ran {
    pub(crate) status: Option<i32>,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

impl Ran {
    pub(crate) fn ok(&self) -> bool {
        self.status == Some(0)
    }

    /// `JSON.parse((r.stdout || '').trim())`, null when it throws.
    pub(crate) fn json(&self) -> JsValue {
        parse(&JsStr::from(self.stdout.as_str()).trim()).unwrap_or(JsValue::Null)
    }

    pub(crate) fn mute(&self) -> bool {
        self.ok() && JsStr::from(self.stdout.as_str()).is_blank()
    }
}

/// `spawnSync(node, [hook], { input, env })`, here `ctxroute hook <name>`.
pub(crate) fn spawn(exe: &Path, hook: &str, input: &str, env: &[(&str, &Path)]) -> Ran {
    let mut c = Command::new(exe);
    c.args(["hook", hook]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for (k, v) in env {
        c.env(k, v);
    }
    c.env("CTXROUTE_GC_PROBABILITY", "0");
    let Ok(mut child) = c.spawn() else { return Ran { status: None, stdout: String::new(), stderr: String::new() } };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    match child.wait_with_output() {
        Ok(o) => Ran { status: o.status.code(), stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() },
        Err(_) => Ran { status: None, stdout: String::new(), stderr: String::new() },
    }
}

/// `String(out.hookSpecificOutput.additionalContext || '').includes(sentinel)`.
pub(crate) fn context_has(out: &JsValue, sentinel: &str) -> bool {
    let ac = out.field("hookSpecificOutput").field("additionalContext");
    truthy(ac) && to_js_string(ac).includes(&JsStr::from(sentinel))
}

pub(crate) fn q(text: &str) -> String {
    quote(&JsValue::from(text))
}

pub(crate) fn write(path: &Path, text: &str) -> std::io::Result<()> {
    std::fs::write(path, text)
}

/// Runs every probe; an I/O failure building the throwaway fleet is the doctor's own crash.
pub fn probe(out: &mut Out) -> Result<(), String> {
    out.say("end-to-end probe (spawning the real hook):");
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp = std::env::temp_dir().join(format!("ctxroute-doctor-{}-{}", std::process::id(), crate::stamp()));
    std::fs::create_dir(&tmp).map_err(|e| e.to_string())?;
    let result = run_all(out, &exe, &tmp).map_err(|e| e.to_string());
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

fn run_all(out: &mut Out, exe: &Path, tmp: &Path) -> std::io::Result<()> {
    let (docs, filedocs, state, config) = (tmp.join("docs"), tmp.join("filedocs"), tmp.join("state"), tmp.join("config.json"));
    std::fs::create_dir_all(&docs)?;
    std::fs::create_dir_all(&filedocs)?;
    write(&docs.join("doctorprobe.md"), &format!("# probe\n{SENTINEL}\n"))?;
    write(&filedocs.join("doctorprobe-file.md"), &format!("---\nmatch: doctor-probe-target.js\nmode: dumb\n---\n{FILE_SENTINEL}\n"))?;
    write(&config, CONFIG)?;
    let env: Vec<(&str, &Path)> = vec![("CTXROUTE_CONFIG_PATH", &config), ("CTXROUTE_DOCS_DIR", &docs), ("CTXROUTE_FILEDOCS_DIR", &filedocs), ("CTXROUTE_STATE_DIR", &state)];
    let gate = |input: &str, extra: Option<(&str, &Path)>| {
        let mut e = env.clone();
        e.extend(extra);
        spawn(exe, "doc-inject", input, &e)
    };

    // Probe 1: the MCP path of the gate.
    let r = gate(r#"{"hook_event_name":"PreToolUse","tool_name":"mcp__doctorprobe__ping","session_id":"doctor-probe","tool_input":{}}"#, None);
    let stderr = JsStr::from(r.stderr.as_str()).trim().slice(0, Some(300)).to_utf8_lossy();
    let status = r.status.map_or("null".to_string(), |s| s.to_string());
    out.check("the gate runs without crashing (exit 0)", r.ok(), &format!("doc-inject.js exited with code {status} \u{2014} stderr: {stderr}"));
    let o = r.json();
    let stdout = JsStr::from(r.stdout.as_str()).trim().slice(0, Some(200)).to_utf8_lossy();
    out.check("the gate emits a valid decision JSON on stdout", !matches!(o, JsValue::Null), &format!("stdout unreadable or empty: {stdout}"));
    let allow = o.field("hookSpecificOutput").field("permissionDecision").as_str() == Some(&JsStr::from("allow"));
    out.check("the decision honours the Claude Code PreToolUse contract", allow, "hookSpecificOutput.permissionDecision !== \"allow\" \u{2014} Claude Code output contract broken.");
    out.check("the MCP doc is REALLY injected (additionalContext contains the sentinel)", context_has(&o, SENTINEL), "The gate runs but INJECTS NOTHING on the MCP side \u{2014} silent death, exactly the 15/07/2026 bug.");

    // Probe 2: the FILE path of the gate (frontmatters).
    let rf = gate(r#"{"hook_event_name":"PreToolUse","tool_name":"Read","session_id":"doctor-probe","tool_input":{"file_path":"C:/tmp/doctor-probe-target.js"}}"#, None);
    out.check("the FILE doc is REALLY injected (frontmatter path alive)", rf.ok() && context_has(&rf.json(), FILE_SENTINEL), "The gate runs but INJECTS NOTHING on the FILE side \u{2014} silent death of the frontmatter path.");

    // The PreCompact reset must DELETE the three stores, never only exit 0.
    std::fs::create_dir_all(&state)?;
    let stores: Vec<PathBuf> = ["doc-seen-", "ctxroute-seen-", "turn-count-"].iter().map(|p| state.join(format!("{p}doctor-probe.json"))).collect();
    for f in &stores {
        write(f, "{}")?;
    }
    let rr = spawn(exe, "ctxroute-reset", r#"{"hook_event_name":"PreCompact","session_id":"doctor-probe","trigger":"auto"}"#, &env);
    out.check("the PreCompact reset really DELETES the 3 stores (not just exit 0)", rr.ok() && stores.iter().all(|f| !f.exists()), "ctxroute-reset.js exits with 0 but the stores SURVIVE \u{2014} docs never re-injected after compaction, in silence.");

    // Probe 3: the SESSION gate.
    let session_docs = tmp.join("sessiondocs");
    std::fs::create_dir_all(&session_docs)?;
    write(&session_docs.join("doctorprobe-session.md"), &format!("{SESSION_SENTINEL}\n"))?;
    let mut es = env.clone();
    es.push(("CTXROUTE_SESSIONDOCS_DIR", &session_docs));
    let rs = spawn(exe, "session-inject", r#"{"hook_event_name":"SessionStart","source":"startup","session_id":"doctor-probe"}"#, &es);
    let os = rs.json();
    let session_ok = rs.ok() && os.field("hookSpecificOutput").field("hookEventName").as_str() == Some(&JsStr::from("SessionStart")) && context_has(&os, SESSION_SENTINEL);
    out.check("the SESSION doc is REALLY injected (SessionStart gate alive)", session_ok, "session-inject.js runs but INJECTS NOTHING \u{2014} silent death of the session path.");

    // Probe 4: the write guard reports an invalid doc.
    let bad = filedocs.join("doctorprobe-invalide.md");
    write(&bad, "---\nmach: typo.js\n---\ncontent\n")?;
    let bad_text = bad.to_string_lossy().into_owned();
    let rg = spawn(exe, "doc-write-guard", &format!(r#"{{"hook_event_name":"PostToolUse","tool_name":"Write","tool_input":{{"file_path":{}}}}}"#, q(&bad_text)), &env);
    let blocks = |r: &Ran| r.ok() && r.json().field("decision").as_str() == Some(&JsStr::from("block"));
    out.check("the WRITE GUARD reports an invalid doc (real-time feedback alive)", blocks(&rg), "doc-write-guard.js does NOT report an invalid doc \u{2014} agents write dead docs in silence.");

    // Probe 5: the SKILL source injects the skill BODY.
    let skills = tmp.join("skills");
    std::fs::create_dir_all(&skills)?;
    write(&skills.join("doctorProbeSkill.md"), &format!("# doctorProbeSkill\n{SKILL_SENTINEL}\n"))?;
    let rk = gate(r#"{"hook_event_name":"PreToolUse","tool_name":"Read","session_id":"doctor-probe","tool_input":{"file_path":"C:/tmp/doctor-probe-skill-target.js"}}"#, Some(("CTXROUTE_SKILLS_DIR", &skills)));
    out.check("the skill BODY is REALLY injected (skill source alive)", rk.ok() && context_has(&rk.json(), SKILL_SENTINEL), "sources/skill.js runs but does NOT INJECT the skill content \u{2014} silent death of the skill path.");

    crate::probe_more::rest(out, exe, tmp, &env, &state, &bad_text)
}


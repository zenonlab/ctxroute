//! The probe, second half: the TURN counter (proof = the incremented store, mute on stdout), the
//! two CODEX shells (the sentinel injected WITHOUT a permissionDecision; an invalid doc inside an
//! apply_patch reported), and THE CANARY, proven on BOTH verdicts: a canary stuck on a constant
//! would pass a single-case test and be as useless as an absent one.
//! WARNING: the transcript is FABRICATED in the temp dir; the live transcript is never touched.
//! The denominator (30 emissions, above EMISSIONS_THRESHOLD = 25) is set in the SAME store key
//! the emission core writes, or the canary answers `undecidable` and the probe proves nothing.

use std::path::Path;

use ctxroute_jsvalue::{JsStr, JsValue, parse};

use crate::out::Out;
use crate::probe::{Ran, context_has, q, spawn, write};

fn read_json(path: &Path) -> JsValue {
    std::fs::read(path).ok().and_then(|b| parse(&JsStr::from(String::from_utf8_lossy(&b).as_ref())).ok()).unwrap_or(JsValue::Null)
}

pub fn rest(out: &mut Out, exe: &Path, tmp: &Path, env: &[(&str, &Path)], state: &Path, bad: &str) -> std::io::Result<()> {
    // Probe 6: the TURN gate, mute by contract; the proof of life is the store.
    let rt = spawn(exe, "turn-count", r#"{"hook_event_name":"UserPromptSubmit","session_id":"doctor-probe","prompt":"probe"}"#, env);
    let turns = read_json(&state.join("turn-count-doctor-probe.json"));
    let one = turns.field("turns").as_f64() == Some(1.0);
    out.check("the TURN counter really increments (turn-count gate alive) and stays MUTE", rt.mute() && one, "turn-count.js does not count (or talks on stdout = context pollution) \u{2014} driftUnit turn dead in silence.");

    // Probe 7: the CODEX PreToolUse shell (Bash + command, no agent_id).
    let rc = spawn(exe, "codex-doc-inject", r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","session_id":"doctor-probe-codex","tool_input":{"command":"cat C:/tmp/doctor-probe-target.js"}}"#, env);
    let oc = rc.json();
    let no_decision = matches!(oc.field("hookSpecificOutput").field("permissionDecision"), JsValue::Undefined);
    let codex_ok = rc.ok() && !matches!(oc.field("hookSpecificOutput"), JsValue::Undefined | JsValue::Null) && no_decision && context_has(&oc, crate::probe::FILE_SENTINEL);
    out.check("the CODEX shell REALLY injects (Codex dialect alive, without permissionDecision)", codex_ok, "codex-doc-inject.js does not inject (or emits a permissionDecision) \u{2014} Codex path dead or out of contract.");

    // Probe 8: the CODEX write guard reads the paths out of the apply_patch patch.
    let patch = format!("*** Begin Patch\n*** Update File: {bad}\n*** End Patch");
    let rgc = spawn(exe, "codex-doc-write-guard", &format!(r#"{{"hook_event_name":"PostToolUse","tool_name":"apply_patch","tool_input":{{"command":{}}}}}"#, q(&patch)), env);
    let blocks = |r: &Ran| r.ok() && r.json().field("decision").as_str() == Some(&JsStr::from("block"));
    out.check("the CODEX guard reports an invalid doc written through apply_patch", blocks(&rgc), "codex-doc-write-guard.js does NOT report an invalid doc inside a patch \u{2014} Codex writes without a net.");

    // Probe 9: THE CANARY, both verdicts.
    let dead = canary(exe, tmp, env, state, false)?;
    let alive = canary(exe, tmp, env, state, true)?;
    out.check(
        "the CANARY detects a DEAD channel (30 calls, 0 injection landed) and stays MUTE",
        dead.0.as_deref() == Some("dead") && dead.1,
        "canary-check.js does not write the `dead` (DEAD) verdict into state/canary.json (or it talks on stdout / exits \u{2260} 0): the only witness able to see the harness stop consuming our injections is BLIND \u{2014} and it would be so IN SILENCE.",
    );
    out.check(
        "the CANARY says `alive` (alive) as soon as ONE injection lands (it does not scream at healthy state)",
        alive.0.as_deref() == Some("alive") && alive.1,
        "canary-check.js does not go back to `alive` (alive) although an injection landed: verdict FROZEN. A permanent alarm becomes scenery nobody reads \u{2014} hence a dead witness, but a green one.",
    );
    Ok(())
}

/// One canary pass: (the verdict written, whether it stayed mute with exit 0).
fn canary(exe: &Path, tmp: &Path, env: &[(&str, &Path)], state: &Path, injects: bool) -> std::io::Result<(Option<String>, bool)> {
    let transcript = tmp.join(format!("transcript-{}.jsonl", if injects { "alive" } else { "dead" }));
    let mut lines: Vec<String> = (0..30).map(|i| format!("{{\"type\":\"tool_use\",\"id\":\"t{i}\"}}")).collect();
    if injects {
        lines.push(r#"{"text":"[source: .claude/hooks/docs/probe.md]"}"#.into());
    }
    write(&transcript, &format!("{}\n", lines.join("\n")))?;
    let health = state.join("canary.json");
    let _ = std::fs::remove_file(&health);
    std::fs::create_dir_all(state)?;
    write(&state.join("remainder-doctor-probe.json"), r#"{"segments":[],"emissions":30}"#)?;
    let input = format!(r#"{{"hook_event_name":"UserPromptSubmit","session_id":"doctor-probe","transcript_path":{}}}"#, q(&transcript.to_string_lossy()));
    let r = spawn(exe, "canary-check", &input, env);
    let verdict = read_json(&health).field("verdict").as_str().map(JsStr::to_utf8_lossy);
    Ok((verdict, r.mute()))
}

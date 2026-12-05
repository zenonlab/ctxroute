//! The wiring findings (port of `wiringFindings`, `frameCoherence`, `pushFiles`,
//! `laneCoherence` in `src/doctor-wiring-pure.js`): from the wiring TEXT, is every hook wired,
//! does every gate declaration agree on its frame count, are the indices 1..N without gap or
//! duplicate, does the wiring honour the declared bandwidth, are the wired files this repo, and
//! does every state consumer reach the SAME authority as the gate (no split brain).
//! WARNING: a check that examines nothing is not a check that passes: the lane check first says
//! whether it had anything to judge.

use ctxroute_jsops::{includes, to_js_string, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};

use crate::hooks::{GATE, GATE_FILE, HOOKS, Hook, RESET, SESSION};
use crate::scan::{coord, declarations, file_path};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

fn num(x: f64) -> String {
    ctxroute_jsvalue::number_to_string(x)
}

fn said(name: &str, ok: bool, detail: &str) -> JsValue {
    object(vec![("kind", s("check")), ("name", s(name)), ("ok", JsValue::Bool(ok)), ("detail", s(detail))])
}

fn has(c: &JsStr, mark: &str) -> bool {
    c.includes(&mark.into())
}

fn decls_for(commands: &[JsStr], hook: &Hook) -> Vec<JsStr> {
    commands.iter().filter(|c| hook.marks.iter().any(|m| has(c, m))).cloned().collect()
}

/// `/[?&]frames=\d+/`.
fn has_frames_query(c: &JsStr) -> bool {
    let t = c.units();
    let key: Vec<u16> = "frames=".encode_utf16().collect();
    (1..t.len()).any(|i| (t[i - 1] == u16::from(b'?') || t[i - 1] == u16::from(b'&')) && t[i..].starts_with(&key) && t.get(i + key.len()).is_some_and(|u| (u16::from(b'0')..=u16::from(b'9')).contains(u)))
}

fn gate_of(decls: Vec<JsStr>) -> Vec<JsStr> {
    decls.into_iter().filter(|c| (has(c, "doc-inject.js") || has_frames_query(c)) && !has(c, "legacy-mcp-inject")).collect()
}

fn after_event() -> String {
    text(ctxroute_profile::harness_profile_value().field("AFTER_ANSWER").field("claudeCode").field("event"))
}

/// The settings with the after-answer event taken out of its hooks, as Node's spread writes it.
fn without_after(settings: &JsValue, hooks: &JsValue, event: &str) -> JsValue {
    let mut inner = JsObject::new();
    match hooks {
        JsValue::Object(o) => o.iter().filter(|(k, _)| **k != JsStr::from(event)).for_each(|(k, v)| inner.insert(k.clone(), v.clone())),
        JsValue::Array(a) => a.iter().enumerate().for_each(|(i, v)| inner.insert(JsStr::from(i.to_string()), v.clone())),
        _ => {}
    }
    let mut top = JsObject::new();
    match settings {
        JsValue::Object(o) => top = o.clone(),
        JsValue::Array(a) => a.iter().enumerate().for_each(|(i, v)| top.insert(JsStr::from(i.to_string()), v.clone())),
        _ => {}
    }
    top.insert("hooks".into(), JsValue::Object(inner));
    JsValue::Object(top)
}

/// The findings list, or Node's own RangeError when a declared frame count cannot be an array.
pub fn wiring_findings(input: &JsValue) -> Result<JsValue, String> {
    let settings = input.field("settings");
    let commands = declarations(settings);
    let repo = text(input.field("repoDir"));
    let mut out = Vec::new();
    let resets = decls_for(&commands, &HOOKS[RESET]);
    out.push(said(HOOKS[RESET].name, !resets.is_empty(), HOOKS[RESET].detail));
    push_files(&mut out, &resets, &HOOKS[RESET], &repo);
    out.push(said(
        "legacy-mcp-inject.js is NO LONGER wired (the gate covers MCP \u{2014} otherwise double injection)",
        !commands.iter().any(|c| has(c, "legacy-mcp-inject")),
        "legacy-mcp-inject.js still wired in settings.json: MCP docs injected TWICE (gate + legacy).",
    ));
    let event = after_event();
    let hooks = if truthy(settings) && truthy(settings.field("hooks")) { settings.field("hooks").clone() } else { object(vec![]) };
    let gate = gate_of(declarations(&without_after(settings, &hooks, &event)));
    let mut after_only = JsObject::new();
    after_only.insert(JsStr::from(event.as_str()), hooks.field(&event).clone());
    let after_gate = gate_of(declarations(&JsValue::Object(after_only)));
    out.push(said(
        "the GATE (doc-inject.js) is wired \u{2014} otherwise NO doc is injected at all",
        !gate.is_empty(),
        "doc-inject.js missing from settings.json: since the merge, IT is what injects ALL docs. Silent death.",
    ));
    frame_coherence(&mut out, &gate, input.field("wantedFrames"), "", "frames")?;
    let wanted_after = match input.field("wantedAfterFrames") {
        JsValue::Undefined => JsValue::Null,
        v => v.clone(),
    };
    if !after_gate.is_empty() && matches!(wanted_after, JsValue::Null) {
        out.push(said(
            "the moment after the tool answered is wired only when switched on",
            false,
            &format!("settings.json wires {} declaration(s) after the tool answered while ctxroute-config.json switches that moment OFF (afterFrames absent or 0): every tool call still pays them. Regenerate the wiring (tools/wiring-generate.js).", after_gate.len()),
        ));
    }
    if !after_gate.is_empty() {
        frame_coherence(&mut out, &after_gate, &wanted_after, " (after the tool answered)", "afterFrames")?;
    } else if !matches!(wanted_after, JsValue::Null) {
        out.push(said(
            &format!("the wiring honours the declared bandwidth (afterFrames: {})", text(&wanted_after)),
            false,
            &format!("ctxroute-config.json asks for {} frame(s) after the tool answered, settings.json wires NONE: every doc waiting for an answer (`response`) is never delivered. Regenerate the wiring (tools/wiring-generate.js).", text(&wanted_after)),
        ));
    }
    let all_gate: Vec<JsStr> = gate.iter().chain(after_gate.iter()).cloned().collect();
    push_files(&mut out, &all_gate, &GATE, &repo);
    for hook in &HOOKS[SESSION..] {
        let decls = decls_for(&commands, hook);
        out.push(said(hook.name, !decls.is_empty(), hook.detail));
        if hook.file {
            push_files(&mut out, &decls, hook, &repo);
        }
    }
    lane_coherence(&mut out, input, &commands, &all_gate);
    Ok(JsValue::Array(out))
}

fn frame_coherence(out: &mut Vec<JsValue>, gate: &[JsStr], wanted: &JsValue, suffix: &str, key: &str) -> Result<(), String> {
    let mut unique: Vec<f64> = Vec::new();
    for c in gate {
        let n = coord(c, "frames").unwrap_or(1.0);
        if !unique.contains(&n) {
            unique.push(n);
        }
    }
    let listed: Vec<String> = unique.iter().map(|x| num(*x)).collect();
    out.push(said(
        &format!("every gate declaration announces the SAME number of frames{suffix}"),
        unique.len() == 1,
        &format!("Divergent --frames values in settings.json: {}. The processes would split the content differently: the frames would no longer re-assemble.", listed.join(", ")),
    ));
    let expected = if unique.len() == 1 { unique[0] } else { gate.len() as f64 };
    let count = gate.len() as f64;
    out.push(said(
        &format!("there are exactly as many declarations as announced frames{suffix}"),
        count == expected,
        &format!("{} declaration(s) of doc-inject.js for --frames {}. Each frame is carried by ONE process: {} are missing, so that content will NEVER leave this gesture.", gate.len(), num(expected), num(expected - count)),
    ));
    if !matches!(wanted, JsValue::Null) {
        let w = text(wanted);
        let equal = matches!(wanted, JsValue::Number(x) if *x == expected && *x == count);
        out.push(said(
            &format!("the wiring honours the declared bandwidth ({key}: {w})"),
            equal,
            &format!("ctxroute-config.json asks for {w} frame(s), settings.json wires {} (--frames {}). The harness obeys settings.json: the REAL capacity is {}, not {w}. Realign the two \u{2014} this is exactly the silent divergence of 2026-08-05.", gate.len(), num(expected), gate.len()),
        ));
    }
    if expected > f64::from(u32::MAX) {
        return Err("Invalid array length".into());
    }
    let mut indices: Vec<f64> = gate.iter().map(|c| coord(c, "frame").unwrap_or(0.0)).collect();
    indices.sort_by(f64::total_cmp);
    let ones: Vec<f64> = (1..=expected as u64).map(|i| i as f64).collect();
    let show = |l: &[f64]| l.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", ");
    out.push(said(
        &format!("the frame indices cover 1..N, with no gap and no duplicate{suffix}"),
        indices == ones,
        &format!("Declared --frame indices: [{}] instead of [{}]. A missing index = a frame never emitted; a duplicated index = content delivered twice. Both are SILENT.", show(&indices), show(&ones)),
    ));
    Ok(())
}

fn push_files(out: &mut Vec<JsValue>, decls: &[JsStr], hook: &Hook, repo: &str) {
    for c in decls {
        let Some(file) = file_path(c, hook.base) else { continue };
        let f = file.to_utf8_lossy();
        out.push(object(vec![
            ("kind", s("file")),
            ("base", s(hook.base)),
            ("file", JsValue::String(file)),
            ("existsName", s(&format!("the wired file exists: {}", hook.base))),
            ("absentDetail", s(&hook.absent_of(&f))),
            ("copyName", s(&format!("the wired {} really is THIS repo: {}", hook.label, hook.base))),
            ("copyDetail", s(&hook.copy_of(&f, repo))),
        ]));
    }
}

/// `/([A-Za-z0-9_.-]+\.js)/`: the first file name ending in `.js`.
fn script_name(c: &JsStr) -> Option<JsStr> {
    let t = c.units();
    let word = |u: u16| u < 128 && ((u as u8).is_ascii_alphanumeric() || b"_.-".contains(&(u as u8)));
    let ext: Vec<u16> = ".js".encode_utf16().collect();
    let mut i = 0;
    while i < t.len() {
        let run = t[i..].iter().take_while(|u| word(**u)).count();
        if run == 0 {
            i += 1;
            continue;
        }
        if let Some(end) = (4..=run).rev().find(|e| t[i..i + e].ends_with(&ext)) {
            return Some(JsStr::from_units(t[i..i + end].to_vec()));
        }
        i += run;
    }
    None
}

fn lane_coherence(out: &mut Vec<JsValue>, input: &JsValue, commands: &[JsStr], gate: &[JsStr]) {
    let flag = input.field("laneFlag").as_str().filter(|f| !f.is_empty()).cloned();
    let consumers = input.field("consumers").items();
    let gate_file = s(GATE_FILE);
    let peers: Vec<&JsValue> = consumers.iter().filter(|f| !ctxroute_jsops::strict_equals(f, &gate_file)).collect();
    let peer_count = peers.iter().fold(Vec::<&JsValue>::new(), |mut acc, p| {
        if !acc.iter().any(|q| ctxroute_jsops::same_value_zero(q, p)) {
            acc.push(p);
        }
        acc
    });
    let mut lanes: Vec<(JsStr, bool)> = Vec::new();
    for c in commands {
        let Some(name) = script_name(c) else { continue };
        if !peers.iter().any(|p| p.as_str() == Some(&name)) {
            continue;
        }
        let reached = flag.as_ref().is_some_and(|f| c.includes(f));
        match lanes.iter_mut().find(|(n, _)| *n == name) {
            Some((_, v)) => *v = *v && reached,
            None => lanes.push((name, reached)),
        }
    }
    let names = |want: bool| lanes.iter().filter(|(_, v)| *v == want).map(|(n, _)| n.to_utf8_lossy()).collect::<Vec<_>>();
    let (disk, daemon) = (names(false), names(true));
    let has_gate = includes(consumers, &gate_file);
    let flag_text = flag.as_ref().map(JsStr::to_utf8_lossy);
    out.push(said(
        "the lane-coherence check has something to judge (flag read, consumers derived, gate declared)",
        flag.is_some() && has_gate && !peer_count.is_empty() && !gate.is_empty(),
        &format!(
            "Lane coherence UNMEASURABLE: LANE_FLAG {}, {} consumer(s) derived from src/hooks/ (gate {}), {} gate declaration(s) in settings.json. A check that examines nothing is not a check that passes.",
            flag_text.as_ref().map_or("unreadable from src/client-core.js".to_string(), |f| format!("= {f}")),
            consumers.len(),
            if has_gate { "found" } else { "MISSING" },
            gate.len()
        ),
    ));
    let on_daemon = gate.iter().any(|c| starts_with_url(c) || flag.as_ref().is_some_and(|f| c.includes(f)));
    let shown_flag = if truthy(input.field("laneFlag")) { text(input.field("laneFlag")) } else { "--client".into() };
    let daemon_side: Vec<String> = std::iter::once(GATE_FILE.to_string()).chain(daemon).collect();
    out.push(said(
        "every consumer of the injection state reaches the SAME authority (no split brain)",
        !on_daemon || disk.is_empty(),
        &format!(
            "SPLIT BRAIN in settings.json. On the DAEMON: {}. On the DISK (no {shown_flag}): {}. The gate records its deliveries in the daemon's RAM while those peers read and erase the state FILES: TWO MEMORIES. MEASURED COST: after a compaction the reset wipes a disk the daemon never reads, so skills and `once` documents NEVER come back \u{2014} no error, no badge, no red anywhere. FIX: add `{shown_flag}` to the declaration of each consumer listed on the disk side, or take the gate back off the daemon lane. All the consumers, or none \u{2014} a shared state migrates for ALL of them or for NONE.",
            daemon_side.join(", "),
            disk.join(", ")
        ),
    ));
}

/// `/^\s*"url"/`.
fn starts_with_url(c: &JsStr) -> bool {
    let t = c.units();
    let lead = t.iter().take_while(|u| ctxroute_jstext::is_js_whitespace(**u)).count();
    t[lead..].starts_with(&"\"url\"".encode_utf16().collect::<Vec<u16>>())
}

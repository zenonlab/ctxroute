//! The plan (port of `plan` in `src/wiring-plan.js`): manifest + machine facts -> the exact
//! declarations, deterministic (same inputs => byte-identical output). The bound comes from the
//! manifest for every framed consumer, the frame coordinates are computed ONCE and each
//! transport only renders them, and an http lane on the files state lane is refused (split brain).

use std::collections::HashSet;

use ctxroute_jsops::{includes, is_integer};
use ctxroute_jsvalue::{JsStr, JsValue};

use crate::coords::{as_argv, as_query};
use crate::js::{has_own, is_objectish, keys, manifest_fail, n, non_empty, s, text, js};
use crate::manifest::{AFTER_BANDWIDTH, GATE_BOUND_PATH, KNOWN_LANES, SETTINGS_PLACEHOLDER, check_module, gate_bound, gate_transport, known_events};
use ctxroute_jsvalue::{object};
use ctxroute_jsvalue::quote;

/// The last path segment of the root: the default status line of an http frame.
pub fn token_of(root: &JsStr) -> JsStr {
    root.slice(root.last_index_of(&"/".into()) + 1, None)
}

fn int_at_least(v: &JsValue, min: f64) -> Option<f64> {
    v.as_f64().filter(|x| is_integer(v) && *x >= min)
}

struct Machine<'a> {
    root: JsStr,
    frames: f64,
    after: &'a JsValue,
    host: &'a JsValue,
    port: &'a JsValue,
    route: &'a JsValue,
    lane_flag: JsStr,
    state_consumers: &'a [JsValue],
    settings_path: JsStr,
    endpoints: Vec<JsValue>,
    opt_ins: JsValue,
    /// The shipped binary's path (forward slashes), when the machine supplies one: commands are
    /// then `{program} {words}{tail}` (`crate::programs`). Absent, the Node form
    /// `node {root}/{module}{tail}` stays, which keeps the pure differentials byte-equal to Node.
    program: Option<String>,
}

fn machine_of(machine: &JsValue) -> Result<Machine<'_>, String> {
    let m = |k| machine.field(k);
    let endpoints = match m("endpoints").as_array() {
        Some(list) if !list.is_empty() => list.to_vec(),
        _ => vec![object(vec![("host", m("host").clone()), ("port", m("port").clone())])],
    };
    let Some(root) = non_empty(m("root")).cloned() else { return manifest_fail("no repository root supplied") };
    let Some(frames) = int_at_least(m("frames"), 1.0) else { return manifest_fail(format!("`frames` must be an integer >= 1, got {}", quote(m("frames")))) };
    let Some(lane_flag) = non_empty(m("laneFlag")).cloned() else { return manifest_fail("the lane flag could not be read from src/client-core.js") };
    let Some(state_consumers) = m("stateConsumers").as_array() else { return manifest_fail("the state-consumer set was not derived") };
    let Some(settings_path) = non_empty(m("settingsPath")).cloned() else { return manifest_fail("no settings path supplied") };
    let opt_ins = if ctxroute_jsops::truthy(m("optIns")) { m("optIns").clone() } else { object(vec![]) };
    // WARNING: present-but-unusable is a NAMED REFUSAL, never a silent fall back to the Node
    // form: a wiring that quietly spawns `node` on a machine without it runs nothing.
    let program = match m("program") {
        JsValue::Undefined => None,
        JsValue::String(p) => {
            let p = p.to_utf8_lossy();
            crate::programs::check_program(&p)?;
            Some(p)
        }
        other => return manifest_fail(format!("the binary path must be a string, got {}", quote(other))),
    };
    Ok(Machine { root, frames, after: m("afterFrames"), host: m("host"), port: m("port"), route: m("routePath"), lane_flag, state_consumers, settings_path, endpoints, opt_ins, program })
}

const ADDRESS_ONCE: &str = "and read by BOTH the daemon that binds it and this generator, so no manifest ever re-types it";

fn check_http(mc: &Machine, client_lane: bool, lane: &JsValue) -> Result<(), String> {
    if non_empty(mc.host).is_none() {
        return manifest_fail(format!("the daemon's host must be a non-empty string, got {} \u{2014} it is DECLARED ONCE (`http.host` in ctxroute-config.json) {ADDRESS_ONCE}", quote(mc.host)));
    }
    if !mc.port.as_f64().is_some_and(|p| is_integer(mc.port) && (1.0..=65535.0).contains(&p)) {
        return manifest_fail(format!("the daemon's port must be an integer in 1..65535, got {} \u{2014} it is DECLARED ONCE (`http.port` in ctxroute-config.json) {ADDRESS_ONCE}", quote(mc.port)));
    }
    if !mc.route.as_str().is_some_and(|r| r.starts_with(&"/".into())) {
        return manifest_fail(format!(
            "the gate's route must start with `/`, got {} \u{2014} it is DECLARED ONCE (`src/protocol-routes-pure.js`) and read by BOTH the daemon that serves it and this generator, so no manifest ever re-types it",
            quote(mc.route)
        ));
    }
    if text(mc.route).contains(['?', '#']) {
        return manifest_fail(format!("the gate's route must carry no query and no fragment, got {} \u{2014} the query is where the frame coordinates travel", quote(mc.route)));
    }
    if !client_lane {
        return manifest_fail(format!(
            "`transport.kind: \"http\"` with `stateLane: {}` is a SPLIT BRAIN: the frames would record their deliveries in the daemon's memory while their peers read and erase the state files \u{2014} two memories, no error and nothing red, which is the 2026-08-22 production defect generated on purpose",
            quote(lane)
        ));
    }
    Ok(())
}

fn str_is(v: &JsValue, word: &str) -> bool {
    v.as_str().is_some_and(|t| *t == JsStr::from(word))
}

/// The declarations, in manifest order, each consumer expanded to its frames.
pub fn plan(manifest: &JsValue, machine: &JsValue) -> Result<Vec<JsValue>, String> {
    if !is_objectish(manifest) {
        return manifest_fail("unreadable manifest");
    }
    let mc = machine_of(machine)?;
    let lane = manifest.field("stateLane");
    if !KNOWN_LANES.iter().any(|l| str_is(lane, l)) {
        return manifest_fail(format!("`stateLane` must be one of {}, got {}", KNOWN_LANES.join(" | "), quote(lane)));
    }
    let consumers = match manifest.field("consumers").as_array() {
        Some(list) if !list.is_empty() => list,
        _ => return manifest_fail("`consumers` is empty \u{2014} an empty manifest generates an empty wiring, which agrees with a settings.json where the framework is absent"),
    };
    let bound = gate_bound(manifest)?;
    let transport = gate_transport(manifest)?;
    let client_lane = str_is(lane, "client");
    let on_http_kind = str_is(transport.field("kind"), "http");
    if on_http_kind {
        check_http(&mc, client_lane, lane)?;
    }
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for spec in consumers {
        if !is_objectish(spec) {
            return manifest_fail("a consumer is not an object");
        }
        let module = check_module(spec)?;
        let m = module.to_utf8_lossy();
        let event = spec.field("event");
        if !seen.insert(format!("{m}@{}", text(event))) {
            return manifest_fail(format!("`{m}` is declared twice on {} \u{2014} a duplicate declaration means the hook runs twice per event", quote(event)));
        }
        if !known_events().iter().any(|e| str_is(event, e)) {
            return manifest_fail(format!("`{m}`: unknown event {}", quote(event)));
        }
        let matcher = match spec.field("matcher") {
            JsValue::Undefined => JsValue::Null,
            other => other.clone(),
        };
        if !matches!(matcher, JsValue::Null) && non_empty(&matcher).is_none() {
            return manifest_fail(format!("`{m}`: `matcher` is a non-empty string or null"));
        }
        let args: Vec<JsValue> = match spec.field("args") {
            JsValue::Undefined => Vec::new(),
            JsValue::Array(a) if a.iter().all(|x| non_empty(x).is_some()) => a.clone(),
            _ => return manifest_fail(format!("`{m}`: `args` is a list of non-empty strings")),
        };
        let base = module.slice(module.last_index_of(&"/".into()) + 1, None);
        let lane_args: Vec<String> = if client_lane && includes(mc.state_consumers, &js(base)) { vec![mc.lane_flag.to_utf8_lossy()] } else { Vec::new() };
        let resolved: Vec<String> = args.iter().map(|a| if str_is(a, SETTINGS_PLACEHOLDER) { mc.settings_path.to_utf8_lossy() } else { text(a) }).collect();
        if let Some(a) = resolved.iter().find(|a| a.contains('{') && a.contains('}')) {
            return manifest_fail(format!("`{m}`: unknown placeholder in argument {}", quote(&s(a))));
        }
        let framed = spec.field("framed");
        let after_mode = str_is(framed, AFTER_BANDWIDTH);
        if !matches!(framed, JsValue::Undefined | JsValue::Bool(_)) && !after_mode {
            return manifest_fail(format!("`{m}`: `framed` is true, false or {}", quote(&s(AFTER_BANDWIDTH))));
        }
        if after_mode && (matches!(mc.after, JsValue::Undefined | JsValue::Null) || matches!(mc.after, JsValue::Number(x) if *x == 0.0)) {
            continue;
        }
        let opt_in = spec.field("optIn");
        if !matches!(opt_in, JsValue::Undefined) {
            if opt_in.as_str().is_none() || !has_own(&mc.opt_ins, opt_in) {
                let known: Vec<String> = keys(&mc.opt_ins).iter().map(JsStr::to_utf8_lossy).collect();
                let known = if known.is_empty() { "(none)".to_string() } else { known.join(", ") };
                return manifest_fail(format!("`{m}`: unknown `optIn` {} \u{2014} known options: {known}", quote(opt_in)));
            }
            if !matches!(crate::js::field_at(&mc.opt_ins, opt_in), JsValue::Bool(true)) {
                continue;
            }
        }
        let after = if after_mode {
            match int_at_least(mc.after, 1.0) {
                Some(a) => a,
                None => return manifest_fail(format!(
                    "`{m}` is framed on `{AFTER_BANDWIDTH}`, which must be 0 (off) or an integer >= 1, got {} \u{2014} a guessed count silently changes what the moment after the answer can deliver",
                    quote(mc.after)
                )),
            }
        } else {
            0.0
        };
        let is_framed = matches!(framed, JsValue::Bool(true)) || after_mode;
        let bandwidth = if after_mode { after } else { mc.frames } as usize;
        let copies = if is_framed { bandwidth } else { 1 };
        let timeout = spec.field("timeout");
        if is_framed {
            if !matches!(timeout, JsValue::Undefined) {
                return manifest_fail(format!("`{m}`: a framed consumer must NOT declare its own `timeout` \u{2014} its bound is `{GATE_BOUND_PATH}`, and two places for one number is the divergence this manifest exists to remove"));
            }
        } else if int_at_least(timeout, 1.0).is_none() {
            return manifest_fail(format!("`{m}`: `timeout` must be an integer >= 1 \u{2014} an undeclared bound is inherited from the harness in silence, and that silence is what kept sixteen hand-written copies invisible"));
        }
        let on_http = is_framed && on_http_kind;
        if on_http && !args.is_empty() {
            return manifest_fail(format!(
                "`{m}`: a framed consumer on the `http` transport cannot carry `args` ({}) \u{2014} a URL has no argv, so those arguments would be silently DROPPED from the wiring",
                quote(&JsValue::Array(args.clone()))
            ));
        }
        let status = transport.field("statusMessage");
        for k in 1..=copies {
            if on_http {
                let end = &mc.endpoints[(k - 1) % mc.endpoints.len()];
                let url = format!("http://{}:{}{}?{}", text(end.field("host")), text(end.field("port")), text(mc.route), as_query(k, bandwidth));
                let line = if matches!(status, JsValue::Undefined) { js(token_of(&mc.root)) } else { status.clone() };
                out.push(object(vec![("event", event.clone()), ("matcher", matcher.clone()), ("type", s("http")), ("url", s(&url)), ("timeout", n(bound)), ("statusMessage", line)]));
                continue;
            }
            let mut argv: Vec<String> = lane_args.iter().chain(resolved.iter()).cloned().collect();
            if is_framed {
                argv.extend(as_argv(k, bandwidth));
            }
            let tail = if argv.is_empty() { String::new() } else { format!(" {}", argv.join(" ")) };
            let command = match &mc.program {
                Some(program) => format!("{program} {}{tail}", crate::programs::words_of(&m)?),
                None => format!("node {}/{m}{tail}", mc.root.to_utf8_lossy()),
            };
            let mut fields = vec![("event", event.clone()), ("matcher", matcher.clone()), ("type", s("command")), ("command", s(&command)), ("timeout", if is_framed { n(bound) } else { timeout.clone() })];
            if is_framed && !matches!(status, JsValue::Undefined) {
                fields.push(("statusMessage", status.clone()));
            }
            out.push(object(fields));
        }
    }
    Ok(out)
}

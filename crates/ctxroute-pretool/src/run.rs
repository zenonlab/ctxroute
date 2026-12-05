//! The PreToolUse body (port of `src/pretool-core.js`): collect, decide under the injection
//! lock, emit through the queue, compose the badge ONCE, hand the shell `(decision, fullDoc,
//! systemMessage)`. The shells keep only their output dialect.
//! WARNING: the plan of an invocation is MEMOISED (`plan-<scope>--inv-<id>`): frames 2..N replay
//! the split frame 1 decided, so a second `decide` never consumes the `once` docs twice.
//! WARNING: the lock-less path (lock unavailable) NEVER refuses and never writes: it delivers
//! what needs no memory and COUNTS what it withheld, announced once (a notice never decides).
//! WARNING: fail-open: any failure is said in the hooks journal and the shell emits nothing.

use ctxroute_adapters::{ADAPTERS, Acc, MessageCtx, collect_all, load_config};
use ctxroute_budget::{Plan, Segment};
use ctxroute_journal::{ErrorInfo, WriteOpts};
use ctxroute_jsops::{prop, to_js_string, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};
use ctxroute_store::resolve::{Resolved, doc_lock_dir};

pub use crate::options::*;
use crate::emission;
use crate::meter::{self, MeterRead};

/// `budgetFor(config, options)`: the harness's capacity, capped by `budgetInjection`.
pub fn budget_for(config: &JsValue, declared: Option<f64>) -> f64 {
    let of_harness = match declared {
        Some(b) if b == f64::INFINITY || (b.is_finite() && b > 0.0) => b,
        _ => ctxroute_budget::DEFAULT_BUDGET,
    };
    match if truthy(config) { prop(config, &"budgetInjection".into()) } else { JsValue::Undefined } {
        JsValue::Number(c) if c.is_finite() && c > 0.0 => of_harness.min(c),
        _ => of_harness,
    }
}

fn is_integer(n: Option<f64>) -> Option<f64> {
    n.filter(|x| x.is_finite() && x.fract() == 0.0)
}

/// What one decision produced, cached or fresh.
struct Res {
    segments: Vec<Segment>,
    decision: JsValue,
    frames: Vec<Plan>,
    filtered_out: JsValue,
    category_out: JsValue,
    withheld: Option<f64>,
}

/// `run(data, emit, options)`. `emit(decision, fullDoc, systemMessage)` is the shell's dialect.
pub fn run(io: &mut Io, data: &JsValue, emit: &mut dyn FnMut(&JsValue, &JsStr, &JsStr), o: &Options) {
    if let Err(e) = body(io, data, emit, o) {
        io.collect.writer.hook_error("pretool-core", &e);
    }
}

fn failure(message: String) -> ErrorInfo {
    ErrorInfo { error: message, code: None, at: None }
}

fn body(io: &mut Io, data: &JsValue, emit: &mut dyn FnMut(&JsValue, &JsStr, &JsStr), o: &Options) -> Result<(), ErrorInfo> {
    // `data.tool_name` throws only on null or undefined; any other value reads as an empty one.
    if matches!(data, JsValue::Null | JsValue::Undefined) {
        let what = if *data == JsValue::Null { "null" } else { "undefined" };
        return Err(failure(format!("Cannot read properties of {what} (reading 'tool_name')")));
    }
    let st = io.store;
    let field = |k: &str| prop(data, &k.into());
    let tool_name = Some(field("tool_name")).filter(truthy).unwrap_or_else(|| JsValue::from(""));
    let tool_input = Some(field("tool_input")).filter(truthy).unwrap_or_else(|| JsValue::Object(JsObject::new()));
    let session = JsValue::String(ctxroute_lib::scope_id(&field("session_id"), &field("agent_id")));
    let parent = truthy(&field("agent_id")).then(|| JsValue::String(ctxroute_lib::scope_id(&field("session_id"), &JsValue::Undefined)));
    let config = load_config(io.collect.host);
    if !ctxroute_lib::is_framework_enabled(&config) {
        return Ok(());
    }
    let after = o.after.clone().filter(|a| matches!(a, JsValue::Object(_) | JsValue::Array(_)));
    let facts_from = |st: &Resolved| {
        let mut declared = ctxroute_category::categories_of(&st.load_state(CATEGORY_PREFIX, &session));
        if declared.is_empty() {
            if let Some(p) = &parent {
                declared = ctxroute_category::categories_of(&st.load_state(CATEGORY_PREFIX, p));
            }
        }
        ctxroute_category::context_facts(&declared.into_iter().map(JsValue::String).collect::<Vec<_>>(), data, o.identity.as_ref())
    };
    let payload = object(vec![("toolName", tool_name.clone()), ("toolInput", tool_input), ("cwd", field("cwd")), ("after", after.clone().unwrap_or(JsValue::Undefined))]);
    let acc = match o.collect {
        Some(memo) => memo(&mut || collect_all(&mut io.collect, &config, &payload))?,
        None => collect_all(&mut io.collect, &config, &payload)?,
    };
    let decls = JsValue::Object(acc.decls.clone());
    let owners = JsValue::Object(acc.owner.clone());
    let labels = JsValue::Object(acc.labels.clone());
    let source_of = |d: &JsStr| prop(&owners, d);
    let decl_of = |d: &JsStr| prop(&decls, d);

    let mut turn_count = 0.0;
    if acc.matched.iter().any(|d| ctxroute_gate::resolve_setting("driftUnit", &config, &decl_of(d), &source_of(d)) == JsValue::from("turn")) {
        if let Some(t) = is_integer(prop(&st.load_state(TURN_PREFIX, &session), &"turns".into()).as_f64()) {
            turn_count = t;
        }
    }
    let size_of = |d: &JsStr| acc.bodies.get(d).and_then(JsValue::as_str).map_or(0.0, |b| b.len() as f64);
    let label_of = |d: &JsStr| acc.labels.get(d).map(|l| to_js_string(l).to_utf8_lossy());
    // WARNING: ARMED BY A VOLUME WORD ANYWHERE (config, any doc of either corpus), never by the
    // docs this action collected: a skill or an MCP doc declaring one arms the count too.
    let meter_on = after.is_none() && ctxroute_adapters::volume_watched(&mut io.collect, &config)?;
    let read_meter = |st: &Resolved| meter_on.then(|| meter::read(st, &session, o.chars_per_token));
    let segments_for = |docs: &[JsStr], meter: &Option<(ctxroute_cost::Reading, Vec<JsStr>)>| -> Vec<Segment> {
        let awake: Vec<JsStr> = meter.as_ref().map_or_else(Vec::new, |(_, a)| a.clone());
        let cost_line = match meter {
            Some((reading, _)) if !awake.is_empty() => {
                let rest: Vec<JsStr> = docs.iter().filter(|d| !awake.contains(d)).cloned().collect();
                format!("\n{}", ctxroute_cost::report(reading, &rest, size_of, label_of))
            }
            _ => String::new(),
        };
        let total = docs.len();
        docs.iter()
            .enumerate()
            .map(|(i, d)| {
                let body = acc.bodies.get(d).and_then(JsValue::as_str).map(|b| b.trim().to_utf8_lossy()).unwrap_or_default();
                let label = prop(&labels, d);
                let rank = if total < 2 { String::new() } else { format!(" [DOC {}/{}]", i + 1, total) };
                let line = if awake.contains(d) { cost_line.as_str() } else { "" };
                let text = format!("{body}{line}\n[source: {}]{rank}", to_js_string(&label).to_utf8_lossy());
                Segment::new(d.clone(), JsStr::from(text.as_str()), label)
            })
            .collect()
    };
    let budget_max = budget_for(&config, o.budget);
    let nb_declared = is_integer(o.nb_frames).filter(|n| *n >= 2.0).unwrap_or(1.0);
    let invocation = o.invocation_id.clone().unwrap_or_default();
    let fragmented = nb_declared >= 2.0 && !invocation.is_empty();
    let nb_frames = if fragmented { nb_declared } else { 1.0 };
    let index = if fragmented { is_integer(o.frame).filter(|f| *f >= 1.0).unwrap_or(1.0) } else { 1.0 };
    let lock_dir = doc_lock_dir(io.collect.host, &session).map_err(failure)?;
    let split = |segments: &[Segment]| match o.split {
        Some(memo) => memo(segments, budget_max, nb_frames),
        None => emission::split(segments, budget_max, nb_frames),
    };
    let writer = io.collect.writer;
    let tool_text = tool_name.clone();
    let log = |event: &str, fields: Vec<(&str, JsValue)>| {
        writer.write("hooks", event, &object(fields), &WriteOpts::default());
    };
    let decide = |st: &Resolved, meter: Option<&MeterRead>| {
        let state = st.load_state(STORE_PREFIX, &session);
        let facts = facts_from(st);
        let g = ctxroute_gate::Gesture { config: &config, decls: &decls, state: &state, turn_count: &JsValue::Number(turn_count), owners: &owners, tool: &tool_name, facts: Some(&facts), after: after.as_ref() };
        let m = meter.map(|read| ctxroute_gate::Meter { size: &size_of, session: read.session, window: read.window });
        ctxroute_gate::decide(&g, &acc.matched, m.as_ref())
    };
    let lock_opts = o.lock.as_ref().map_or_else(ctxroute_lock::Options::default, |l| ctxroute_lock::Options { timeout_ms: l.timeout_ms, unidentified_ms: l.unidentified_ms });

    let locked = st.with_lock(
        &lock_dir,
        || -> Res {
            let plan_key = JsValue::String(JsStr::from(format!("{}--inv-{}", to_js_string(&session).to_utf8_lossy(), invocation.to_utf8_lossy()).as_str()));
            let cache = if fragmented { st.load_state(PLAN_PREFIX, &plan_key) } else { JsValue::Object(JsObject::new()) };
            if let JsValue::Array(list) = prop(&cache, &"segments".into()) {
                let segments: Vec<Segment> = list.iter().map(Segment::from_value).collect();
                let or_empty = |k: &str| Some(prop(&cache, &k.into())).filter(truthy).unwrap_or_else(|| JsValue::Array(Vec::new()));
                return Res { frames: split(&segments), segments, decision: prop(&cache, &"decision".into()), filtered_out: or_empty("filteredOut"), category_out: or_empty("categoryOut"), withheld: None };
            }
            let meter = read_meter(st);
            let r = decide(st, meter.as_ref());
            if let Some(read) = &meter {
                meter::add(st, &session, read, ctxroute_cost::total(&r.inject, size_of));
            }
            if let Some((reading, awake)) = &r.meter {
                if ctxroute_cost::delivers(&r.inject, awake) {
                    log("cost-crossed", vec![("gesture", JsValue::Number(reading.gesture)), ("session", JsValue::Number(reading.session)), ("tool", tool_text.clone())]);
                }
            }
            // A doc decided under a new pressure tier (or back under none): once per doc and per
            // regime, because its state remembers the tier, written under THIS lock.
            for (doc, share) in &r.crossed {
                let tier = if *share == JsValue::Null { JsValue::from("none") } else { share.clone() };
                let at = meter.as_ref().map_or(0.0, |read| read.session);
                log("tier-crossed", vec![("doc", JsValue::String(doc.clone())), ("tier", tier), ("session", JsValue::Number(at)), ("tool", tool_text.clone())]);
            }
            let mut carried: Vec<Segment> = Vec::new();
            if let Some(pending) = o.pending {
                for item in pending().items() {
                    let Some(id) = prop(item, &"invocationId".into()).as_str().cloned().filter(|s| !s.is_empty()) else { continue };
                    let key = JsValue::String(JsStr::from(format!("{}--inv-{}", to_js_string(&session).to_utf8_lossy(), id.to_utf8_lossy()).as_str()));
                    let owed = prop(&st.load_state(PLAN_PREFIX, &key), &"segments".into());
                    let JsValue::Array(owed) = owed else { continue };
                    let frames = split(&owed.iter().map(Segment::from_value).collect::<Vec<_>>());
                    let frames_value = JsValue::Array(frames.iter().map(Plan::to_value).collect());
                    carried.extend(ctxroute_invocations::unserved(&frames_value, &prop(item, &"served".into())).iter().map(Segment::from_value));
                    if let Some(f) = o.on_harvested {
                        f(&id);
                    }
                }
            }
            let fresh = segments_for(&r.inject, &r.meter);
            let em = emission::emit(&fresh, budget_max, nb_frames, index, &session, st, &carried);
            if r.changed {
                st.save_state(STORE_PREFIX, &session, &JsValue::Object(r.state.clone()));
            }
            if fragmented {
                let segs = JsValue::Array(em.segments.iter().map(Segment::to_value).collect());
                st.save_state(PLAN_PREFIX, &plan_key, &object(vec![("segments", segs), ("decision", JsValue::from(r.decision)), ("filteredOut", JsValue::texts(&r.filtered_out)), ("categoryOut", JsValue::texts(&r.category_out))]));
            }
            Res { segments: em.segments, decision: JsValue::from(r.decision), frames: em.frames, filtered_out: JsValue::texts(&r.filtered_out), category_out: JsValue::texts(&r.category_out), withheld: None }
        },
        &lock_opts,
    );
    let res = match locked {
        Some(r) => r,
        None => {
            // No writable state: decide on the known state, deliver only what needs no memory,
            // and COUNT what was withheld.
            let lockless_meter = read_meter(st);
            let r = decide(st, lockless_meter.as_ref());
            // WARNING: WHAT THIS PATH DELIVERS IS COUNTED TOO (a reading that can only be LOW keeps a
            // pressure tier asleep while the context fills); THE COUNT ONLY is written here, and a
            // second refusal of the lock is a NAMED LOSS (`cost-lost`), never a silence.
            if lockless_meter.is_some() {
                let chars = ctxroute_cost::total(&r.inject_lockless, size_of);
                if !meter::add_locked(st, &lock_dir, &session, chars, &lock_opts) {
                    log("cost-lost", vec![("chars", JsValue::Number(chars)), ("tool", tool_text.clone())]);
                }
            }
            let segments = segments_for(&r.inject_lockless, &r.meter);
            Res { frames: split(&segments), segments, decision: JsValue::from(r.decision_lockless), filtered_out: JsValue::texts(&r.filtered_out), category_out: JsValue::texts(&r.category_out), withheld: Some((r.inject.len() - r.inject_lockless.len()) as f64) }
        }
    };
    finish(&acc, &config, &res, index, nb_frames, emit)
}

/// The notice, the badge and the one call to the shell.
fn finish(acc: &Acc, config: &JsValue, res: &Res, index: f64, nb_frames: f64, emit: &mut dyn FnMut(&JsValue, &JsStr, &JsStr)) -> Result<(), ErrorInfo> {
    let kept = res.withheld.unwrap_or(0.0);
    let notice = if kept > 0.0 && index == 1.0 && ctxroute_lib::should_show_notification(config) {
        format!("\u{26a0}\u{fe0f} ctxroute: {kept} doc(s) WITHHELD this action \u{2014} no writable state, so session-scoped documents would have been delivered without being recorded. They arrive at the next action.")
    } else {
        String::new()
    };
    let none = JsValue::from("none");
    let notice_js = JsStr::from(notice.as_str());
    if res.segments.is_empty() {
        if !notice.is_empty() {
            emit(&none, &JsStr::new(), &notice_js);
        }
        return Ok(());
    }
    let plan = (index >= 1.0 && index <= res.frames.len() as f64).then(|| &res.frames[index as usize - 1]);
    let Some(plan) = plan.filter(|p| !p.text.is_empty()) else {
        if !notice.is_empty() {
            emit(&none, &JsStr::new(), &notice_js);
        }
        return Ok(());
    };
    let full_doc = plan.text.clone();
    let emitted = JsValue::texts(&plan.emitted);
    let ctx = MessageCtx { full_doc: JsValue::String(full_doc.clone()), config: config.clone(), emitted: emitted.clone(), acc };
    let mut bases: Vec<JsStr> = Vec::new();
    for e in &plan.emitted {
        let b = ctxroute_budget::base_id(e);
        if !bases.contains(&b) {
            bases.push(b);
        }
    }
    let mut msgs: Vec<String> = Vec::new();
    for a in ADAPTERS {
        let injected: Vec<JsStr> = bases.iter().filter(|d| acc.owner.get(d) == Some(&JsValue::from(a.id()))).cloned().collect();
        if injected.is_empty() {
            continue;
        }
        let m = a.message(&injected, &ctx)?;
        if !m.is_empty() {
            msgs.push(m.to_utf8_lossy());
        }
    }
    let badge = msgs.join(" \u{b7} ");
    let mut alarm = String::new();
    if !plan.deferred.is_empty() {
        let mut docs: Vec<JsStr> = Vec::new();
        for s in &plan.deferred {
            let b = ctxroute_budget::base_id(&s.id);
            if !docs.contains(&b) {
                docs.push(b);
            }
        }
        alarm = format!(" \u{b7} \u{26a0}\u{fe0f} {} doc(s) DEFERRED to the next action \u{2014} capacity exceeded ({} frame(s)). Increase \"frames\" in ctxroute-config.json.", docs.len(), nb_frames);
    }
    let count = |v: &JsValue| v.as_array().map_or(0, <[JsValue]>::len);
    let filter = if count(&res.filtered_out) > 0 && index == 1.0 { format!(" \u{b7} \u{1f6ab} {} doc(s) excluded by filterMode/filterList", count(&res.filtered_out)) } else { String::new() };
    let category = if count(&res.category_out) > 0 && index == 1.0 { format!(" \u{b7} \u{1f3f7}\u{fe0f} {} doc(s) excluded by category", count(&res.category_out)) } else { String::new() };
    let suffix = if badge.is_empty() {
        String::new()
    } else {
        let chunk = ctxroute_budget::chunk_suffix(emitted.items()).to_utf8_lossy();
        format!("{badge}{chunk}{alarm}{filter}{category}")
    };
    let message = ctxroute_lib::join_system_message(&JsValue::from(suffix.as_str()), &JsValue::from(notice.as_str()));
    emit(&res.decision, &full_doc, &message);
    Ok(())
}

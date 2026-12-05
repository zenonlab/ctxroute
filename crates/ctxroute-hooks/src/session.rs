//! The session gate (port of `src/hooks/session-inject.js`): every context that STARTS (start,
//! resume, after a compaction, a sub-agent's start) receives the `session` corpus, through the
//! SAME emission layer as the tool gate, so what does not fit one answer waits in the agent's
//! queue and leaves with its first tool call.
//! WARNING: no cadence here: the session docs are always delivered; only `category` (identity
//! words only, nothing is declared yet when a context starts) may keep one out.
//! WARNING: the answer's event name is the payload's own `hook_event_name` (SessionStart,
//! PostCompact, SubagentStart), `SessionStart` when absent: one shell for every start event.
//! WARNING: on the client lane the owner emits; an owner that cannot answer degrades to the pure
//! split of the fresh docs (queue untouched), as does a busy lock on the spawn lane.

use ctxroute_budget::{Plan, Segment};
use ctxroute_category::Identity;
use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object, quote};
use ctxroute_journal::{ErrorInfo, WriteOpts, Writer};
use ctxroute_paths::runtime::Host;
use ctxroute_pretool::emission;
use ctxroute_sources::session::{SOURCE_ID, session_docs};
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::{Resolved, doc_lock_dir};

use crate::client::client_lane;
use crate::state_client;

const HOOK: &str = "session-inject";

/// What the gate answers: the plan's text inside the harness envelope, or silence.
/// WARNING: Node reads `data.hook_event_name` only here, AFTER the emission wrote the queue: a
/// null payload therefore fails at this point, with the state already moved, and so must the port.
fn answer(data: &JsValue, plan: &JsValue) -> Result<Option<String>, ErrorInfo> {
    let text = prop(plan, &"text".into());
    if !truthy(plan) || text == JsValue::from("") {
        return Ok(None);
    }
    if matches!(data, JsValue::Null | JsValue::Undefined) {
        let what = if *data == JsValue::Null { "null" } else { "undefined" };
        return Err(ErrorInfo { error: format!("Cannot read properties of {what} (reading 'hook_event_name')"), code: None, at: None });
    }
    let event = prop(data, &"hook_event_name".into());
    let event = if event.as_str().is_some_and(|s| !s.is_empty()) { event } else { JsValue::from("SessionStart") };
    Ok(Some(quote(&object(vec![("hookSpecificOutput", object(vec![("hookEventName", event), ("additionalContext", text)]))]))))
}

fn first(plans: Vec<Plan>) -> JsValue {
    plans.into_iter().next().map_or(JsValue::Undefined, |p| p.to_value())
}

fn body(h: &Host, writer: &Writer, data: &JsValue) -> Result<Option<String>, ErrorInfo> {
    let fail = |error: String| ErrorInfo { error, code: None, at: None };
    let config = ctxroute_adapters::load_config(h);
    if !ctxroute_lib::is_framework_enabled(&config) {
        return Ok(None);
    }
    let identity = ctxroute_lib::declared_harness(&h.argv, ctxroute_profile::identity_value().as_object().expect("IDENTITY is an object")).and_then(|v| Identity::from_value(&v));
    let facts = ctxroute_category::context_facts(&[], data, identity.as_ref());
    let source = JsValue::from(SOURCE_ID);
    let admits = |decl: &JsObject| !ctxroute_gate::category_excluded_by(&config, &JsValue::Object(decl.clone()), &source, &facts);
    let dir = ctxroute_paths::runtime::session_docs_dir(h).map_err(fail)?.to_utf8_lossy();
    let corpus = ctxroute_corpus::Corpus::default().read_corpus(&dir, "session/").map_err(|e| ErrorInfo::from_io(&e, "scandir", &dir))?;
    let docs = session_docs(corpus.items(), Some(&admits));
    if docs.is_empty() {
        return Ok(None);
    }
    let fresh: Vec<Segment> = docs
        .iter()
        .map(|d| {
            let doc = ctxroute_jsops::to_js_string(&d.doc).to_utf8_lossy();
            let text = format!("{}\n[source: docs/{doc}]", d.body.to_utf8_lossy());
            Segment::new(JsStr::from(format!("session/{doc}").as_str()), JsStr::from(text.as_str()), JsValue::from(format!("docs/{doc}").as_str()))
        })
        .collect();
    let field = |k: &str| if matches!(data, JsValue::Null | JsValue::Undefined) { JsValue::Undefined } else { prop(data, &k.into()) };
    let scope = JsValue::String(ctxroute_lib::scope_id(&field("session_id"), &field("agent_id")));
    let budget_max = ctxroute_lib::declared_budget(&h.argv).unwrap_or(ctxroute_budget::DEFAULT_BUDGET);
    let disk = DiskStore { host: h, writer };
    let store = Resolved::Disk(&disk);
    let lock_dir = doc_lock_dir(h, &scope).map_err(fail)?;
    // WARNING: WHAT A CONTEXT RECEIVES WHEN IT STARTS IS PART OF ITS VOLUME: the words that read it
    // (`cost`, `gap`, `tiers`) measure "delivered since the last compaction", and these docs are
    // the first thing delivered after one. ONLY when a word reads the volume (nothing counted,
    // nothing written otherwise), on BOTH lanes, under the doc lock `cost-` is declared with (the
    // daemon writes `cost-` through to the same file); a count that cannot take it is a NAMED
    // loss in the journal (`cost-lost`), never a silence.
    let mut corpus = ctxroute_corpus::Corpus::default();
    if ctxroute_adapters::volume_watched(&mut ctxroute_adapters::Collect { host: h, corpus: &mut corpus, writer }, &config)? {
        let chars = docs.iter().fold(0.0, |n, d| n + d.body.len() as f64);
        if !ctxroute_pretool::meter::add_locked(&store, &lock_dir, &scope, chars, &ctxroute_lock::Options::default()) {
            writer.write("hooks", "cost-lost", &object(vec![("chars", JsValue::Number(chars)), ("tool", JsValue::from("session-start"))]), &WriteOpts::default());
        }
    }
    if let Some(lane) = client_lane(&h.argv) {
        let payload = object(vec![
            ("fresh", JsValue::Array(fresh.iter().map(Segment::to_value).collect())),
            ("budgetMax", if budget_max.is_finite() { JsValue::Number(budget_max) } else { JsValue::Null }),
            ("nbFrames", JsValue::Number(1.0)),
            ("index", JsValue::Number(1.0)),
            ("scopeId", scope),
        ]);
        let reply = state_client::request(h, ctxroute_profile::ROUTES.emit, &payload, lane.socket_path.as_deref()).map_err(fail)?;
        let plan = reply.response.as_ref().map(|r| prop(r, &"plan".into())).filter(truthy).unwrap_or_else(|| first(emission::split(&fresh, budget_max, 1.0)));
        return answer(data, &plan);
    }
    let emitted = store.with_lock(&lock_dir, || emission::emit(&fresh, budget_max, 1.0, 1.0, &scope, &store, &[]), &ctxroute_lock::Options::default());
    let plan = match emitted {
        Some(e) => e.plan.map_or(JsValue::Undefined, |p| p.to_value()),
        None => first(emission::split(&fresh, budget_max, 1.0)),
    };
    answer(data, &plan)
}

/// The shell.
pub fn session_inject(h: &Host, writer: &Writer, data: &JsValue) -> Option<String> {
    body(h, writer, data).unwrap_or_else(|e| {
        writer.hook_error(HOOK, &e);
        None
    })
}

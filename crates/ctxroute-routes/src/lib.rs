//! The daemon's answer to one request (port of `handle()` and the store routes of
//! `src/hooks/http-server.js`): request text in, answer value out, no socket here.
//! ONE engine owns every table the daemon remembers (frame sequencer, delivery notices,
//! carry-over, the per-invocation memos) and the store: the daemon hands it the requests one at
//! a time (decision D51), which is Node's single-thread event loop, so nothing here is shared.
//! WARNING: any failure answers `{}` and is said in the daemon journal: a gate that throws must
//! never become an HTTP error the harness reads as a broken hook.

#![forbid(unsafe_code)]

pub mod routes;
pub mod url;

use std::cell::RefCell;

use ctxroute_adapters::{Acc, Collect};
use ctxroute_budget::{Plan, Segment};
use ctxroute_category::Identity;
use ctxroute_corpus::Corpus;
use ctxroute_invocations::collect::CollectScope;
use ctxroute_invocations::snapshot::Tables;
use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_lru::Lru;
use ctxroute_paths::runtime::Host;
use ctxroute_pretool::output::{after_output, claude_output, mod_output};
use ctxroute_pretool::run::{Io, Options, run};
use ctxroute_store::resolve::Resolved;

pub use routes::no_output;

type Dialect = fn(&JsValue, &JsStr, &JsStr) -> JsValue;

fn profile(table: &str, harness: &str) -> JsValue {
    prop(&prop(&ctxroute_profile::harness_profile_value(), &table.into()), &harness.into())
}

fn profile_table(table: &str) -> JsObject {
    match prop(&ctxroute_profile::harness_profile_value(), &table.into()) {
        JsValue::Object(o) => o,
        _ => JsObject::new(),
    }
}

/// Everything the daemon remembers between requests.
pub struct Engine<'a, 'h> {
    pub host: &'a Host<'h>,
    pub writer: &'a Writer<'a>,
    pub store: &'a Resolved<'a>,
    pub tables: RefCell<Tables>,
    corpus: Corpus,
    collect_memo: RefCell<CollectScope>,
    split_memo: RefCell<Lru<String, Vec<Plan>>>,
}

impl<'a, 'h> Engine<'a, 'h> {
    pub fn new(host: &'a Host<'h>, writer: &'a Writer<'a>, store: &'a Resolved<'a>, tables: Tables, corpus: Corpus) -> Self {
        Engine { host, writer, store, tables: RefCell::new(tables), corpus, collect_memo: RefCell::new(CollectScope::default()), split_memo: RefCell::new(Lru::default()) }
    }

    fn route_failed(&self, site: &str, error: ErrorInfo) -> JsValue {
        self.writer.daemon_error(site, &error);
        no_output()
    }

    /// `handle(body, url, deps)`.
    pub fn handle(&mut self, body: &str, url: &str) -> JsValue {
        let text = JsStr::from(body);
        let data = match ctxroute_jsvalue::parse(&text) {
            Ok(v) => v,
            Err(e) => {
                let error = ctxroute_jsvalue::syntax_message(&text).unwrap_or_else(|| format!("{} at position {}", e.reason, e.position));
                return self.route_failed("payload", ErrorInfo::here(error));
            }
        };
        if !matches!(data, JsValue::Object(_) | JsValue::Array(_)) {
            return no_output();
        }
        let routes = ctxroute_profile::ROUTES;
        let route = url::route_of(url);
        if route == routes.purge || route == routes.turn || route == routes.emit {
            let answer = if route == routes.purge {
                routes::purge(self.host, &data, self.store)
            } else if route == routes.turn {
                routes::turn(self.host, &data, self.store)
            } else {
                routes::emit(self.host, &data, self.store)
            };
            return answer.unwrap_or_else(|e| self.route_failed("route", e));
        }
        self.gate(&data, url, route == routes.r#mod)
    }

    fn gate(&mut self, data: &JsValue, url: &str, mod_lane: bool) -> JsValue {
        let budgets = profile_table("MOD_OUTPUT_BUDGET");
        let mod_harness = if mod_lane { ctxroute_lib::declared_harness_id(&url::harness_argv_from_url(url), &budgets) } else { None };
        if mod_lane && mod_harness.is_none() {
            let known: Vec<String> = budgets.iter().map(|(k, _)| k.to_utf8_lossy()).collect();
            let error = format!("the {} route refused a request with no known harness declared (harness=<id>, one of: {})", ctxroute_profile::ROUTES.r#mod, known.join(", "));
            return self.route_failed("mod-harness", ErrorInfo::here(error));
        }
        let (frame_asked, nb_frames) = if mod_lane { (1.0, 1.0) } else { url::frame_from_url(url) };
        let after = if mod_lane { None } else { ctxroute_lib::after_answer(data, &profile("AFTER_ANSWER", "claudeCode")) };
        let dialect: Dialect = if mod_lane {
            mod_output
        } else if after.is_some() {
            after_output
        } else {
            claude_output
        };
        let id = data.field("tool_use_id");
        let id = if id.as_str().is_some() { id.clone() } else { JsValue::from("") };
        let invocation = ctxroute_lib::moment_invocation(&id, after.as_ref().unwrap_or(&JsValue::Bool(false)));
        let invocation_str = invocation.as_str().cloned().unwrap_or_default();
        let nb = JsValue::Number(nb_frames);
        let frame = self.tables.borrow_mut().sequencer.next_index(&invocation, &JsValue::Number(frame_asked), &nb, &JsValue::Undefined);
        if self.tables.borrow().carryover.is_harvested(&invocation_str) {
            return no_output();
        }
        let scope = JsValue::String(ctxroute_lib::scope_id(data.field("session_id"), data.field("agent_id")));
        let scope_str = scope.as_str().cloned().unwrap_or_default();
        let notice = {
            let mut t = self.tables.borrow_mut();
            t.carryover.observe(&scope, &invocation, &JsValue::Number(frame), &nb, &JsValue::Undefined);
            t.notice.observe(&invocation, &JsValue::Number(frame), &nb, &JsValue::Undefined)
        };
        let notice_text = JsStr::from(ctxroute_invocations::notice::message_for(notice.as_ref()).as_str());
        let show_notice = !notice_text.is_empty() && ctxroute_lib::should_show_notification(&ctxroute_adapters::load_config(self.host));
        let identity = Identity::from_value(&if let Some(h) = &mod_harness { profile("IDENTITY", &ctxroute_jsops::to_js_string(h).to_utf8_lossy()) } else { profile("IDENTITY", "claudeCode") });
        let budget = match &mod_harness {
            Some(h) => profile("MOD_OUTPUT_BUDGET", &ctxroute_jsops::to_js_string(h).to_utf8_lossy()).as_f64(),
            None => profile("HOOK_OUTPUT_BUDGET", "claudeCode").as_f64(),
        };
        let tables = &self.tables;
        let pending = || {
            let list = tables.borrow().carryover.pending_for(&scope_str, &invocation_str);
            JsValue::Array(list.into_iter().map(|(id, served)| ctxroute_jsvalue::object(vec![("invocationId", JsValue::String(id)), ("served", JsValue::Number(served))])).collect())
        };
        let on_harvested = |id: &JsStr| tables.borrow_mut().carryover.mark_harvested(id);
        let collect_memo = &self.collect_memo;
        let collect = |compute: &mut dyn FnMut() -> Result<Acc, ErrorInfo>| -> Result<Acc, ErrorInfo> {
            if let Some(memo) = collect_memo.borrow_mut().lookup(&invocation) {
                return Ok(Acc::from_value(&memo));
            }
            let fresh = compute()?;
            collect_memo.borrow_mut().remember(&invocation, &fresh.to_value(), &JsValue::Undefined, &JsValue::Undefined);
            Ok(fresh)
        };
        let split_memo = &self.split_memo;
        let split = |segments: &[Segment], budget_max: f64, nb_frames: f64| -> Vec<Plan> {
            let list = JsValue::Array(segments.iter().map(Segment::to_value).collect());
            let key = ctxroute_invocations::split::signature(&list, &JsValue::Number(budget_max), &JsValue::Number(nb_frames));
            if !key.is_empty() {
                // WARNING: one borrow for the whole lookup; a second `borrow_mut` while the
                // scrutinee's borrow lives panics (seen by the daemon differential).
                let mut m = split_memo.borrow_mut();
                if let Some(frames) = m.remove(&key) {
                    m.set(key, frames.clone());
                    return frames;
                }
            }
            let fresh = ctxroute_pretool::emission::split(segments, budget_max, nb_frames);
            if !key.is_empty() {
                let mut m = split_memo.borrow_mut();
                m.set(key, fresh.clone());
                while m.len() > ctxroute_invocations::split::MAX_ENTRIES {
                    m.pop_oldest();
                }
            }
            fresh
        };
        let o = Options {
            collect: Some(&collect),
            split: Some(&split),
            budget,
            nb_frames: Some(nb_frames),
            frame: Some(frame),
            invocation_id: Some(invocation_str.clone()),
            after: after.clone(),
            identity,
            pending: Some(&pending),
            on_harvested: Some(&on_harvested),
            lock: None,
            chars_per_token: ctxroute_profile::chars_per_token(&mod_harness.as_ref().map_or_else(|| "claudeCode".to_string(), |h| ctxroute_jsops::to_js_string(h).to_utf8_lossy())),
        };
        let mut answer = None;
        let mut io = Io { collect: Collect { host: self.host, corpus: &mut self.corpus, writer: self.writer }, store: self.store };
        run(
            &mut io,
            data,
            &mut |decision, full_doc, message| {
                let combined = if show_notice { ctxroute_lib::join_system_message(&JsValue::String(message.clone()), &JsValue::String(notice_text.clone())) } else { message.clone() };
                answer = Some(dialect(decision, full_doc, &combined));
            },
            &o,
        );
        if mod_lane {
            self.tables.borrow_mut().carryover.take_over(&scope, &invocation, &JsValue::Undefined);
        }
        match answer {
            Some(a) => a,
            None if show_notice => dialect(&JsValue::from("none"), &JsStr::new(), &notice_text),
            None => no_output(),
        }
    }

    /// The corpus reader, for the daemon to turn its cache on.
    pub fn corpus_mut(&mut self) -> &mut Corpus {
        &mut self.corpus
    }
}

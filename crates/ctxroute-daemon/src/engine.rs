//! The ONE thread that owns the daemon's memory (decision D51): the store, the invocation
//! tables, the memos, the journals. Connections hand it requests one at a time over a channel,
//! which is exactly Node's single event loop: a decision never interleaves with another.
//! WARNING: every way out goes through `leave()` here (stale code, signal, idle, a lost lane):
//! it flushes the memory snapshot and the invocation snapshot BEFORE the process exits, as
//! Node's `process.on('exit')` handlers do. `process::exit` anywhere else would lose them.
//! WARNING: a panic inside one request answers `{}` and is journaled; it never kills the thread
//! that every connection waits on.

use std::sync::mpsc::{Receiver, Sender};

use ctxroute_corpus::Corpus;
use ctxroute_invocations::freshness::Freshness;
use ctxroute_invocations::snapshot::{self, Tables};
use ctxroute_journal::lifecycle::RecordOpts;
use ctxroute_journal::{ErrorInfo, WriteOpts, Writer};
use ctxroute_jsvalue::{JsValue, object, quote};
use ctxroute_paths::runtime::{Host, state_dir};
use ctxroute_routes::Engine;
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::{Backend, Resolved, resolve_store};

use crate::stale::{Change, OwnCode};

pub const EXIT_STALE_CODE: i32 = 90;

/// What the engine is asked.
pub enum Job {
    /// One request. The reply is the answer's text, or `None` when the daemon is leaving.
    Serve { body: Option<String>, url: String, reply: Sender<Option<String>> },
    /// A request was answered: its timings, for the request and stall lines.
    Served(Served),
    /// A lifecycle line from another thread.
    Record { event: &'static str, fields: JsValue },
    /// The kernel said something changed where the daemon's code lives.
    Changed(Change),
    /// Leave with `code` after recording `event` (signal, idle, lost lane).
    Leave { event: &'static str, fields: JsValue, code: i32 },
}

pub struct Served {
    pub route: String,
    pub elapsed_ms: f64,
    pub body_ms: f64,
    pub fresh_ms: f64,
    pub handle_ms: f64,
    pub payload_ms: f64,
    pub peak_conn: usize,
    pub open_conn: usize,
}

/// What the engine learned while starting, for the `start` line.
pub struct Ready {
    pub invocations_restored: usize,
}

#[track_caller]
fn fail(error: String) -> ErrorInfo {
    ErrorInfo::here(error)
}

/// Runs the engine on the calling thread for ever. `ready` receives the start facts once the
/// memory is restored, before anything is served.
pub fn run(rx: Receiver<Job>, ready: Sender<Ready>, own: OwnCode) {
    let Ok(host) = Host::system() else { std::process::exit(1) };
    let host: &'static Host<'static> = Box::leak(Box::new(host));
    let writer: &'static Writer<'static> = Box::leak(Box::new(Writer::new(host, std::process::id())));
    let disk: &'static DiskStore<'static> = Box::leak(Box::new(DiskStore { host, writer }));
    let store: &'static Resolved<'static> = match resolve_store(Backend::Memory, disk) {
        Ok(s) => Box::leak(Box::new(s)),
        Err(e) => {
            writer.daemon_error("store", &fail(e));
            std::process::exit(1);
        }
    };
    if let Resolved::Memory(m) = store {
        m.restore();
    }
    let invocations_path = state_dir(host).map(|d| host.join(&[&d, &"daemon-invocations.json".into()]).to_utf8_lossy()).unwrap_or_default();
    let mut tables = Tables::default();
    let mut restored = 0;
    match std::fs::read_to_string(&invocations_path) {
        Ok(text) => {
            let js = ctxroute_jsvalue::JsStr::from(text.as_str());
            match ctxroute_jsvalue::parse(&js) {
                Ok(v) => restored = snapshot::adopt(&mut tables, snapshot::decode(&v)),
                Err(e) => {
                    let error = ctxroute_jsvalue::syntax_message(&js).unwrap_or_else(|| format!("{} at position {}", e.reason, e.position));
                    writer.daemon_error("snapshot-load", &fail(error));
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            writer.daemon_error("snapshot-load", &ErrorInfo::from_io(&e, "open", &invocations_path));
        }
    }
    let mut corpus = Corpus::default();
    corpus.enable_cache(ctxroute_corpus::kernel_watch(), ctxroute_corpus::cache::MAX_ROOTS, ctxroute_corpus::cache::MAX_FILES, ctxroute_corpus::cache::MAX_FILE_CHARS);
    let mut engine = Engine::new(host, writer, store, tables, corpus);
    let _ = ready.send(Ready { invocations_restored: restored });
    let mut verified = Freshness::default();
    let mut own = own;
    let leave = |engine: &Engine, code: i32| -> ! {
        if let Resolved::Memory(m) = store {
            m.flush();
        }
        let encoded = snapshot::encode(&engine.tables.borrow());
        if let Err(e) = std::fs::write(&invocations_path, quote(&encoded)) {
            writer.daemon_error("snapshot-save", &ErrorInfo::from_io(&e, "open", &invocations_path));
        }
        std::process::exit(code);
    };
    let record = |event: &str, fields: &JsValue| {
        writer.record(event, fields, RecordOpts::default());
    };
    for job in rx {
        match job {
            Job::Serve { body, url, reply } => {
                let invocation = body.as_deref().and_then(|b| ctxroute_jsvalue::parse(&b.into()).ok()).map(|v| v.field("tool_use_id").clone()).filter(|v| v.as_str().is_some()).unwrap_or_else(|| JsValue::from(""));
                if !verified.already_verified(&invocation, &JsValue::Undefined) {
                    let verdict = own.check();
                    if verdict.stale {
                        record("stale-code-exit", &own.exit_fields(&verdict, None));
                        leave(&engine, EXIT_STALE_CODE);
                    }
                }
                let answer = match body {
                    None => ctxroute_routes::no_output(),
                    Some(b) => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.handle(&b, &url))).unwrap_or_else(|_| {
                        writer.daemon_error("handle", &fail("the request's handling panicked".into()));
                        ctxroute_routes::no_output()
                    }),
                };
                let _ = reply.send(Some(quote(&answer)));
            }
            Job::Served(s) => served(writer, &s),
            Job::Record { event, fields } => record(event, &fields),
            Job::Changed(change) => {
                let verdict = own.check();
                if verdict.stale {
                    record("stale-code-exit", &own.exit_fields(&verdict, Some(&change)));
                    leave(&engine, EXIT_STALE_CODE);
                }
                record("code-unchanged", &own.unchanged_fields(&verdict, &change));
            }
            Job::Leave { event, fields, code } => {
                record(event, &fields);
                leave(&engine, code);
            }
        }
    }
}

fn served(writer: &Writer, s: &Served) {
    let pid = JsValue::Number(f64::from(std::process::id()));
    if writer.enabled("daemon", "request") {
        let fields = object(vec![("route", JsValue::from(s.route.as_str())), ("elapsedMs", JsValue::Number(s.elapsed_ms)), ("handleMs", JsValue::Number(s.handle_ms)), ("pid", pid.clone())]);
        writer.write("daemon", "request", &fields, &WriteOpts::default());
    }
    if ctxroute_log::lifecycle::is_stall(&object(vec![("elapsedMs", JsValue::Number(s.elapsed_ms))])) {
        let fields = object(vec![
            ("elapsedMs", JsValue::Number(s.elapsed_ms)),
            ("bodyMs", JsValue::Number(s.body_ms)),
            ("freshMs", JsValue::Number(s.fresh_ms)),
            ("handleMs", JsValue::Number(s.handle_ms)),
            ("payloadMs", JsValue::Number(s.payload_ms)),
            ("route", JsValue::from(s.route.as_str())),
            ("pid", pid),
            ("peakConn", JsValue::Number(s.peak_conn as f64)),
            ("openConn", JsValue::Number(s.open_conn as f64)),
            ("loopMaxMs", JsValue::Null),
            ("loopMeanMs", JsValue::Null),
        ]);
        writer.record("serve-stall", &fields, RecordOpts::default());
    }
}

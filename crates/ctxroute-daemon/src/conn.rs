//! One connection of a listening lane (port of the request, `connection` and `clientError`
//! handlers of `createServer` in `src/hooks/http-server.js`): requests are read here, answered
//! by the engine, written back here; the connection's story is journaled when it ends badly.
//! WARNING: every request counts as activity BEFORE anything else, so an idle exit can never
//! fire under a request in flight.
//! WARNING: the HTTP/2 preface is said ONCE per lane (a `lane-degraded` line and stderr): a
//! client that keeps speaking the wrong protocol must not flood the journal.

use std::io::{BufReader, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::Instant;

use ctxroute_http::server::{self, Next};
use ctxroute_jsvalue::{JsValue, object};

use crate::engine::{Job, Served};

/// The daemon's body bound (`MAX_BODY_BYTES`).
pub const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

/// What every connection of one listening lane shares (Node: one `createServer`).
pub struct Lane {
    pub tx: Sender<Job>,
    pub activity: Arc<AtomicU64>,
    pub open: AtomicUsize,
    pub peak: AtomicUsize,
    pub preface_said: AtomicBool,
}

impl Lane {
    pub fn new(tx: Sender<Job>, activity: Arc<AtomicU64>) -> Lane {
        Lane { tx, activity, open: AtomicUsize::new(0), peak: AtomicUsize::new(0), preface_said: AtomicBool::new(false) }
    }
}

/// Counts the bytes the kernel handed this connection (Node's `socket.bytesRead`).
struct Counting<S> {
    inner: S,
    read: u64,
    error: Option<String>,
}

impl<S: Read> Read for Counting<S> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self.inner.read(buf) {
            Ok(n) => {
                self.read += n as u64;
                Ok(n)
            }
            Err(e) => {
                // The keep-alive bound ends a quiet connection: Node closes it with no error.
                if !matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) {
                    self.error = Some(ctxroute_journal::io_code(&e).unwrap_or_else(|| "unknown".to_string()));
                }
                Err(e)
            }
        }
    }
}

fn ms_since(t: Instant) -> f64 {
    t.elapsed().as_millis() as f64
}

/// Serves one connection until it closes. `ports` = (local, remote) for a TCP lane, both
/// `undefined` on the rendezvous.
pub fn serve<S: Read + Write>(lane: &Lane, stream: S, ports: (JsValue, JsValue)) {
    let open = lane.open.fetch_add(1, Ordering::SeqCst) + 1;
    lane.peak.fetch_max(open, Ordering::SeqCst);
    let mut reader = BufReader::new(Counting { inner: stream, read: 0, error: None });
    let (mut requests, mut answered, mut at_answer) = (0u64, 0u64, 0u64);
    let mut route: Option<String> = None;
    let mut last_request: Option<Instant> = None;
    loop {
        let next = {
            let mut cont = || -> std::io::Result<()> { Ok(()) };
            server::read_request(&mut reader, MAX_BODY_BYTES, &mut cont)
        };
        let next = match next {
            Ok(n) => n,
            Err(_) => break,
        };
        let request = match next {
            Next::Closed => break,
            Next::Reject(status, opening) => {
                if let Some(notice) = ctxroute_daemon_model::listen::mismatch_notice(&opening, "http1") {
                    if !lane.preface_said.swap(true, Ordering::SeqCst) {
                        let fields = object(vec![("lane", "port".into()), ("fatal", JsValue::Bool(false)), ("pid", JsValue::Number(f64::from(std::process::id()))), ("code", "PROTOCOL_MISMATCH".into()), ("message", "client spoke HTTP/2 to an HTTP/1 listener".into())]);
                        let _ = lane.tx.send(Job::Record { event: "lane-degraded", fields });
                        eprintln!("{notice}");
                    }
                }
                let _ = server::send(&mut reader.get_mut().inner, &server::reject_bytes(status));
                break;
            }
            Next::Request(r) => r,
        };
        let started = Instant::now();
        lane.activity.fetch_add(1, Ordering::SeqCst);
        requests += 1;
        let this_route = ctxroute_routes::url::route_of(&request.url);
        let this_route = if this_route.is_empty() { "<none>".to_string() } else { this_route.to_string() };
        route = Some(this_route.clone());
        last_request = Some(started);
        let body = request.body.map(|b| String::from_utf8_lossy(&b).into_owned());
        let body_ms = ms_since(started);
        let (reply_tx, reply_rx) = channel();
        if lane.tx.send(Job::Serve { body, url: request.url, reply: reply_tx }).is_err() {
            break;
        }
        let fresh_ms = ms_since(started) - body_ms;
        // `None` or a closed channel: the daemon is leaving (stale code); nothing is answered.
        let Ok(Some(payload)) = reply_rx.recv() else { break };
        let handle_ms = ms_since(started) - body_ms - fresh_ms;
        let bytes = server::response_bytes(payload.as_bytes(), request.keep_alive, &server::http_date(ctxroute_time::now_ms()));
        let payload_ms = 0.0;
        if server::send(&mut reader.get_mut().inner, &bytes).is_err() {
            break;
        }
        answered += 1;
        at_answer = reader.get_ref().read - reader.buffer().len() as u64;
        let served = Served {
            route: this_route,
            elapsed_ms: ms_since(started),
            body_ms,
            fresh_ms: 0.0,
            handle_ms: handle_ms + fresh_ms,
            payload_ms,
            peak_conn: lane.peak.load(Ordering::SeqCst),
            open_conn: lane.open.load(Ordering::SeqCst),
        };
        let _ = lane.tx.send(Job::Served(served));
        if !request.keep_alive {
            break;
        }
    }
    let open_after = lane.open.fetch_sub(1, Ordering::SeqCst) - 1;
    let counted = reader.get_ref();
    let unread = if requests == answered { counted.read.saturating_sub(at_answer) } else { 0 };
    let input = object(vec![
        ("requests", JsValue::Number(requests as f64)),
        ("answered", JsValue::Number(answered as f64)),
        ("unreadBytes", JsValue::Number(unread as f64)),
        ("errorCode", counted.error.clone().map_or(JsValue::Null, |c| JsValue::from(c.as_str()))),
        ("threw", JsValue::Null),
    ]);
    let Some(JsValue::Object(cut)) = ctxroute_log::lifecycle::socket_cut(&input) else { return };
    let mut fields: Vec<(&str, JsValue)> = Vec::new();
    let mut out = ctxroute_jsvalue::JsObject::new();
    for (k, v) in cut.iter() {
        out.insert(k.clone(), v.clone());
    }
    fields.push(("requests", JsValue::Number(requests as f64)));
    fields.push(("answered", JsValue::Number(answered as f64)));
    fields.push(("route", route.map_or(JsValue::Null, |r| JsValue::from(r.as_str()))));
    fields.push(("sinceRequestMs", last_request.map_or(JsValue::Null, |t| JsValue::Number(ms_since(t)))));
    fields.push(("port", ports.0));
    fields.push(("remotePort", ports.1));
    fields.push(("pid", JsValue::Number(f64::from(std::process::id()))));
    fields.push(("openConn", JsValue::Number(open_after as f64)));
    for (k, v) in fields {
        out.insert(k.into(), v);
    }
    let _ = lane.tx.send(Job::Record { event: "socket-cut", fields: JsValue::Object(out) });
}

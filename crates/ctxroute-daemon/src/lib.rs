//! The ctxroute daemon (port of `main()` of `src/hooks/http-server.js`, `http-daemon.js`,
//! `server-thread.js`, `thread-boot.js`, the state owner and `stale-code.js`): the same
//! refusals, the same lanes, the same lifecycle lines, in the same order.
//! Decision D51: one ENGINE thread owns the whole memory (Node's single event loop, or its
//! state-owner thread when `http.workers` is set); every connection has its own thread and hands
//! its request to the engine. `http.workers` is validated and reported exactly as in Node, and
//! changes nothing else: the Rust engine is already off every connection's thread.
//! WARNING: a refusal at start is said three ways, as Node does: a `lane-degraded` line, a
//! sentence on stderr, and exit 1. A daemon that starts deaf or half-configured is worse than
//! none: the wiring would POST into a silence.

#![forbid(unsafe_code)]

pub mod cli;
pub mod conn;
pub mod engine;
pub mod lanes;
pub mod stale;
pub use cli::cli;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use ctxroute_journal::Writer;
use ctxroute_journal::lifecycle::RecordOpts;
use ctxroute_jsvalue::{JsValue, object};
use ctxroute_paths::runtime::{Host, http_endpoint, http_lifecycle, http_listen_endpoints, http_workers, state_dir};

use crate::conn::Lane;
use crate::engine::Job;
use crate::stale::{Change, OwnCode};

fn pid() -> JsValue {
    JsValue::Number(f64::from(std::process::id()))
}

fn record(writer: &Writer, event: &str, fields: Vec<(&str, JsValue)>) {
    writer.record(event, &object(fields), RecordOpts::default());
}

/// A lane's own lines, in the dialect Node's `listen` errors speak.
fn lane_lost(host: &str, port: u16, e: &std::io::Error, said: &str) -> (Vec<(&'static str, JsValue)>, String) {
    let code = ctxroute_journal::io_code(e).unwrap_or_else(|| "UNKNOWN".to_string());
    let message = format!("listen {code}: {e} {host}:{port}");
    let fields = vec![("lane", "port".into()), ("fatal", JsValue::Bool(true)), ("host", JsValue::from(host)), ("port", JsValue::Number(f64::from(port))), ("pid", pid()), ("code", JsValue::from(code.as_str())), ("message", JsValue::from(message.as_str()))];
    (fields, format!("ctxroute: the port lane could not take {host}:{port} ({code}). {said}"))
}

/// What went wrong with a port lane, said after the `start` line as Node's async error is.
struct LaneFailure {
    event: &'static str,
    fields: Vec<(&'static str, JsValue)>,
    stderr: Option<String>,
}

fn port_failure(host: &str, port: u16, e: &std::io::Error, first: bool) -> LaneFailure {
    if e.kind() == std::io::ErrorKind::AddrInUse {
        return LaneFailure { event: "bind-refused", fields: vec![("lane", "port".into()), ("host", JsValue::from(host)), ("port", JsValue::Number(f64::from(port))), ("pid", pid())], stderr: None };
    }
    let said = if first {
        "Dying rather than staying alive and deaf: this process would still hold the rendezvous, so every restart would be refused as a duplicate."
    } else {
        "A declared listening socket that cannot bind is capacity the operator believes they have."
    };
    let (fields, text) = lane_lost(host, port, e, said);
    LaneFailure { event: "lane-degraded", fields, stderr: Some(text) }
}

/// Starts every lane and every watcher; returns once the daemon serves (the threads keep it
/// alive), or the refusal that must end the process with exit 1.
pub fn start() -> Result<(), String> {
    let started = Instant::now();
    let host = Host::system()?;
    let writer = Writer::new(&host, std::process::id());
    let endpoint = http_endpoint(&host)?;
    let declared = http_listen_endpoints(&host)?;
    let workers = http_workers(&host).unwrap_or(JsValue::Undefined);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let (pool, refusal) = ctxroute_daemon_model::pool::pool_size(&workers, &JsValue::Number(cores as f64), &JsValue::Number(declared.len() as f64));
    if let Some(r) = refusal {
        record(&writer, "lane-degraded", vec![("lane", "port".into()), ("fatal", JsValue::Bool(true)), ("pid", pid()), ("code", "WORKERS_REFUSED".into()), ("message", JsValue::from(r.as_str()))]);
        eprintln!("ctxroute: {r}");
        return Err(format!("ctxroute: workers refused ({r})"));
    }
    let env = |k: &str| std::env::var(k).ok();
    let handed = lanes::inherited_fd_count(&env, std::process::id());
    if pool > 0 && handed > 0 {
        eprintln!("ctxroute: `http.workers` is declared and this process was handed its listening sockets by the supervisor. Serving an inherited descriptor from a worker thread is UNMEASURED on every kernel here, and an unmeasured transport is not something this daemon starts. Either set `http.workers` to 0, or stop using socket activation for it.");
        return Err("ctxroute: `http.workers` with socket activation is unmeasured and refused".into());
    }
    let (lifecycle_declared, idle_declared) = http_lifecycle(&host);
    let platform = host.platform.to_utf8_lossy();
    let plan = ctxroute_daemon_model::lifecycle::resolve_mode(&lifecycle_declared, &platform, &ctxroute_sys::net::os_version());
    let (idle_ms, idle_refusal) = ctxroute_daemon_model::lifecycle::idle_window(&idle_declared);
    if let Some(r) = plan.refusal.clone().or(idle_refusal) {
        record(&writer, "lane-degraded", vec![("lane", "port".into()), ("fatal", JsValue::Bool(true)), ("pid", pid()), ("code", "LIFECYCLE_REFUSED".into()), ("message", JsValue::from(r.as_str()))]);
        eprintln!("ctxroute: {r}");
        return Err(format!("ctxroute: lifecycle refused ({r})"));
    }

    let own = OwnCode::record();
    let verified_modules = own.count();
    let code_dir = own.dir();
    let (tx, rx) = channel::<Job>();
    let (ready_tx, ready_rx) = channel();
    std::thread::spawn(move || engine::run(rx, ready_tx, own));
    let ready = ready_rx.recv().map_err(|_| "ctxroute: the engine did not start".to_string())?;
    let activity = Arc::new(AtomicU64::new(0));
    let new_lane = || Arc::new(Lane::new(tx.clone(), activity.clone()));

    let host_text = endpoint.host.to_utf8_lossy();
    let port = endpoint.port as u16;
    let mut failure: Option<LaneFailure> = None;
    let mut listeners = 0usize;
    #[cfg_attr(windows, allow(unused_mut))]
    let mut lane_fd: Option<i32> = None;
    if handed > 0 {
        #[cfg(unix)]
        {
            if handed != declared.len() as u64 {
                let message = format!("declared {}, supervisor handed {handed}", declared.len());
                record(&writer, "lane-degraded", vec![("lane", "port".into()), ("fatal", JsValue::Bool(true)), ("pid", pid()), ("code", "LISTENERS_MISMATCH".into()), ("message", JsValue::from(message.as_str()))]);
                eprintln!("ctxroute: the configuration declares {} listening socket(s) and the supervisor handed {handed}. Refusing to start: the wiring POSTs to every declared address, so serving fewer would drop that share of EVERY action in silence. Make the socket unit declare as many sockets as `http.listeners`, or lower the key \u{2014} the two are ONE number.", declared.len());
                return Err(format!("ctxroute: listeners mismatch (declared {}, inherited {handed})", declared.len()));
            }
            for i in 0..handed as i32 {
                lanes::serve_tcp(ctxroute_sys::net::inherited_tcp(lanes::SD_LISTEN_FDS_START + i), new_lane());
            }
            lane_fd = Some(lanes::SD_LISTEN_FDS_START);
            listeners = handed as usize;
        }
    } else {
        let all = std::iter::once((host_text.clone(), port)).chain(declared.iter().skip(1).map(|(h, p)| (h.to_utf8_lossy(), *p as u16)));
        for (i, (h, p)) in all.enumerate() {
            match lanes::listen_tcp(&h, p) {
                Ok(l) => lanes::serve_tcp(l, new_lane()),
                Err(e) => {
                    failure.get_or_insert_with(|| port_failure(&h, p, &e, i == 0));
                }
            }
            listeners += 1;
        }
    }
    let (backlog, backlog_cap, backlog_capped) = ctxroute_daemon_model::listen::backlog_fields(&JsValue::Number(f64::from(lanes::LISTEN_BACKLOG)), &somaxconn());
    let num = JsValue::from;
    record(
        &writer,
        "start",
        vec![
            ("pid", pid()),
            ("lane", if lane_fd.is_none() { "port".into() } else { "inherited-fd".into() }),
            ("port", if lane_fd.is_none() { JsValue::Number(f64::from(port)) } else { JsValue::Null }),
            ("fd", lane_fd.map_or(JsValue::Null, |f| JsValue::Number(f64::from(f)))),
            ("invocationsRestored", JsValue::Number(ready.invocations_restored as f64)),
            ("workers", JsValue::Number(pool as f64)),
            ("listeners", JsValue::Number(if pool > 0 { declared.len() } else { listeners } as f64)),
            ("lifecycle", JsValue::from(plan.mode.as_str())),
            ("lifecycleReason", JsValue::from(plan.reason.as_str())),
            ("idleSeconds", if plan.mode == "on-demand" { JsValue::Number(idle_ms / 1000.0) } else { JsValue::Null }),
            ("backlog", num(backlog)),
            ("backlogCap", num(backlog_cap)),
            ("backlogCapped", JsValue::Bool(backlog_capped)),
            ("verifiedModules", JsValue::Number(verified_modules as f64)),
        ],
    );
    if let Ok(dir) = state_dir(&host) {
        let _ = std::fs::create_dir_all(dir.to_utf8_lossy());
    }
    // WARNING: Node learns a port failure ASYNCHRONOUSLY (the `error` event, measured on Windows:
    // `listen` returns, the event fires on a later tick), while a refused rendezvous throws in the
    // same tick. So a refused rendezvous ends the process FIRST and the port failure is never
    // said; otherwise the port failure is said after everything `main()` sets up synchronously.
    // Except where the rendezvous is a socket FILE that must be probed: see says_rendezvous_refusal.
    if rendezvous(&host, &writer, &tx, new_lane(), failure.is_some()) {
        return Ok(());
    }
    if let Some(f) = failure {
        if let Some(text) = &f.stderr {
            eprintln!("{text}");
        }
        let _ = tx.send(Job::Leave { event: f.event, fields: object(f.fields), code: 1 });
        return Ok(());
    }
    if let Some(dir) = code_dir {
        watch_own_code(dir, tx.clone());
    }
    let signal_tx = std::sync::Mutex::new(tx.clone());
    let _ = ctxroute_sys::net::on_signals(Box::new(move |name| {
        let fields = object(vec![("pid", pid()), ("signal", JsValue::from(name)), ("uptimeMs", JsValue::Number(started.elapsed().as_millis() as f64))]);
        if let Ok(t) = signal_tx.lock() {
            let _ = t.send(Job::Leave { event: "signal-exit", fields, code: 0 });
        }
    }));
    if plan.mode == "on-demand" {
        idle_exit(idle_ms, activity, tx, started);
    }
    Ok(())
}

/// The kernel's `somaxconn` where Linux says it (`/proc/sys/net/core/somaxconn`), else unknown.
fn somaxconn() -> JsValue {
    JsValue::from(std::fs::read_to_string("/proc/sys/net/core/somaxconn").ok().and_then(|t| t.trim().parse::<f64>().ok()))
}

/// Whether a refused rendezvous is the failure the daemon says and leaves on. Node refuses a
/// rendezvous held by a pipe or an abstract name in the listen's own error event, before a port
/// failure; but where the kernel leaves a socket FILE (macOS) it first asks the file by connecting,
/// which needs an I/O turn, so a port failure already queued is said first and the process leaves
/// on it (measured on a macOS runner 2026-11-27: Node journaled the port, never the rendezvous).
/// WARNING: never say the probed refusal when the port failed too: the journals would differ.
pub fn says_rendezvous_refusal(probed: bool, port_failed: bool) -> bool {
    !(probed && port_failed)
}

/// Takes the rendezvous; `true` when it was refused and the daemon is leaving.
fn rendezvous(host: &Host, writer: &Writer, tx: &Sender<Job>, lane: Arc<Lane>, port_failed: bool) -> bool {
    let Ok(address) = ctxroute_endpoint::endpoint(host, &ctxroute_endpoint::Options::default()) else { return false };
    let platform = host.platform.to_utf8_lossy();
    let mut listen = |a: &str| lanes::listen_rendezvous(a);
    let unlink = |a: &str| std::fs::remove_file(a);
    match ctxroute_endpoint::bind::bind(&address, &platform, &mut listen, &ctxroute_endpoint::bind::occupied, &unlink) {
        Ok(listener) => {
            lanes::serve_rendezvous(listener, lane);
            false
        }
        Err(e) => {
            let code = ctxroute_journal::io_code(&e.error).unwrap_or_else(|| "UNKNOWN".to_string());
            if e.error.kind() == std::io::ErrorKind::AddrInUse {
                if !says_rendezvous_refusal(e.rendezvous.is_some(), port_failed) {
                    return false;
                }
                let branch = match &e.rendezvous {
                    Some(ctxroute_endpoint::bind::Rendezvous::OwnerAlive) => JsValue::from("owner-alive"),
                    Some(ctxroute_endpoint::bind::Rendezvous::RebindFailed { .. }) => JsValue::from("rebind-failed"),
                    None => JsValue::Undefined,
                };
                let unlink_code = match &e.rendezvous {
                    Some(ctxroute_endpoint::bind::Rendezvous::RebindFailed { unlink_code: Some(c) }) => JsValue::from(c.as_str()),
                    _ => JsValue::Undefined,
                };
                let err = object(vec![("code", JsValue::from(code.as_str())), ("rendezvous", branch), ("unlinkCode", unlink_code)]);
                let fields = ctxroute_log::lifecycle::rendezvous_refusal(&err, &pid());
                let _ = tx.send(Job::Leave { event: "bind-refused", fields, code: 1 });
                return true;
            }
            let message = format!("listen {code}: {} {address}", e.error);
            record(writer, "lane-degraded", vec![("lane", "rendezvous".into()), ("code", JsValue::from(code.as_str())), ("message", JsValue::from(message.as_str())), ("pid", pid())]);
            eprintln!("ctxroute: the client lane is UNAVAILABLE ({code}: {message}). The port lane keeps serving; a spawned hook asking on the rendezvous will decide locally and record nothing.");
            false
        }
    }
}

/// `watchOwnCode`: the kernel wakes this thread when the executable's directory changes; the
/// engine then verifies the bytes. A watch that fails is re-armed once, or the daemon leaves
/// with exit 90 (`watch-lost`): blind to its own code, it must not keep serving.
fn watch_own_code(dir: std::path::PathBuf, tx: Sender<Job>) {
    std::thread::spawn(move || {
        let dir_text = dir.to_string_lossy().into_owned();
        let Ok(mut watch) = ctxroute_sys::watch::DirWatch::new(&dir) else { return };
        loop {
            match watch.wait() {
                Ok(()) => {
                    let _ = tx.send(Job::Changed(Change { event_type: None, filename: None, dir: Some(dir_text.clone()) }));
                }
                Err(_) => {
                    let _ = tx.send(Job::Changed(Change { event_type: Some("watch-error".into()), filename: None, dir: None }));
                    match ctxroute_sys::watch::DirWatch::new(&dir) {
                        Ok(w) => watch = w,
                        Err(e) => {
                            let code = ctxroute_journal::io_code(&e).map_or(JsValue::Undefined, |c| JsValue::from(c.as_str()));
                            let fields = object(vec![("pid", pid()), ("dir", JsValue::from(dir_text.as_str())), ("code", code), ("message", JsValue::from(e.to_string().as_str()))]);
                            let _ = tx.send(Job::Leave { event: "watch-lost", fields, code: engine::EXIT_STALE_CODE });
                            return;
                        }
                    }
                }
            }
        }
    });
}

/// `on-demand`: leave when a whole idle window passed with no request (the window is the
/// declared `http.idleSeconds`; nothing local can say "nobody will ask again").
fn idle_exit(idle_ms: f64, activity: Arc<AtomicU64>, tx: Sender<Job>, started: Instant) {
    std::thread::spawn(move || {
        let mut seen_at_arm = activity.load(Ordering::SeqCst);
        loop {
            std::thread::sleep(Duration::from_millis(idle_ms as u64));
            let seen_now = activity.load(Ordering::SeqCst);
            if ctxroute_daemon_model::lifecycle::idle_verdict(seen_at_arm, seen_now) == "exit" {
                let fields = object(vec![("pid", pid()), ("idleSeconds", JsValue::Number(idle_ms / 1000.0)), ("uptimeMs", JsValue::Number(started.elapsed().as_millis() as f64))]);
                let _ = tx.send(Job::Leave { event: "idle-exit", fields, code: 0 });
                return;
            }
            seen_at_arm = seen_now;
        }
    });
}

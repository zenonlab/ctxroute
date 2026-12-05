//! The production lane measured on real actions: Node's daemon and ours, each started over the
//! REAL corpus the caller names (same variables as `real_replay.rs`), receive the first
//! `CTXROUTE_DAEMON_BENCH_N` (default 100) real payloads of `<CTXROUTE_REPLAY_DIR>/payloads.jsonl`,
//! from index `CTXROUTE_DAEMON_BENCH_FROM` (default 0: a long list is benched in slices that each
//! fit the time budget, both daemons fresh per slice), as one-frame gate requests, alternately. Equal: every answer. Measured and printed: the first
//! request (the corpus loaded once), the wall time of the rest, CPU and peak memory per side.
//! Without `CTXROUTE_REPLAY_DIR` this test says it skipped.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use ctxroute_profile::ROUTES;

mod common;
use common::{Twins, connect, reserve};

fn launch(mut cmd: Command, state: &Path, port: u16) -> Child {
    let _ = std::fs::remove_dir_all(state);
    cmd.env("CTXROUTE_STATE_DIR", state).env("CTXROUTE_HTTP_PORT", port.to_string()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cmd.spawn().expect("spawn daemon")
}

fn ask(port: u16, body: &str) -> (Vec<u8>, Duration) {
    let t = Instant::now();
    let mut s: TcpStream = connect(port);
    s.set_read_timeout(Some(Duration::from_secs(8))).unwrap();
    let route = format!("{}?frame=1&frames=1", ROUTES.gate);
    let raw = format!("POST {route} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    s.write_all(raw.as_bytes()).unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out).unwrap_or_else(|e| panic!("daemon on {port} cut the answer: {e}"));
    // The Date header differs between two answers by nature; everything else must not.
    let text = String::from_utf8_lossy(&out).lines().filter(|l| !l.starts_with("Date:")).collect::<Vec<_>>().join("\n");
    (text.into_bytes(), t.elapsed())
}

#[test]
fn real_actions_through_both_daemons() {
    let Ok(dir) = std::env::var("CTXROUTE_REPLAY_DIR") else {
        println!("SKIPPED: CTXROUTE_REPLAY_DIR is not set (the real payloads live outside the repository)");
        return;
    };
    let dir = Path::new(&dir);
    let n: usize = std::env::var("CTXROUTE_DAEMON_BENCH_N").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let from: usize = std::env::var("CTXROUTE_DAEMON_BENCH_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let repo = std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set");
    let payloads: Vec<String> = std::fs::read_to_string(dir.join("payloads.jsonl")).expect("payloads.jsonl").lines().filter(|l| !l.is_empty()).skip(from).take(n).map(str::to_string).collect();
    assert!(!payloads.is_empty(), "anti-vacuity: no payload from index {from}");
    // `http.listeners` (4 by default) binds that many consecutive ports per daemon.
    let (node_port, rust_port) = (reserve(8), reserve(8));
    let mut node = Command::new("node");
    node.arg(Path::new(&repo).join("src").join("hooks").join("http-daemon.js"));
    let mut rust = Command::new(env!("CARGO_BIN_EXE_ctxroute"));
    rust.arg("daemon");
    // Twins kills and reaps both daemons when the test ends, pass or panic, then removes their dir.
    let daemons = dir.join("daemons");
    let kids = Twins(daemons.clone(), vec![launch(node, &daemons.join("state-node"), node_port), launch(rust, &daemons.join("state-rust"), rust_port)]);
    let (node_first, rust_first) = (ask(node_port, &payloads[0]), ask(rust_port, &payloads[0]));
    assert_eq!(String::from_utf8_lossy(&rust_first.0), String::from_utf8_lossy(&node_first.0), "action 0 answered differently");
    let (mut node_wall, mut rust_wall) = (Duration::ZERO, Duration::ZERO);
    for (i, p) in payloads.iter().enumerate().skip(1) {
        let (a, ta) = ask(node_port, p);
        let (b, tb) = ask(rust_port, p);
        assert_eq!(String::from_utf8_lossy(&b), String::from_utf8_lossy(&a), "action {i} answered differently");
        node_wall += ta;
        rust_wall += tb;
    }
    let usage = |c: &Child| ctxroute_sys::child_usage(c).map(|u| format!("cpu {} ms, peak {:.1} MiB, now {:.1} MiB", u.cpu_ms, u.peak_working_set as f64 / 1_048_576.0, u.working_set as f64 / 1_048_576.0)).unwrap_or_else(|| "usage unknown".into());
    println!("DAEMONS: {} real actions identical. first request: node {:?}, rust {:?}. the other {}: node {:?}, rust {:?}. node {}; rust {}", payloads.len(), node_first.1, rust_first.1, payloads.len() - 1, node_wall, rust_wall, usage(&kids.1[0]), usage(&kids.1[1]));
}

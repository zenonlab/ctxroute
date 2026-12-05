//! The daemon as a PROCESS against Node's `src/hooks/http-daemon.js`: twin daemons on test ports,
//! each with its own state directory (so its own rendezvous, never production's), one corpus,
//! one sequence of raw HTTP exchanges replayed to both. Equal: every answer's bytes (status line,
//! headers in order, body; only the `Date` value is masked), and the lifecycle journal line by
//! line (pid, timings and ports masked; `openConn` masked: it counts the OTHER sockets still open,
//! so it depends on when the OS reports the previous exchange's close, 0 or 1 on either side
//! (measured on a Linux runner 2026-11-27); `verifiedModules` masked, decision D5: Node counts its
//! JS modules, Rust its one executable).
//! Covered: delivery and `once` memory, an `enforce` refusal and its alternation, a document over
//! three frames, the mod lane, the turn, purge and emit routes, a misspelt route, an empty body,
//! a body that is not JSON, two requests on one kept-alive connection, a malformed head (400) and
//! an HTTP/2 preface (said once).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use ctxroute_profile::ROUTES;

mod common;
use common::{Twins, write, free_port, free_pair, start, connect};

/// Reads one HTTP response (head + `content-length` body), or everything until the peer closes.
fn response(s: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while !buf.ends_with(b"\r\n\r\n") {
        // A side that stops answering is NAMED, never an empty string (macOS 2026-12-04: Node's side
        // read as "" and nothing said whether the read timed out or the daemon closed the socket).
        match s.read(&mut byte) {
            Ok(1) => buf.push(byte[0]),
            Ok(_) => return format!("{}<closed by the daemon after {} bytes>", String::from_utf8_lossy(&buf), buf.len()),
            Err(e) => return format!("{}<read failed after {} bytes: {:?}>", String::from_utf8_lossy(&buf), buf.len(), e.kind()),
        }
    }
    let head = String::from_utf8_lossy(&buf).into_owned();
    let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length: ").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
    let mut body = vec![0u8; len];
    s.read_exact(&mut body).unwrap();
    let date_masked: String = head.lines().map(|l| if l.starts_with("Date: ") { "Date: <masked>" } else { l }).collect::<Vec<_>>().join("\r\n");
    format!("{date_masked}{}", String::from_utf8_lossy(&body))
}

fn post(route: &str, body: &str, keep: bool) -> Vec<u8> {
    let connection = if keep { "keep-alive" } else { "close" };
    format!("POST {route} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nConnection: {connection}\r\nContent-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
}

/// One exchange: the raw bytes sent on a fresh connection, the responses read back.
fn exchange(port: u16, raw: &[Vec<u8>]) -> Vec<String> {
    let mut s = connect(port);
    raw.iter()
        .map(|r| {
            s.write_all(r).unwrap();
            response(&mut s)
        })
        .collect()
}

fn mask(line: &str) -> String {
    let rest = line.split_once(' ').map_or(line, |(_, r)| r);
    // `at=` is a stack frame in Node (it holds spaces) and a source location in Rust (D31).
    let rest = match (rest.find(" at="), rest.find(" pid=")) {
        (Some(a), Some(p)) if a < p => format!("{} at=<masked>{}", &rest[..a], &rest[p..]),
        _ => rest.to_string(),
    };
    rest.split(' ')
        .map(|kv| match kv.split_once('=') {
            Some((k, _)) if k == "pid" || k.ends_with("Ms") || k == "port" || k == "remotePort" || k == "openConn" || k == "verifiedModules" => format!("{k}=<masked>"),
            _ => kv.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The socket files a rendezvous can leave (both state folders and the temp folder) and whether
/// each still accepts a connection: printed only when the duplicate-start comparison fails.
/// Measured need: on a macOS runner (2026-11-27) the duplicate Rust daemon took the rendezvous
/// that its live twin should have held, and nothing else said why.
fn socket_evidence(base: &Path) -> String {
    let mut dirs = vec![base.join("state-rust"), base.join("state-node")];
    dirs.push(std::env::temp_dir());
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(listing) = ctxroute_sys::dir::read_dir(&dir) else { continue };
        for entry in listing.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !(name.starts_with("ctxroute-") && name.ends_with(".sock")) {
                continue;
            }
            #[cfg(unix)]
            let live = std::os::unix::net::UnixStream::connect(entry.path()).map_or_else(|e| format!("refused ({e})"), |_| "accepts".to_string());
            #[cfg(not(unix))]
            let live = "not probed".to_string();
            let age = entry.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).map_or_else(|| "?".to_string(), |d| format!("{}ms", d.as_millis()));
            out.push(format!("{} {live} age={age}", entry.path().display()));
        }
    }
    if out.is_empty() { "none".to_string() } else { out.join("; ") }
}

/// Every process the OS says holds `port`, printed only when a comparison fails. Measured need:
/// macOS 2026-12-04, Node's side answered "" within 2.4 s and nothing said whether Node held its
/// port or another process did (the port probe of `reserve` binds with the std's SO_REUSEADDR).
fn port_evidence(port: u16) -> String {
    #[cfg(unix)]
    let run = Command::new("lsof").args(["-nP", &format!("-iTCP:{port}")]).output();
    #[cfg(windows)]
    let run = Command::new("netstat").args(["-ano", "-p", "TCP"]).output();
    match run {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout).into_owned();
            let needle = format!(":{port}");
            let lines: Vec<&str> = text.lines().filter(|l| l.contains(&needle) || l.starts_with("COMMAND")).collect();
            if lines.is_empty() { format!("nobody holds {port}") } else { lines.join(" | ") }
        }
        Err(e) => format!("not measured: {e}"),
    }
}

/// The decision the duplicate start can only exercise on macOS, judged on every OS: a probed
/// rendezvous refusal (a socket file) gives way to a port failure; an unprobed one never does.
#[test]
fn a_probed_rendezvous_refusal_gives_way_to_a_port_failure() {
    use ctxroute_daemon::says_rendezvous_refusal as says;
    assert!(!says(true, true), "a probed refusal was said over a port failure");
    assert!(says(true, false) && says(false, true) && says(false, false), "a refusal Node says was hidden");
}

fn journal(state: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(state.join("ctxroute-daemon.log")).unwrap_or_default();
    // `loop-block` says Node's ONE thread was blocked while connections waited; the Rust daemon
    // has no event loop to block (connections never wait on the engine's work), so the line has
    // no Rust counterpart (decision D52). `code-unchanged` answers a kernel event in the folder of
    // the daemon's OWN code, which differs by design (D5: Node watches its modules, Rust its
    // executable, here the build folder other tests write into): measured on a macOS runner
    // 2026-11-27, Rust journaled a neighbour's write that Node's folder never saw.
    // Every other line is compared.
    text.lines()
        .filter(|l| !l.is_empty() && !l.contains(" event=loop-block ") && !l.contains(" event=code-unchanged "))
        .map(mask)
        .collect()
}

/// Both journals (Rust, Node) under `base`, read once they agree or after a 5 s ceiling.
/// A `socket-cut` line is written when a daemon sees the connection CLOSE, after the client
/// already holds its answer.
/// WARNING: never read them once and compare: measured on a CI runner 2026-11-27, Node had
/// journaled the two cut sockets of the HTTP/2 cases and Rust not yet (the same lines, later).
/// A real difference still fails: it never converges.
fn settled_journals(base: &Path) -> (Vec<String>, Vec<String>) {
    let ceiling = Instant::now() + Duration::from_secs(5);
    loop {
        let pair = (journal(&base.join("state-rust")), journal(&base.join("state-node")));
        if pair.0 == pair.1 || Instant::now() > ceiling {
            return pair;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn daemon_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-daemon-diff-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    write(&base, "config.json", r#"{"http":{"listeners":1}}"#);
    write(&base, "file/dumb.md", "---\nmatch: src/\nmode: dumb\n---\ndumb body");
    write(&base, "file/once.md", "---\nmatch: src/\nmode: once\n---\nonce body");
    write(&base, "file/enforce.md", "---\nmatch: deny/\nmode: dumb\nenforce: true\n---\nrefusal body");
    let big: String = (0..90).map(|i| format!("line {i} of a document split over the frames of one invocation\n")).collect();
    write(&base, "file/big.md", &format!("---\nmatch: big/\nmode: dumb\n---\n# Big\n{big}"));
    std::fs::create_dir_all(base.join("mcp")).unwrap();
    std::fs::create_dir_all(base.join("skills")).unwrap();
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let (node_port, rust_port) = (free_port(), free_port());
    let mut node = Command::new("node");
    node.arg(repo.join("src").join("hooks").join("http-daemon.js"));
    let mut tree = Twins(base.clone(), Vec::new());
    tree.1.push(start(node, &base, "node", node_port));
    tree.1.push(start({ let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("daemon"); c }, &base, "rust", rust_port));

    let edit = |path: &str, id: &str| format!(r#"{{"tool_name":"Edit","tool_input":{{"file_path":"/repo/{path}"}},"session_id":"s1","tool_use_id":"{id}","cwd":"/repo"}}"#);
    let frame = |k: u32, n: u32| format!("{}?frame={k}&frames={n}", ROUTES.gate);
    let mut cases: Vec<Vec<Vec<u8>>> = vec![
        vec![post(&frame(1, 1), &edit("src/a.js", "t1"), false)],
        vec![post(&frame(1, 1), &edit("src/a.js", "t2"), false)],
        vec![post(&frame(1, 1), &edit("deny/x", "t3"), false)],
        vec![post(&frame(1, 1), &edit("deny/x", "t4"), false)],
    ];
    for k in 1..=3 {
        cases.push(vec![post(&frame(k, 3), &edit("big/x", "t5"), false)]);
    }
    cases.extend([
        vec![post(&format!("{}?harness=claudeCode", ROUTES.r#mod), &edit("src/m.js", "t6"), false)],
        vec![post(&format!("{}?harness=nobody", ROUTES.r#mod), &edit("src/m.js", "t11"), false)],
        vec![post(ROUTES.turn, r#"{"session_id":"s1","hook_event_name":"UserPromptSubmit"}"#, false)],
        vec![post(ROUTES.emit, &edit("src/e.js", "t7"), false)],
        vec![post(ROUTES.purge, r#"{"session_id":"s1"}"#, false)],
        vec![post("/nope", &edit("src/n.js", "t8"), false)],
        vec![post(&frame(1, 1), "", false)],
        vec![post(&frame(1, 1), "not json", false)],
        vec![post(&frame(1, 1), &edit("src/k.js", "t9"), true), post(&frame(1, 1), &edit("src/k.js", "t10"), false)],
        vec![b"BAD\r\n\r\n".to_vec()],
        vec![b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n".to_vec()],
        vec![b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n".to_vec()],
    ]);
    let (mut spoke, mut denied) = (0, 0);
    for raw in &cases {
        let expected = exchange(node_port, raw);
        let got = exchange(rust_port, raw);
        let shown = String::from_utf8_lossy(&raw[0]).into_owned();
        // A silent side is unreadable without its journal (macOS 2026-12-04: Node answered "" and
        // nothing said why), so a divergence prints both daemons' lifecycle journals.
        // The evidence is gathered only on a divergence (an assert's message is built on failure).
        assert!(got == expected, "answers to {shown}\n  rust: {got:?}\n  node: {expected:?}\nnode process: {:?}\nnode port {node_port}: {}\nrust port {rust_port}: {}\nrendezvous: {}\nnode journal: {:?}\nrust journal: {:?}", tree.1[0].try_wait(), port_evidence(node_port), port_evidence(rust_port), socket_evidence(&base), journal(&base.join("state-node")), journal(&base.join("state-rust")));
        spoke += got.iter().filter(|a| a.contains("additionalContext")).count();
        denied += got.iter().filter(|a| a.contains("\"deny\"")).count();
    }
    assert!(spoke >= 6 && denied == 1, "spoke {spoke}, denied {denied}: the comparison did not exercise delivery and refusal");
    let (rust_journal, node_journal) = settled_journals(&base);
    assert!(node_journal.iter().any(|l| l.starts_with("event=start ")), "the Node daemon journaled no start: {node_journal:?}");
    assert_eq!(rust_journal, node_journal, "lifecycle journals");

    // A second daemon over the same state and port: the port is taken and the rendezvous is
    // owned by a live daemon. Both must refuse, say so in the journal, and exit 1.
    let mut node_again = Command::new("node");
    node_again.arg(repo.join("src").join("hooks").join("http-daemon.js"));
    let before = socket_evidence(&base);
    let node_code = exit_within(start(node_again, &base, "node", node_port));
    let rust_code = exit_within(start({ let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("daemon"); c }, &base, "rust", rust_port));
    assert_eq!(rust_code, node_code, "exit code of a duplicate daemon");
    assert_ne!(node_code, 0, "a duplicate Node daemon kept running");
    let (rust_journal, node_journal) = settled_journals(&base);
    assert!(node_journal.iter().any(|l| l.starts_with("event=bind-refused ")), "no refusal journaled: {node_journal:?}");
    assert_eq!(rust_journal, node_journal, "lifecycle journals after a duplicate start; rendezvous files BEFORE: {before} AFTER: {}", socket_evidence(&base));

    // Only the port taken (own state, so a free rendezvous): the port lane's refusal is said.
    let mut node_port_only = Command::new("node");
    node_port_only.arg(repo.join("src").join("hooks").join("http-daemon.js"));
    let node_code = exit_within(start(node_port_only, &base, "node-port", node_port));
    let rust_code = exit_within(start({ let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("daemon"); c }, &base, "rust-port", rust_port));
    assert_eq!(rust_code, node_code, "exit code of a daemon whose port is taken");
    let (rust_journal, node_journal) = (journal(&base.join("state-rust-port")), journal(&base.join("state-node-port")));
    assert!(node_journal.iter().any(|l| l.starts_with("event=bind-refused lane=port")), "no port refusal journaled: {node_journal:?}");
    assert_eq!(rust_journal, node_journal, "lifecycle journals of a daemon whose port is taken");
}

/// The exit code of a daemon expected to leave on its own (bounded at 6 s, then killed).
fn exit_within(mut child: Child) -> i32 {
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code().unwrap_or(-1);
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the duplicate daemon did not leave within 6 s");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Controlled concurrency: the 8 frames of two invocations (16 connections) hit each daemon AT
/// ONCE, from 16 threads released together. Arrival order is the kernel's, so the comparison is
/// on the MULTISET of answers (sorted), then on the state they leave: the next action of the
/// session must be answered identically (its `once` memory). The two invocations belong to two
/// sessions: within ONE scope, carryover lets an invocation harvest the other's unserved chunks
/// depending on arrival order, so even Node alone answers differently from run to run there.
#[test]
fn concurrent_frames_equal_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-daemon-burst-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    write(&base, "config.json", r#"{"http":{"listeners":1}}"#);
    write(&base, "file/once.md", "---\nmatch: big/\nmode: once\n---\nonce body");
    let big: String = (0..1200).map(|i| format!("line {i} of a document split over the frames of one invocation\n")).collect();
    write(&base, "file/big.md", &format!("---\nmatch: big/\nmode: dumb\n---\n# Big\n{big}"));
    std::fs::create_dir_all(base.join("mcp")).unwrap();
    std::fs::create_dir_all(base.join("skills")).unwrap();
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let (node_port, rust_port) = (free_port(), free_port());
    let mut node = Command::new("node");
    node.arg(repo.join("src").join("hooks").join("http-daemon.js"));
    let mut tree = Twins(base.clone(), Vec::new());
    tree.1.push(start(node, &base, "node", node_port));
    tree.1.push(start({ let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("daemon"); c }, &base, "rust", rust_port));
    let edit = |id: &str, session: &str| format!(r#"{{"tool_name":"Edit","tool_input":{{"file_path":"/repo/big/x"}},"session_id":"{session}","tool_use_id":"{id}","cwd":"/repo"}}"#);
    let burst = |port: u16| -> Vec<String> {
        drop(connect(port));
        let gate = std::sync::Arc::new(std::sync::Barrier::new(16));
        let threads: Vec<_> = (0..16u32)
            .map(|i| {
                let gate = gate.clone();
                let (id, session, k) = if i < 8 { ("b1", "s1", i + 1) } else { ("b2", "s2", i - 7) };
                let raw = post(&format!("{}?frame={k}&frames=8", ROUTES.gate), &edit(id, session), false);
                std::thread::spawn(move || {
                    let mut s = connect(port);
                    gate.wait();
                    s.write_all(&raw).unwrap();
                    response(&mut s)
                })
            })
            .collect();
        let mut answers: Vec<String> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        answers.sort();
        answers
    };
    let (node_answers, rust_answers) = (burst(node_port), burst(rust_port));
    assert_eq!(rust_answers, node_answers, "the multiset of answers to a burst of 16 frames");
    let chunks = node_answers.iter().filter(|a| a.contains("additionalContext")).count();
    assert!(chunks >= 14, "anti-vacuity: only {chunks} answer(s) carried a chunk");
    let after = |port: u16| exchange(port, &[post(&format!("{}?frame=1&frames=1", ROUTES.gate), &edit("b3", "s1"), false)]);
    assert_eq!(after(rust_port), after(node_port), "the next action after the burst (the state it left)");
    let (rust_journal, node_journal) = settled_journals(&base);
    assert_eq!(rust_journal, node_journal, "lifecycle journals");
}

/// `http.listeners: 2` opens two sockets over ONE memory: the frames of one invocation and the
/// `once` memory reach the same tables whichever socket they arrive on (Node's state owner,
/// `owner-ops.js`; Rust's one engine thread, decision D51). Twice: on the main thread, and with
/// `http.workers: 2` (Node's server threads asking the state-owner thread).
#[test]
fn listeners_share_one_memory_equal_node() {
    share_one_memory("main", r#"{"http":{"listeners":2}}"#, "workers=0");
}

#[test]
fn worker_threads_share_one_memory_equal_node() {
    share_one_memory("workers", r#"{"http":{"listeners":2,"workers":2}}"#, "workers=2");
}

fn share_one_memory(tag: &str, config: &str, witness: &str) {
    let base = std::env::temp_dir().join(format!("ctxroute-daemon-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    write(&base, "config.json", config);
    write(&base, "file/once.md", "---\nmatch: src/\nmode: once\n---\nonce body");
    let big: String = (0..90).map(|i| format!("line {i} of a document split over the frames of one invocation\n")).collect();
    write(&base, "file/big.md", &format!("---\nmatch: big/\nmode: dumb\n---\n# Big\n{big}"));
    std::fs::create_dir_all(base.join("mcp")).unwrap();
    std::fs::create_dir_all(base.join("skills")).unwrap();
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let node_port = free_pair();
    let rust_port = free_pair();
    let mut node = Command::new("node");
    node.arg(repo.join("src").join("hooks").join("http-daemon.js"));
    let mut tree = Twins(base.clone(), Vec::new());
    tree.1.push(start(node, &base, "node", node_port));
    tree.1.push(start({ let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("daemon"); c }, &base, "rust", rust_port));
    let edit = |path: &str, id: &str| format!(r#"{{"tool_name":"Edit","tool_input":{{"file_path":"/repo/{path}"}},"session_id":"s1","tool_use_id":"{id}","cwd":"/repo"}}"#);
    // (socket offset, route, body): consecutive requests alternate between the two sockets.
    let cases = [
        (0, format!("{}?frame=1&frames=1", ROUTES.gate), edit("src/a.js", "p1")),
        (1, format!("{}?frame=1&frames=1", ROUTES.gate), edit("src/a.js", "p2")),
        (1, format!("{}?frame=1&frames=3", ROUTES.gate), edit("big/x", "p3")),
        (0, format!("{}?frame=2&frames=3", ROUTES.gate), edit("big/x", "p3")),
        (1, format!("{}?frame=3&frames=3", ROUTES.gate), edit("big/x", "p3")),
    ];
    let mut seen = Vec::new();
    for (offset, route, body) in &cases {
        let expected = exchange(node_port + offset, &[post(route, body, false)]);
        let got = exchange(rust_port + offset, &[post(route, body, false)]);
        assert_eq!(got, expected, "answers to {route} on socket {offset}");
        seen.push(got.concat());
    }
    assert!(seen[0].contains("once body") && !seen[1].contains("once body"), "the once memory was not shared across sockets");
    assert!(seen[4].contains("all 3 chunk(s) delivered"), "the frames of one invocation were not counted across sockets: {}", seen[4]);
    let (rust_journal, node_journal) = settled_journals(&base);
    assert!(node_journal.iter().any(|l| l.contains("listeners=2") && l.contains(witness)), "the Node daemon did not start as declared: {node_journal:?}");
    assert_eq!(rust_journal, node_journal, "lifecycle journals");
}

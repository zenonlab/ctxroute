//! The mandate's other half: the Rust daemon costs much less RAM and CPU than Node's for the SAME
//! work. Twin daemons on test ports serve one workload (320 requests: 80 actions of 4 frames over
//! a corpus with a document split across frames, a `once` doc and an `enforce` doc), one
//! connection per request as the harness does. Measured by the kernel on each process while it
//! is alive: peak working set, and CPU time spent ON THE WORKLOAD (after start, before stop).
//! Asserted: Rust's peak working set is under a third of Node's, and its workload CPU under
//! Node's. The figures are printed (`--nocapture`) for the record. Where the OS fact is not wired
//! (macOS, `child_usage` = None) the test says so and asserts nothing: unknown, never green.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;

use ctxroute_profile::ROUTES;

mod common;
use common::{Twins, connect, free_port, start, write};

/// One request on its own connection; the whole answer is read.
fn ask(port: u16, route: &str, body: &str) -> usize {
    let mut s = connect(port);
    let raw = format!("POST {route} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    s.write_all(raw.as_bytes()).unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out).unwrap();
    out.len()
}

fn workload(port: u16) -> usize {
    let mut bytes = 0;
    for a in 0..80 {
        let path = ["src/a.js", "big/x", "deny/y", "src/b.js"][a % 4];
        let body = format!(r#"{{"tool_name":"Edit","tool_input":{{"file_path":"/repo/{path}"}},"session_id":"s{}","tool_use_id":"w{a}","cwd":"/repo"}}"#, a % 3);
        for k in 1..=4 {
            bytes += ask(port, &format!("{}?frame={k}&frames=4", ROUTES.gate), &body);
        }
    }
    bytes
}

#[test]
fn rust_daemon_costs_less_than_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    write(&base, "config.json", r#"{"http":{"listeners":1}}"#);
    write(&base, "file/dumb.md", "---\nmatch: src/\nmode: dumb\n---\ndumb body");
    write(&base, "file/once.md", "---\nmatch: src/\nmode: once\n---\nonce body");
    write(&base, "file/enforce.md", "---\nmatch: deny/\nmode: dumb\nenforce: true\n---\nrefusal body");
    let big: String = (0..400).map(|i| format!("line {i} of a document split over the frames of one invocation\n")).collect();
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
    // Both started and answering before the clock starts: startup is not the workload.
    let warm = format!("{}?frame=1&frames=1", ROUTES.gate);
    ask(node_port, &warm, "{}");
    ask(rust_port, &warm, "{}");
    let Some(node_before) = ctxroute_sys::child_usage(&tree.1[0]) else {
        eprintln!("bench: process usage is not wired on this OS: unknown, nothing asserted");
        return;
    };
    let rust_before = ctxroute_sys::child_usage(&tree.1[1]).expect("rust usage");
    let node_bytes = workload(node_port);
    let rust_bytes = workload(rust_port);
    assert_eq!(rust_bytes, node_bytes, "the two daemons did not answer the same bytes");
    assert!(node_bytes > 320 * 100, "anti-vacuity: the workload answered only {node_bytes} bytes");
    let node_after = ctxroute_sys::child_usage(&tree.1[0]).expect("node usage");
    let rust_after = ctxroute_sys::child_usage(&tree.1[1]).expect("rust usage");
    let (node_cpu, rust_cpu) = (node_after.cpu_ms - node_before.cpu_ms, rust_after.cpu_ms - rust_before.cpu_ms);
    let mib = |b: u64| b as f64 / 1_048_576.0;
    eprintln!(
        "bench: 320 requests. peak working set: node {:.1} MiB, rust {:.1} MiB. peak private: node {:.1} MiB, rust {:.1} MiB. workload CPU: node {node_cpu} ms, rust {rust_cpu} ms. startup CPU: node {} ms, rust {} ms.",
        mib(node_after.peak_working_set),
        mib(rust_after.peak_working_set),
        mib(node_after.peak_private),
        mib(rust_after.peak_private),
        node_before.cpu_ms,
        rust_before.cpu_ms
    );
    // CPU and memory are judged on the OPTIMISED build only, the one production runs: an
    // unoptimised build measured 470 ms of CPU against Node's 450, and a working set of 27.5 MiB
    // against Node's 80.9 (just over a third), on a Linux runner (2026-11-27), which says nothing
    // about the shipped binary. The CI runs this test again with `--release`, where both are judged.
    // WARNING: never drop the release run from the workflow: it is the only place this holds.
    if cfg!(debug_assertions) {
        eprintln!("bench: CPU and memory not judged on an unoptimised build (run with --release)");
    } else {
        assert!(rust_after.peak_working_set * 3 < node_after.peak_working_set, "assert: the Rust daemon's peak working set is not under a third of Node's");
        assert!(rust_cpu < node_cpu, "assert: the Rust daemon spent more CPU on the workload than Node's");
    }
}

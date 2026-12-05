//! The I/O edge judged as PROCESSES, against Node's own modules in real Node processes: the
//! deadline fires (exit 0) or holds under the same `CTXROUTE_DEADLINE_MS`, a panicking
//! `on_expire` still exits 0, a 500 KB print reaches the reader whole, and stdin payloads parse
//! to the same value or are refused alike. The Rust side runs as this test binary re-executed in
//! a child mode (`CTXROUTE_SHELL_CHILD`), so it is a real process with real pipes.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const BEGIN: &str = "<<payload>>";

/// The child modes. Does nothing in a normal test run.
#[test]
fn child() {
    let Ok(mode) = std::env::var("CTXROUTE_SHELL_CHILD") else { return };
    match mode.as_str() {
        "deadline" => {
            let _guard = ctxroute_shell::deadline::arm(None, None);
            loop {
                std::thread::park();
            }
        }
        "deadline-panic" => {
            let _guard = ctxroute_shell::deadline::arm(Some(100.0), Some(Box::new(|| panic!("on_expire failed"))));
            loop {
                std::thread::park();
            }
        }
        "print" => {
            print!("{BEGIN}");
            ctxroute_shell::print_then_exit(&"x".repeat(500_000));
        }
        "flush" => {
            print!("{BEGIN}partial, no newline");
            ctxroute_shell::exit_after_flush(3);
        }
        "stdin" => {
            let out = match ctxroute_shell::read_stdin_json() {
                Ok(v) => ctxroute_jsvalue::quote(&v),
                Err(_) => "ERR".to_string(),
            };
            print!("{BEGIN}");
            ctxroute_shell::print_then_exit(&out);
        }
        other => panic!("unknown child mode {other}"),
    }
}

fn rust_child(mode: &str, env: &[(&str, &str)]) -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["child", "--exact", "--nocapture", "--test-threads=1"]).env("CTXROUTE_SHELL_CHILD", mode).env_remove("CTXROUTE_DEADLINE_MS");
    for (k, v) in env {
        c.env(k, v);
    }
    c
}

fn node_module(name: &str) -> String {
    let root = std::env::var("CTXROUTE_NODE_ORACLE").expect("CTXROUTE_NODE_ORACLE names the Node ctxroute checkout");
    Path::new(&root).join("src").join(name).to_string_lossy().replace('\\', "/")
}

fn node_child(script: &str, env: &[(&str, &str)]) -> Command {
    let mut c = Command::new("node");
    c.arg("-e").arg(script).env_remove("CTXROUTE_DEADLINE_MS");
    for (k, v) in env {
        c.env(k, v);
    }
    c
}

/// "exit <code>" if the process ended within `ceiling`, else "alive" (and it is killed: it is
/// this test's own child).
fn fate(mut children: Vec<Child>, ceiling: Duration) -> Vec<String> {
    let end = Instant::now() + ceiling;
    let mut out = vec![String::new(); children.len()];
    while Instant::now() < end && out.iter().any(String::is_empty) {
        for (i, c) in children.iter_mut().enumerate() {
            if out[i].is_empty() {
                if let Some(s) = c.try_wait().unwrap() {
                    out[i] = format!("exit {}", s.code().unwrap_or(-1));
                }
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    for (i, c) in children.iter_mut().enumerate() {
        if out[i].is_empty() {
            let _ = c.kill();
            let _ = c.wait();
            out[i] = "alive".to_string();
        }
    }
    out
}

fn payload(out: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(out);
    text.find(BEGIN).map_or_else(|| out.to_vec(), |i| out[i + BEGIN.len()..].to_vec())
}

#[test]
fn the_deadline_fires_and_holds_like_node() {
    let values = ["150", " 150 ", "1.5e2", "0x96", "3e9", "abc", "0", "-5", "", "Infinity"];
    let quiet = || Stdio::null();
    let script = format!("require({:?}).arm(); setInterval(() => {{}}, 1e9);", node_module("deadline.js"));
    let mut kids = Vec::new();
    for v in values {
        kids.push(node_child(&script, &[("CTXROUTE_DEADLINE_MS", v)]).stdout(quiet()).stderr(quiet()).spawn().unwrap());
        kids.push(rust_child("deadline", &[("CTXROUTE_DEADLINE_MS", v)]).stdout(quiet()).stderr(quiet()).spawn().unwrap());
    }
    let panic_script = format!("require({:?}).arm({{ ms: 100, onExpire: () => {{ throw new Error('x'); }} }}); setInterval(() => {{}}, 1e9);", node_module("deadline.js"));
    kids.push(node_child(&panic_script, &[]).stdout(quiet()).stderr(quiet()).spawn().unwrap());
    kids.push(rust_child("deadline-panic", &[]).stdout(quiet()).stderr(quiet()).spawn().unwrap());
    let fates = fate(kids, Duration::from_secs(4));
    let mut fired = 0;
    for (i, pair) in fates.chunks(2).enumerate() {
        let what = values.get(i).map_or_else(|| "a panicking on_expire".to_string(), |v| format!("CTXROUTE_DEADLINE_MS={v:?}"));
        assert_eq!(pair[1], pair[0], "{what}: rust {} where node {}", pair[1], pair[0]);
        fired += usize::from(pair[0] == "exit 0");
    }
    assert_eq!(fired, 6, "the domain lost its firing cases: {fates:?}");
}

#[test]
fn a_large_print_arrives_whole() {
    let script = format!("process.stdout.write({BEGIN:?}); require({:?}).printThenExit('x'.repeat(500000));", node_module("stdout-exit.js"));
    for mut cmd in [node_child(&script, &[]), rust_child("print", &[])] {
        let out = cmd.stderr(Stdio::null()).output().unwrap();
        let body = payload(&out.stdout);
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(body.len(), 500_001, "a print was cut at {} bytes", body.len());
        assert!(body.ends_with(b"x\n"));
    }
    // A write with no newline is still in the buffer when the exit is asked: it must leave too.
    let script = format!("process.stdout.write({BEGIN:?} + 'partial, no newline'); require({:?}).exitAfterFlush(3);", node_module("stdout-exit.js"));
    for mut cmd in [node_child(&script, &[]), rust_child("flush", &[])] {
        let out = cmd.stderr(Stdio::null()).output().unwrap();
        assert_eq!((out.status.code(), payload(&out.stdout)), (Some(3), b"partial, no newline".to_vec()));
    }
}

#[test]
fn stdin_payloads_parse_like_node() {
    let inputs: Vec<Vec<u8>> = vec![
        br#"{"tool_name":"Read","tool_input":{"file_path":"a.md"}}"#.to_vec(),
        b" \n\t[1, 2.50, -0, 1e400, \"\\ud800\"] \r\n".to_vec(),
        b"\xef\xbb\xbf{}".to_vec(),
        b"{\"bad\":\"\xff\xfe\xc3 end\"}".to_vec(),
        b"".to_vec(),
        b"   ".to_vec(),
        b"{} trailing".to_vec(),
        b"{\"a\":1,}".to_vec(),
        b"\"\xe2\x82\xac\xf0\x9f\x98\x80\"".to_vec(),
        b"null".to_vec(),
    ];
    let script = format!("require({:?}).readStdinJson((v) => process.stdout.write({BEGIN:?} + JSON.stringify(v)), () => process.stdout.write({BEGIN:?} + 'ERR'));", node_module("stdin-json.js"));
    let mut errors = 0;
    for input in &inputs {
        let mut seen = Vec::new();
        for mut cmd in [node_child(&script, &[]), rust_child("stdin", &[])] {
            let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(input).unwrap();
            let mut out = Vec::new();
            child.stdout.take().unwrap().read_to_end(&mut out).unwrap();
            child.wait().unwrap();
            let body = String::from_utf8_lossy(&payload(&out)).trim_end_matches('\n').to_string();
            seen.push(body);
        }
        assert_eq!(seen[1], seen[0], "stdin {:?}: rust {} where node {}", String::from_utf8_lossy(input), seen[1], seen[0]);
        errors += usize::from(seen[0] == "ERR");
    }
    assert!((4..inputs.len()).contains(&errors), "the stdin domain lost a side: {errors} refusals");
}

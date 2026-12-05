//! A doc changed while the daemons run is served changed: its new body, its new trigger, and a
//! doc added meanwhile. Our daemon keeps the PARSED corpus in memory (`Corpus::derived`) where
//! Node re-parses on every request; this proves the kernel-reported change drops that memory, on
//! both daemons alike. Each fact is awaited (the kernel reports a change asynchronously), bounded.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;

use ctxroute_profile::ROUTES;

mod common;
use common::{Twins, connect, reserve, start, until, write};

fn ask(port: u16, path: &str, id: &str) -> String {
    let body = format!(r#"{{"tool_name":"Edit","tool_input":{{"file_path":"/repo/{path}"}},"session_id":"s-{id}","tool_use_id":"{id}","cwd":"/repo"}}"#);
    let mut s = connect(port);
    let raw = format!("POST {}?frame=1&frames=1 HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", ROUTES.gate, body.len());
    s.write_all(raw.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn a_changed_corpus_is_served_changed() {
    let base = std::env::temp_dir().join(format!("ctxroute-corpus-change-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    write(&base, "config.json", r#"{"http":{"listeners":1}}"#);
    write(&base, "file/doc.md", "---\nmatch: src/\nmode: dumb\n---\nfirst body");
    std::fs::create_dir_all(base.join("mcp")).unwrap();
    std::fs::create_dir_all(base.join("skills")).unwrap();
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let (node_port, rust_port) = (reserve(2), reserve(2));
    let mut node = Command::new("node");
    node.arg(repo.join("src").join("hooks").join("http-daemon.js"));
    let mut rust = Command::new(env!("CARGO_BIN_EXE_ctxroute"));
    rust.arg("daemon");
    let _daemons = Twins(base.clone(), vec![start(node, &base, "node", node_port), start(rust, &base, "rust", rust_port)]);
    let mut n = 0;
    let mut id = || {
        n += 1;
        format!("t{n}")
    };
    for port in [node_port, rust_port] {
        assert!(ask(port, "src/a.js", &id()).contains("first body"), "assert: the first body was not served on {port}");
    }
    // A new body, a new trigger, and a new doc.
    write(&base, "file/doc.md", "---\nmatch: lib/\nmode: dumb\n---\nsecond body");
    write(&base, "file/added.md", "---\nmatch: src/\nmode: dumb\n---\nadded body");
    for port in [node_port, rust_port] {
        until(&format!("the change served on {port}"), &mut || {
            let src = ask(port, "src/b.js", &id());
            let lib = ask(port, "lib/c.js", &id());
            src.contains("added body") && !src.contains("first body") && lib.contains("second body")
        });
    }
}

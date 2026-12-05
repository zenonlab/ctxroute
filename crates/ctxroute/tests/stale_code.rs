//! The daemon never serves code that differs from the disk (decision D5): a copy of the binary
//! runs from its own directory; a foreign file written beside it is noise (`code-unchanged`, the
//! daemon keeps serving); the binary moved away ends it with exit 90 (`stale-code-exit`, reason
//! GONE), and the invocation snapshot is written on the way out. Node's equivalent watches JS
//! modules, so this is judged on Rust alone, against the same journal vocabulary.

use std::net::TcpStream;
use std::process::Command;

mod common;
use common::{Twins, free_port, start, until, write};

#[test]
fn replaced_binary_exits_90() {
    let base = std::env::temp_dir().join(format!("ctxroute-stale-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let bin = base.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let exe = bin.join(if cfg!(windows) { "ctxroute.exe" } else { "ctxroute" });
    std::fs::copy(env!("CARGO_BIN_EXE_ctxroute"), &exe).unwrap();
    write(&base, "config.json", r#"{"http":{"listeners":1}}"#);
    let port = free_port();
    let state = base.join("state-rust");
    let journal = || std::fs::read_to_string(state.join("ctxroute-daemon.log")).unwrap_or_default();
    let mut tree = Twins(base.clone(), vec![start({ let mut c = Command::new(&exe); c.arg("daemon"); c }, &base, "rust", port)]);
    until("the start line", &mut || journal().contains("event=start ") && TcpStream::connect(("127.0.0.1", port)).is_ok());
    assert!(journal().contains("verifiedModules=1"), "the daemon vouches for no code: {}", journal());

    write(&bin, "neighbour.txt", "noise");
    until("code-unchanged", &mut || journal().contains("event=code-unchanged "));
    assert!(tree.1[0].try_wait().unwrap().is_none(), "noise beside the binary killed the daemon");

    std::fs::rename(&exe, bin.join("moved-away")).unwrap();
    let mut code = None;
    until("exit", &mut || {
        code = tree.1[0].try_wait().unwrap().map(|s| s.code());
        code.is_some()
    });
    assert_eq!(code, Some(Some(90)), "journal: {}", journal());
    let j = journal();
    assert!(j.contains("event=stale-code-exit ") && j.contains("GONE from disk"), "journal: {j}");
    assert!(state.join("daemon-invocations.json").is_file(), "assert: the invocation snapshot was not written on the way out");
}

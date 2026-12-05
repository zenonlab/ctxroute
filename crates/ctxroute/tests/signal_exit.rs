//! SIGTERM from the supervisor ends the daemon cleanly (Node's `leaveCleanly`): a `signal-exit`
//! line, exit 0, the invocation snapshot written. POSIX only: Windows has no SIGTERM, and a
//! console control event cannot be sent to a child without a shared console (decision D52).
#![cfg(unix)]

use std::net::TcpStream;
use std::process::Command;

mod common;
use common::{Twins, free_port, start, until, write};

#[test]
fn sigterm_leaves_cleanly() {
    let base = std::env::temp_dir().join(format!("ctxroute-signal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    write(&base, "config.json", r#"{"http":{"listeners":1}}"#);
    let port = free_port();
    let state = base.join("state-rust");
    let journal = || std::fs::read_to_string(state.join("ctxroute-daemon.log")).unwrap_or_default();
    let mut tree = Twins(base.clone(), vec![start({ let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("daemon"); c }, &base, "rust", port)]);
    until("the daemon to listen", &mut || TcpStream::connect(("127.0.0.1", port)).is_ok());
    let sent = Command::new("kill").args(["-TERM", &tree.1[0].id().to_string()]).status().unwrap();
    assert!(sent.success(), "kill -TERM failed");
    let mut code = None;
    until("exit", &mut || {
        code = tree.1[0].try_wait().unwrap().map(|s| s.code());
        code.is_some()
    });
    let j = journal();
    assert_eq!(code, Some(Some(0)), "journal: {j}");
    assert!(j.contains("event=signal-exit ") && j.contains("signal=SIGTERM"), "journal: {j}");
    assert!(state.join("daemon-invocations.json").is_file(), "assert: the invocation snapshot was not written on the way out");
}

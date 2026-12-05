//! The turn counter as a PROCESS against Node's `src/hooks/turn-count.js`, replaying one payload
//! sequence into twin state directories: stdout, exit code, every state file and the hooks
//! journal must be equal (declared normalisations: the journal's timestamp, stack place and pid,
//! nothing else: a JSON parse failure says what V8 says, D41). Covered: the spawn lane counting per scope
//! (main agent and sub-agent), a null payload, the client lane answered by a live owner (silent),
//! the client lane refused by the kernel (the notice, once per session, then silence), the
//! notice switched off, the framework disabled, and a payload that is not JSON.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ctxroute_jsvalue::{JsValue, object};
use ctxroute_oracle::Oracle;

mod common;
use common::{Tree, hooks_journal, pipe};

/// Every state file but the journals and the lock directories, with its bytes.
fn state_files(state: &Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = ctxroute_sys::dir::read_dir(state)
        .map(|d| {
            d.flatten()
                .filter(|e| e.path().is_file())
                .map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).unwrap_or_default()))
                .filter(|(n, _)| !n.ends_with(".log"))
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

fn spawn(mut cmd: Command, base: &Path, side: &str, args: &[String], stdin: &str) -> (i32, String) {
    cmd.args(args)
        .env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}")))
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn turn_count_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-turn-shell-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let _tree = Tree(base.clone());
    let mut oracle = Oracle::spawn().expect("oracle");
    let live = pipe("turn", "live");
    oracle.call("http.serve", &[JsValue::from(live.as_str())]).unwrap();
    oracle.call("http.next", &[object(vec![("body", JsValue::from("{\"turns\":4}"))])]).unwrap();
    let absent = pipe("turn", "absent");
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let none: Vec<String> = Vec::new();
    let client = |at: &str| vec!["--client".to_string(), at.to_string()];
    // (config, args, stdin)
    let cases: Vec<(&str, Vec<String>, &str)> = vec![
        ("{}", none.clone(), r#"{"session_id":"s1"}"#),
        ("{}", none.clone(), r#"{"session_id":"s1"}"#),
        ("{}", none.clone(), r#"{"session_id":"s1","agent_id":"a1"}"#),
        ("{}", none.clone(), "null"),
        ("{}", client(&live), r#"{"session_id":"s2"}"#),
        ("{}", client(&absent), r#"{"session_id":"s3"}"#),
        ("{}", client(&absent), r#"{"session_id":"s3"}"#),
        (r#"{"showNotification":false}"#, client(&absent), r#"{"session_id":"s4"}"#),
        (r#"{"enabled":false}"#, none.clone(), r#"{"session_id":"s5"}"#),
        ("{}", none.clone(), "not json"),
    ];
    let mut noticed = 0;
    for (config, args, stdin) in &cases {
        std::fs::write(base.join("config.json"), config).unwrap();
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join("turn-count.js"));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg("turn-count");
        if args.first().is_some_and(|a| a == "--client") && args[1] == live {
            oracle.call("http.next", &[object(vec![("body", JsValue::from("{\"turns\":4}"))])]).unwrap();
        }
        let expected = spawn(node, &base, "node", args, stdin);
        let got = spawn(rust, &base, "rust", args, stdin);
        assert_eq!(got, expected, "turn-count {args:?} on {stdin:?} under {config}");
        noticed += usize::from(got.1.contains("systemMessage"));
        assert_eq!(state_files(&base.join("state-rust")), state_files(&base.join("state-node")), "state after {args:?} on {stdin:?}");
        assert_eq!(hooks_journal(&base.join("state-rust")), hooks_journal(&base.join("state-node")), "journal after {args:?} on {stdin:?}");
    }
    let seen = oracle.call("http.received", &[]).unwrap();
    assert_eq!(seen.as_array().map_or(0, <[JsValue]>::len), 2, "both clients must have asked the live owner");
    assert_eq!(noticed, 1, "the refusal notice must be said exactly once");
    assert!(state_files(&base.join("state-rust")).iter().any(|(n, c)| n.contains("s1") && c.contains('2')), "the spawn lane never counted");
    oracle.call("http.close", &[]).unwrap();
}

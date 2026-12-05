//! The PreCompact reset as a PROCESS against Node's `src/hooks/ctxroute-reset.js`, on twin state
//! directories seeded with the same files: a sub-agent purges its own keys (and every `plan-` of
//! its scope), a master purges every file of its session, sub-agents included, another session
//! is untouched, a foreign file is untouched, a null payload and a non-JSON payload are journaled,
//! and the client lane sends the owner the same `/purge` keys. Equal: stdout, exit code, the
//! remaining files and their bytes, the journal (timestamp, place and pid aside; a parse failure says what V8 says, D41).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ctxroute_jsvalue::{JsValue, object};
use ctxroute_oracle::Oracle;
use ctxroute_store_model::STATE_STORES;

mod common;
use common::{Tree, files, hooks_journal, pipe};

fn spawn(mut cmd: Command, base: &Path, side: &str, args: &[String], stdin: &str) -> (i32, String) {
    cmd.args(args)
        .env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}")))
        .env("CTXROUTE_CONFIG_PATH", base.join("absent.json"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

fn scope(session: &str, agent: Option<&str>) -> String {
    ctxroute_lib::scope_id(&JsValue::from(session), &agent.map_or(JsValue::Undefined, JsValue::from)).to_utf8_lossy()
}

fn seed(state: &Path) {
    std::fs::create_dir_all(state).unwrap();
    for s in [scope("s1", None), scope("s1", Some("a1")), scope("s1", Some("a2")), scope("s2", None)] {
        for store in STATE_STORES.iter() {
            std::fs::write(state.join(format!("{}{s}.json", store.prefix)), format!("{{\"of\":\"{s}\"}}")).unwrap();
        }
        std::fs::write(state.join(format!("plan-{s}--inv-x.json")), "{}").unwrap();
    }
    std::fs::write(state.join("foreign.json"), "{}").unwrap();
}

#[test]
fn reset_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-reset-shell-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    seed(&base.join("state-node"));
    seed(&base.join("state-rust"));
    let before = files(&base.join("state-rust")).len();
    let mut oracle = Oracle::spawn().expect("oracle");
    let live = pipe("reset", "live");
    oracle.call("http.serve", &[JsValue::from(live.as_str())]).unwrap();
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let none: Vec<String> = Vec::new();
    let client = |at: &str| vec!["--client".to_string(), at.to_string()];
    let cases: Vec<(Vec<String>, &str)> = vec![
        (none.clone(), r#"{"session_id":"s1","agent_id":"a1"}"#),
        (none.clone(), "null"),
        (none.clone(), r#"{"session_id":"s1"}"#),
        (client(&live), r#"{"session_id":"s2"}"#),
        (client(&pipe("reset", "absent")), r#"{"session_id":"s9"}"#),
        (none.clone(), "not json"),
    ];
    let mut shrank = Vec::new();
    for (args, stdin) in &cases {
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join("ctxroute-reset.js"));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg("ctxroute-reset");
        if args.first().is_some_and(|a| a == "--client") && args[1] == live {
            oracle.call("http.next", &[object(vec![("body", JsValue::from("{}"))])]).unwrap();
        }
        let expected = spawn(node, &base, "node", args, stdin);
        let got = spawn(rust, &base, "rust", args, stdin);
        assert_eq!(got, expected, "reset {args:?} on {stdin:?}");
        assert_eq!(files(&base.join("state-rust")), files(&base.join("state-node")), "files after {args:?} on {stdin:?}");
        assert_eq!(hooks_journal(&base.join("state-rust")), hooks_journal(&base.join("state-node")), "journal after {args:?} on {stdin:?}");
        shrank.push(files(&base.join("state-rust")).len());
    }
    assert!(shrank[0] < before && shrank[2] < shrank[1], "the resets removed nothing: {before} then {shrank:?}");
    assert!(files(&base.join("state-rust")).iter().any(|(n, _)| n == "foreign.json"), "a foreign file was removed");
    let seen = oracle.call("http.received", &[]).unwrap();
    let seen = seen.as_array().unwrap();
    assert_eq!(seen.len(), 2, "both clients must have asked the owner to purge");
    assert_eq!(seen[0], seen[1], "the two purge requests differ");
    oracle.call("http.close", &[]).unwrap();
}

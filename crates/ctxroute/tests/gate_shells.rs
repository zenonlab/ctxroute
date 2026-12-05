//! The two gate shells as PROCESSES against Node's `doc-inject.js` and `codex-doc-inject.js`,
//! replaying one payload sequence into twin state directories over one corpus, one process per
//! frame as the harness spawns them: a delivery and its `once` memory, an `enforce` refusal and
//! its alternation, a document split over the three frames of one `tool_use_id`, the answer moment
//! (`PostToolUse` with a `response` doc), a null payload, the client lane answered by a live owner
//! and refused by the kernel (local fallback), and Codex with a small `--budget` (queue) and its
//! own answer moment. Equal: stdout, exit code, every state file, the journal (D41).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ctxroute_jsvalue::{JsValue, object};
use ctxroute_oracle::Oracle;

mod common;
use common::{Tree, files, hooks_journal, pipe, write};

fn spawn(mut cmd: Command, base: &Path, side: &str, args: &[String], stdin: &str) -> (i32, String) {
    cmd.args(args)
        .env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}")))
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .env("CTXROUTE_FILEDOCS_DIR", base.join("file"))
        .env("CTXROUTE_DOCS_DIR", base.join("mcp"))
        .env("CTXROUTE_SKILLS_DIR", base.join("skills"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn gate_shells_equal_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-gate-shells-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    write(&base, "config.json", "{}");
    write(&base, "file/dumb.md", "---\nmatch: src/\nmode: dumb\n---\ndumb body");
    write(&base, "file/once.md", "---\nmatch: src/\nmode: once\n---\nonce body");
    write(&base, "file/enforce.md", "---\nmatch: deny/\nmode: dumb\nenforce: true\n---\nrefusal body");
    write(&base, "file/answer.md", "---\nmatch: src/\nmode: dumb\nresponse: {\"scope\": [\"done\"]}\n---\nafter the answer body");
    let big: String = (0..90).map(|i| format!("line {i} of a document split over the frames of one invocation\n")).collect();
    write(&base, "file/big.md", &format!("---\nmatch: big/\nmode: dumb\n---\n# Big\n{big}"));
    std::fs::create_dir_all(base.join("mcp")).unwrap();
    std::fs::create_dir_all(base.join("skills")).unwrap();
    let mut oracle = Oracle::spawn().expect("oracle");
    let live = pipe("gate", "live");
    oracle.call("http.serve", &[JsValue::from(live.as_str())]).unwrap();
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let a = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let frame = |k: u32, n: u32| a(&["--frame", &k.to_string(), "--frames", &n.to_string()]);
    let edit = |path: &str, id: &str| format!(r#"{{"tool_name":"Edit","tool_input":{{"file_path":"/repo/{path}"}},"session_id":"s1","tool_use_id":"{id}","cwd":"/repo"}}"#);
    let after = r#"{"hook_event_name":"PostToolUse","tool_name":"Edit","tool_input":{"file_path":"/repo/src/a.js"},"tool_response":{"status":"done"},"session_id":"s1","tool_use_id":"t9","cwd":"/repo"}"#;
    let (live_s, absent_s) = (live.clone(), pipe("gate", "absent"));
    let mut cases: Vec<(&str, Vec<String>, String)> = vec![
        ("doc-inject", frame(1, 1), edit("src/a.js", "t1")),
        ("doc-inject", frame(1, 1), edit("src/a.js", "t2")),
        ("doc-inject", frame(1, 1), edit("deny/x", "t3")),
        ("doc-inject", frame(1, 1), edit("deny/x", "t4")),
    ];
    for k in 1..=3 {
        cases.push(("doc-inject", frame(k, 3), edit("big/x", "t5")));
    }
    cases.extend([
        ("doc-inject", frame(1, 1), after.to_string()),
        ("doc-inject", frame(1, 1), "null".to_string()),
        ("doc-inject", [frame(1, 1), a(&["--client", &live_s])].concat(), edit("src/b.js", "t6")),
        ("doc-inject", [frame(1, 1), a(&["--client", &absent_s])].concat(), edit("src/b.js", "t7")),
        ("codex-doc-inject", a(&["--budget", "400"]), edit("big/y", "c1").replace("\"s1\"", "\"s2\"")),
        ("codex-doc-inject", a(&["--budget", "400"]), edit("src/c.js", "c2").replace("\"s1\"", "\"s2\"")),
        ("codex-doc-inject", a(&[]), after.replace("\"s1\"", "\"s2\"")),
        ("codex-doc-inject", a(&[]), "null".to_string()),
    ]);
    let (mut spoke, mut denied) = (0, 0);
    for (hook, args, stdin) in &cases {
        if args.iter().any(|x| x == &live_s) {
            oracle.call("http.next", &[object(vec![("body", JsValue::from("{\"hookSpecificOutput\":{\"from\":\"owner\"}}"))])]).unwrap();
        }
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join(format!("{hook}.js")));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg(hook);
        let expected = spawn(node, &base, "node", args, stdin);
        let got = spawn(rust, &base, "rust", args, stdin);
        assert_eq!(got, expected, "{hook} {args:?} on {stdin}");
        spoke += usize::from(got.1.contains("additionalContext"));
        denied += usize::from(got.1.contains("\"deny\""));
        assert_eq!(files(&base.join("state-rust")), files(&base.join("state-node")), "state after {hook} {args:?} on {stdin}");
        assert_eq!(hooks_journal(&base.join("state-rust")), hooks_journal(&base.join("state-node")), "journal after {hook} {args:?} on {stdin}");
    }
    assert!(spoke >= 7 && denied == 1, "spoke {spoke}, denied {denied}: the comparison did not exercise delivery and refusal");
    assert_eq!(oracle.call("http.received", &[]).unwrap().as_array().map_or(0, <[JsValue]>::len), 2, "both clients must have asked the owner");
    oracle.call("http.close", &[]).unwrap();
}

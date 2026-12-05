//! The session gate as a PROCESS against Node's `src/hooks/session-inject.js`, replaying one
//! payload sequence into twin state directories over the same session corpus: the start answer
//! and its event name, a sub-agent seen through the declared harness (`--harness claudeCode`) and
//! a main-only / sub-agent-only doc, a small `--budget` that leaves docs in the queue, a null
//! payload (the queue moves, then the failure is journaled), the client lane answered by a live
//! owner and refused by the kernel (pure split), a missing docs folder, the framework disabled,
//! and a payload that is not JSON; a volume word declared (`defaultGap`) on both lanes, so the
//! delivered session docs are counted in the context's `cost-` record. Equal: stdout, exit code, every state file, the journal
//! (timestamp, place and pid aside; D31: an OS error's text is Rust's, its code is compared).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ctxroute_jsvalue::{JsValue, object};
use ctxroute_oracle::Oracle;

mod common;
use common::{Tree, files, pipe, write};

fn journal(state: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(state.join("ctxroute-hooks.log")).unwrap_or_default();
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let l = l.split_once(' ').map_or(l, |(_, r)| r);
            let l = [l.find(" at="), l.find(" pid=")].into_iter().flatten().min().map_or(l, |i| &l[..i]);
            if l.contains(" code=") { l.split(" error=").next().unwrap_or(l).to_string() + &l.split(" code=").nth(1).map(|c| format!(" code={c}")).unwrap_or_default() } else { l.to_string() }
        })
        .collect()
}

fn spawn(mut cmd: Command, base: &Path, side: &str, docs: &str, args: &[String], stdin: &str) -> (i32, String) {
    cmd.args(args)
        .env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}")))
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .env("CTXROUTE_SESSIONDOCS_DIR", base.join(docs))
        // The two matching corpora are the test's own (absent): what arms the volume count is read
        // there, never in the operator's live folders.
        .env("CTXROUTE_FILEDOCS_DIR", base.join("file"))
        .env("CTXROUTE_DOCS_DIR", base.join("mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn session_inject_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-session-shell-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    write(&base, "session/alpha.md", "# Alpha\nalpha rule for every context");
    write(&base, "session/beta.md", &format!("---\nnote: long one\n---\n# Beta\n{}", "beta line of the session corpus\n".repeat(20)));
    write(&base, "session/main-only.md", "---\ncategory: role:main\n---\nonly the main agent reads this");
    write(&base, "session/sub-only.md", "---\ncategory: role:subagent\n---\nonly a sub-agent reads this");
    write(&base, "session/empty.md", "---\nnote: nothing\n---\n   ");
    // The matching corpora exist and are empty: an ABSENT one is the declared divergence D118
    // (judged by volume_watched_differential), never the subject of this comparison.
    std::fs::create_dir_all(base.join("file")).unwrap();
    std::fs::create_dir_all(base.join("mcp")).unwrap();
    let mut oracle = Oracle::spawn().expect("oracle");
    let live = pipe("session", "live");
    oracle.call("http.serve", &[JsValue::from(live.as_str())]).unwrap();
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let a = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let (live_s, absent_s) = (live.clone(), pipe("session", "absent"));
    const GAP: &str = r#"{"defaultGap":{"chars":10}}"#;
    // (config, docs folder, args, stdin)
    let cases: Vec<(&str, &str, Vec<String>, &str)> = vec![
        ("{}", "session", a(&[]), r#"{"session_id":"s1","hook_event_name":"SessionStart"}"#),
        ("{}", "session", a(&["--harness", "claudeCode"]), r#"{"session_id":"s1","hook_event_name":"PostCompact"}"#),
        ("{}", "session", a(&["--harness", "claudeCode"]), r#"{"session_id":"s1","agent_id":"ag","agent_type":"Explore","hook_event_name":"SubagentStart"}"#),
        ("{}", "session", a(&["--budget", "700"]), r#"{"session_id":"s2"}"#),
        ("{}", "session", a(&["--budget", "700"]), r#"{"session_id":"s2","hook_event_name":""}"#),
        ("{}", "session", a(&[]), "null"),
        ("{}", "session", a(&["--client", &live_s]), r#"{"session_id":"s3"}"#),
        ("{}", "session", a(&["--client", &absent_s]), r#"{"session_id":"s4"}"#),
        ("{}", "missing", a(&[]), r#"{"session_id":"s5"}"#),
        (r#"{"enabled":false}"#, "session", a(&[]), r#"{"session_id":"s6"}"#),
        ("{}", "session", a(&[]), "not json"),
        (GAP, "session", a(&[]), r#"{"session_id":"s7","hook_event_name":"SessionStart"}"#),
        (GAP, "session", a(&["--client", &live_s]), r#"{"session_id":"s8"}"#),
    ];
    let mut spoke = 0;
    for (config, docs, args, stdin) in &cases {
        write(&base, "config.json", config);
        if args.iter().any(|x| x == &live_s) {
            oracle.call("http.next", &[object(vec![("body", JsValue::from("{\"plan\":{\"text\":\"from the owner\"}}"))])]).unwrap();
        }
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join("session-inject.js"));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg("session-inject");
        let expected = spawn(node, &base, "node", docs, args, stdin);
        let got = spawn(rust, &base, "rust", docs, args, stdin);
        assert_eq!(got, expected, "session-inject {args:?} on {stdin:?} under {config} in {docs}");
        spoke += usize::from(got.1.contains("additionalContext"));
        assert_eq!(files(&base.join("state-rust")), files(&base.join("state-node")), "state after {args:?} on {stdin:?}");
        assert_eq!(journal(&base.join("state-rust")), journal(&base.join("state-node")), "journal after {args:?} on {stdin:?}");
    }
    assert!(spoke >= 6, "only {spoke} answer(s) carried context: the comparison saw mostly silence");
    let state = files(&base.join("state-rust"));
    let counted: Vec<&str> = state.iter().map(|(n, _)| n.as_str()).filter(|n| n.starts_with("cost-")).collect();
    assert_eq!(counted, ["cost-s7.json", "cost-s8.json"], "the session docs are counted on both lanes, and only under a volume word");
    assert_eq!(oracle.call("http.received", &[]).unwrap().as_array().map_or(0, <[JsValue]>::len), 4, "both sides of both client cases must have asked the owner");
    oracle.call("http.close", &[]).unwrap();
}

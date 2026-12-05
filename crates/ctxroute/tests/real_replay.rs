//! Real actions replayed into Node's gate and ours: every line of `<CTXROUTE_REPLAY_DIR>/payloads.jsonl`
//! is one real PreToolUse payload taken from a harness transcript, sent as one frame to Node's
//! `doc-inject.js` and to `ctxroute hook doc-inject`, each with its own state dir, over the REAL
//! corpus named by the caller's `CTXROUTE_FILEDOCS_DIR`, `CTXROUTE_DOCS_DIR`,
//! `CTXROUTE_SKILLS_DIR`, `CTXROUTE_SESSIONDOCS_DIR` and `CTXROUTE_CONFIG_PATH`. Equal: stdout,
//! exit code, every state file and the journal, after EVERY action, in order.
//! RESUMABLE: one run replays actions until a 7 s budget is spent and records the next index in
//! `progress.txt`; the run that reaches the end prints `N/N identical`. A divergence fails at once
//! and names the action.
//! WARNING: the payloads hold the operator's real paths and commands: they live OUTSIDE every
//! repository, never in a tracked file. Without `CTXROUTE_REPLAY_DIR` this test says it skipped.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

mod common;
use common::{files, hooks_journal};

const CORPUS: [&str; 5] = ["CTXROUTE_FILEDOCS_DIR", "CTXROUTE_DOCS_DIR", "CTXROUTE_SKILLS_DIR", "CTXROUTE_SESSIONDOCS_DIR", "CTXROUTE_CONFIG_PATH"];

/// Starts one side on one action; both sides run at once (separate state dirs, nothing shared).
fn launch(mut cmd: Command, dir: &Path, side: &str, stdin: &str) -> Child {
    cmd.args(["--frame", "1", "--frames", "1"])
        .env("CTXROUTE_STATE_DIR", dir.join(format!("state-{side}")))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    child
}

fn finish(child: Child) -> (i32, String) {
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn real_actions_equal_node() {
    let Ok(dir) = std::env::var("CTXROUTE_REPLAY_DIR") else {
        println!("SKIPPED: CTXROUTE_REPLAY_DIR is not set (the real payloads live outside the repository)");
        return;
    };
    let dir = Path::new(&dir);
    for k in CORPUS {
        assert!(std::env::var(k).is_ok_and(|v| !v.is_empty()), "REFUSED: {k} is not set; the replay never reads a corpus it was not handed");
    }
    let repo = std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set");
    let payloads: Vec<String> = std::fs::read_to_string(dir.join("payloads.jsonl")).expect("payloads.jsonl").lines().filter(|l| !l.is_empty()).map(str::to_string).collect();
    assert!(payloads.len() >= 100, "assert: only {} payloads, a replay this small proves little", payloads.len());
    let progress = dir.join("progress.txt");
    let from: usize = std::fs::read_to_string(&progress).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    let deadline = Instant::now() + Duration::from_secs(7);
    let mut i = from;
    while i < payloads.len() && Instant::now() < deadline {
        let mut node = Command::new("node");
        node.arg(Path::new(&repo).join("src").join("hooks").join("doc-inject.js"));
        let mut rust = Command::new(env!("CARGO_BIN_EXE_ctxroute"));
        rust.args(["hook", "doc-inject"]);
        let (node_run, rust_run) = (launch(node, dir, "node", &payloads[i]), launch(rust, dir, "rust", &payloads[i]));
        let (expected, got) = (finish(node_run), finish(rust_run));
        assert_eq!(got, expected, "action {i} answered differently");
        assert_eq!(files(&dir.join("state-rust")), files(&dir.join("state-node")), "state differs after action {i}");
        assert_eq!(hooks_journal(&dir.join("state-rust")), hooks_journal(&dir.join("state-node")), "journal differs after action {i}");
        if got.1.contains("additionalContext") {
            let spoke = dir.join("spoke.txt");
            let n: usize = std::fs::read_to_string(&spoke).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
            std::fs::write(&spoke, (n + 1).to_string()).unwrap();
        }
        i += 1;
        std::fs::write(&progress, i.to_string()).unwrap();
    }
    if i == payloads.len() {
        let spoke: usize = std::fs::read_to_string(dir.join("spoke.txt")).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
        assert!(spoke > 0, "assert: no action delivered anything, the replay compared silence with silence");
        println!("DONE: {i}/{} identical, {spoke} of them delivered context", payloads.len());
    } else {
        println!("RESUME: {i}/{} identical so far", payloads.len());
    }
}

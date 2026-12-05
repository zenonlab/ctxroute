//! `wrap-up-observe` and `wrap-up-touch` as PROCESSES against Node's hook files, on twin state
//! dirs, at the debug level so every decision is journaled (`hook-trace`): observations by
//! tokens and by percent, unusable ones, a sub-agent scope; written paths absolute, relative to
//! the payload's cwd and to the process's, a notebook, an array input, an empty path, the same
//! file twice (no write), a sub-agent (keyed by session); the option off, the framework off, null
//! and a payload that is not JSON; the option off under a context that counts its volume (a
//! `cost-` record: written) and under an empty record (not written). Equal: stdout, exit code,
//! every state file, the journal.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod common;
use common::{Tree, files, hooks_journal};

fn spawn(mut cmd: Command, base: &Path, side: &str, stdin: &str) -> (i32, String) {
    cmd.current_dir(base).env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}"))).env("CTXROUTE_CONFIG_PATH", base.join("config.json")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn wrap_up_shells_equal_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-wrap-up-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let _tree = Tree(base.clone());
    let on = r#"{"wrapUp":{"enabled":true},"logging":{"level":"debug"}}"#;
    let off = r#"{"logging":{"level":"debug"}}"#;
    let framework_off = r#"{"enabled":false,"wrapUp":{"enabled":true},"logging":{"level":"debug"}}"#;
    let edit = |input: &str, extra: &str| format!(r#"{{"session_id":"s1"{extra},"tool_name":"Edit","tool_input":{input}}}"#);
    let cases: Vec<(&str, &str, String)> = vec![
        ("wrap-up-observe", on, r#"{"session_id":"s1","context":{"tokens":50000,"window":200000}}"#.into()),
        ("wrap-up-observe", on, r#"{"session_id":"s1","context":{"percent":71.9,"window":200000}}"#.into()),
        ("wrap-up-observe", on, r#"{"session_id":"s1","agent_id":"a1","context":{"tokens":10,"window":100}}"#.into()),
        ("wrap-up-observe", on, r#"{"session_id":"s1","context":{"tokens":10,"window":0}}"#.into()),
        ("wrap-up-observe", on, r#"{"session_id":"s1"}"#.into()),
        ("wrap-up-observe", off, r#"{"session_id":"s1","context":{"tokens":1,"window":10}}"#.into()),
        ("wrap-up-observe", framework_off, r#"{"session_id":"s1","context":{"tokens":1,"window":10}}"#.into()),
        ("wrap-up-observe", off, r#"{"session_id":"s9","context":{"tokens":1,"window":10}}"#.into()),
        ("wrap-up-observe", off, r#"{"session_id":"s7","context":{"tokens":1,"window":10}}"#.into()),
        ("wrap-up-observe", on, "null".into()),
        ("wrap-up-observe", on, "not json".into()),
        ("wrap-up-touch", on, edit(r#"{"file_path":"/abs/a.md"}"#, r#","cwd":"/repo""#)),
        ("wrap-up-touch", on, edit(r#"{"file_path":"docs/b.md"}"#, r#","cwd":"/repo""#)),
        ("wrap-up-touch", on, edit(r#"{"file_path":"rel/c.md"}"#, "")),
        ("wrap-up-touch", on, edit(r#"{"notebook_path":"n.ipynb","file_path":""}"#, r#","cwd":"/repo""#)),
        ("wrap-up-touch", on, edit(r#"["file_path"]"#, "")),
        ("wrap-up-touch", on, edit(r#"{"file_path":"/abs/a.md"}"#, r#","cwd":"/repo""#)),
        ("wrap-up-touch", on, edit(r#"{"file_path":"/abs/d.md"}"#, r#","agent_id":"a2""#)),
        ("wrap-up-touch", off, edit(r#"{"file_path":"/abs/e.md"}"#, "")),
        ("wrap-up-touch", framework_off, edit(r#"{"file_path":"/abs/f.md"}"#, "")),
        ("wrap-up-touch", on, "null".into()),
        ("wrap-up-touch", on, "not json".into()),
    ];
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    // Two contexts already counting their volume (a volume word is declared): one record, one empty.
    for side in ["node", "rust"] {
        let dir = base.join(format!("state-{side}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cost-s9.json"), r#"{"chars":120}"#).unwrap();
        std::fs::write(dir.join("cost-s7.json"), "{}").unwrap();
    }
    for (hook, config, stdin) in &cases {
        std::fs::write(base.join("config.json"), config).unwrap();
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join(format!("{hook}.js")));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg(hook);
        let expected = spawn(node, &base, "node", stdin);
        let got = spawn(rust, &base, "rust", stdin);
        assert_eq!(got, expected, "{hook} on {stdin}");
        assert_eq!(files(&base.join("state-rust")), files(&base.join("state-node")), "state after {hook} on {stdin}");
        assert_eq!(hooks_journal(&base.join("state-rust")), hooks_journal(&base.join("state-node")), "journal after {hook} on {stdin}");
    }
    let state = files(&base.join("state-rust"));
    let names: Vec<&str> = state.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&"wrap-up-s1.json") && names.contains(&"wrap-up-s1--agent-a1.json") && names.contains(&"touched-s1.json"), "anti-vacuity: both stores written, {names:?}");
    assert!(names.contains(&"wrap-up-s9.json") && !names.contains(&"wrap-up-s7.json"), "the window is written for a counted context only, {names:?}");
    let recorded = hooks_journal(&base.join("state-rust")).iter().filter(|l| l.contains("recorded=true")).count();
    assert_eq!(recorded, 9, "nine records written");
}

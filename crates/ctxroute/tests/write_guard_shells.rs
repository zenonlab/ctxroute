//! The two write-guard shells as PROCESSES, against Node's own hook files spawned with the same
//! stdin and environment: a broken doc blocks with the same JSON on stdout, a healthy doc, a
//! payload that is not JSON, a null payload and a path that is not a string are all exit 0 and
//! silence, and the Codex shell finds the written path inside an `apply_patch` text. An unknown
//! hook name is the binary's own named refusal (no Node counterpart: the wiring names a file).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ctxroute_jsvalue::{JsValue, object, quote};

mod common;
use common::{Tree, write};

/// Runs one process with `stdin`, answering (exit code, stdout).
fn spawn(mut cmd: Command, base: &Path, side: &str, stdin: &str) -> (i32, String) {
    cmd.env("CTXROUTE_FILEDOCS_DIR", base.join("file"))
        .env("CTXROUTE_DOCS_DIR", base.join("mcp"))
        .env("CTXROUTE_SESSIONDOCS_DIR", base.join("session"))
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

fn node_repo() -> PathBuf {
    PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"))
}

#[test]
fn write_guard_shells_equal_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-guard-shells-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    write(&base, "file/bad.md", "---\nmatch: src/\nmode: bogus\n---\nbroken body");
    write(&base, "file/ok.md", "---\nmatch: src/\nmode: once\n---\nfine body");
    let path = |rel: &str| JsValue::from(base.join(rel).to_string_lossy().as_ref());
    let claude = |p: JsValue| quote(&object(vec![("tool_name", JsValue::from("Write")), ("tool_input", object(vec![("file_path", p)]))]));
    let patch = |rel: &str| {
        let text = format!("*** Begin Patch\n*** Update File: {}\n@@\n-a\n+b\n*** End Patch\n", base.join(rel).to_string_lossy());
        quote(&object(vec![("tool_name", JsValue::from("apply_patch")), ("tool_input", object(vec![("command", JsValue::from(text.as_str()))]))]))
    };
    let cases: Vec<(&str, String)> = vec![
        ("doc-write-guard", claude(path("file/bad.md"))),
        ("doc-write-guard", claude(path("file/ok.md"))),
        ("doc-write-guard", claude(JsValue::Number(7.0))),
        ("doc-write-guard", "not json".into()),
        ("doc-write-guard", "null".into()),
        ("codex-doc-write-guard", patch("file/bad.md")),
        ("codex-doc-write-guard", patch("file/ok.md")),
        ("codex-doc-write-guard", "null".into()),
    ];
    let repo = node_repo();
    let mut blocked = 0;
    for (hook, stdin) in &cases {
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join(format!("{hook}.js")));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg(hook);
        let expected = spawn(node, &base, "node", stdin);
        let got = spawn(rust, &base, "rust", stdin);
        assert_eq!(got, expected, "{hook} on {stdin:?}");
        blocked += usize::from(got.1.contains("\"decision\":\"block\""));
    }
    assert_eq!(blocked, 2, "both shells must block their broken doc, else the comparison saw only silence");
    let (code, out) = spawn({ let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c }, &base, "rust", "{}");
    assert_eq!((code, out.as_str()), (2, ""), "an unknown hook name must be refused, not run silent");
}

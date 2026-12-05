//! `mod-endpoint` as a PROCESS against Node's `src/hooks/mod-endpoint.js`: the default endpoint,
//! a declared host and port, the port from the environment, an unknown harness, no harness, and
//! an endpoint the config refuses. Equal: stdout, exit code and the journal (D41). It reads no
//! stdin, so none is given.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod common;
use common::{Tree, hooks_journal};

fn spawn(mut cmd: Command, base: &Path, side: &str, args: &[&str], port: Option<&str>) -> (i32, String) {
    cmd.args(args).env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}"))).env("CTXROUTE_CONFIG_PATH", base.join("config.json")).env_remove("CTXROUTE_HTTP_PORT");
    if let Some(p) = port {
        cmd.env("CTXROUTE_HTTP_PORT", p);
    }
    let out = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).output().expect("spawn");
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn mod_endpoint_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-mod-endpoint-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let _tree = Tree(base.clone());
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let cases: [(&str, &[&str], Option<&str>); 7] = [
        ("{}", &["--harness", "claudeCode"], None),
        (r#"{"http":{"host":"127.0.0.9","port":4711}}"#, &["--harness", "claudeCode"], None),
        ("{}", &["--harness", "claudeCode"], Some("5123")),
        ("{}", &["--harness", "codex"], None),
        ("{}", &[], None),
        ("{}", &["--harness"], None),
        (r#"{"http":{"port":"nope"}}"#, &["--harness", "claudeCode"], None),
    ];
    let mut urls = 0;
    for (config, args, port) in cases {
        std::fs::write(base.join("config.json"), config).unwrap();
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join("mod-endpoint.js"));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg("mod-endpoint");
        let expected = spawn(node, &base, "node", args, port);
        let got = spawn(rust, &base, "rust", args, port);
        assert_eq!(got, expected, "{config} {args:?} {port:?}");
        urls += usize::from(got.1.contains("?harness=claudeCode"));
        assert_eq!(hooks_journal(&base.join("state-rust")), hooks_journal(&base.join("state-node")), "journal after {config} {args:?} {port:?}");
    }
    assert_eq!(urls, 3, "the comparison must print three URLs");
    assert_eq!(hooks_journal(&base.join("state-rust")).len(), 4, "four refusals must be journaled");
}

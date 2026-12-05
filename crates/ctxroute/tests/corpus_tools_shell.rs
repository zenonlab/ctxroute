//! The four fleet-corpus tools as PROCESSES against Node's tool files, on one throwaway fleet
//! (docs crossing in all three families, an invalid doc, a doc without frontmatter but with a
//! source tag, a project-anchored pattern, a bare wildcard, per-entry rules), a config with
//! skills, a filter list and a lint level, MCP servers with and without doc, and a transcript
//! corpus: every argument form each tool reads, and each NOT MEASURED / hollow-fleet branch.
//! Equal: stdout, stderr and the exit code, byte for byte. Every `CTXROUTE_*` variable of the
//! calling shell is removed, so neither side can read the real fleet.

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Tree, put};

fn doc(front: &str, body: &str) -> String {
    if front.is_empty() { format!("{body}\n") } else { format!("---\n{front}\n---\n{body}\n") }
}

/// The throwaway fleet: hooks/docs, the MCP docs, home, transcripts, config.
fn fleet(base: &Path) {
    let d = base.join("hooks").join("docs");
    put(&d.join("a.md"), &doc("match: src/\nmode: dumb", "Folder doc."));
    put(&d.join("b.md"), &doc("match: src/api/", "Child folder doc."));
    put(&d.join("c.md"), &doc("match: api.js", "File doc."));
    put(&d.join("d.md"), &doc("match: lib/api.js", "Longer file doc."));
    put(&d.join("e.md"), &doc("match: same.txt\nscope: [\"deploy\"]", "First twin."));
    put(&d.join("f.md"), &doc("match: same.txt", "Second twin."));
    put(&d.join("g.md"), &doc("mach: typo.js", "Misspelt key."));
    put(&d.join("h.md"), &doc("", "No frontmatter.\n[source: docs/h.md]"));
    put(&d.join("sub").join("i.md"), &doc("match: acme/src/", "Project anchored."));
    put(&d.join("j.md"), &doc("tool: [\"*\"]", "Bare wildcard."));
    put(&d.join("k.md"), &doc("rules: [{\"pattern\":\"x.ts\",\"scope\":[\"build\"]},{\"pattern\":\"y.ts\"}]", "Per-entry rules.\n  [source: skill/acme]  "));
    // Near-miss source tags: `skill/` right after the colon, `.md` alone, a `]` inside.
    put(&d.join("m.md"), &doc("match: m.js", "[source:skill/x]\n[source:.md]\n[source: a]b.md]"));
    put(&d.join("l.md"), &doc("match: tool.md\nscope: [\"mcp__srv\"]", "Scope inside a tool name."));
    put(&base.join("mcpdocs").join("srv.md"), "Server doc.\n");
    put(&base.join("home").join(".claude.json"), r#"{"mcpServers":{"srv":{},"undocumented":{}}}"#);
    put(&base.join("home").join(".mcp.json"), r#"{"mcpServers":{"srv":{},"other":{}}}"#);
    let call = |name: &str| format!("{{\"message\":{{\"content\":[{{\"type\":\"tool_use\",\"id\":\"x\",\"name\":\"{name}\",\"input\":{{}}}}]}}}}\n");
    put(&base.join("transcripts").join("p").join("one.jsonl"), &format!("{}{}", call("mcp__srv__tool"), call("Read")));
    // Seven tools inside `mcp__srv`: the report shows the first six only.
    let many: String = (1..=7).map(|i| call(&format!("mcp__srv__t{i}"))).collect();
    put(&base.join("transcripts").join("two.jsonl"), &format!("{}{many}", call("Bash")));
    put(&base.join("transcripts").join("notes.txt"), "ignored");
    config(base, r#"{"skills":{"acme":{"match":"acme","scope":["mcp__srv"],"rules":[{"pattern":"Acme.Core","scope":["Bash"]}]}},"filterList":["srv"],"lint":{"level":"info"}}"#);
}

fn config(base: &Path, text: &str) {
    put(&base.join("config.json"), text);
}

/// One run: (code, stdout, stderr).
fn run(mut cmd: Command, base: &Path) -> (i32, String, String) {
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
        cmd.env_remove(k);
    }
    cmd.current_dir(base)
        .env("CTXROUTE_FLEET_HOOKS_DIR", base.join("hooks"))
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .env("CTXROUTE_HOME", base.join("home"))
        .env("CTXROUTE_DOCS_DIR", base.join("mcpdocs"))
        .env("CTXROUTE_TRANSCRIPTS_DIR", base.join("transcripts"));
    let out = cmd.output().expect("spawn");
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

fn both(base: &Path, tool: &str, args: &[&str]) -> (i32, String, String) {
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let mut node = Command::new("node");
    node.arg(repo.join("tools").join(format!("{tool}.js"))).args(args);
    let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("corpus-tools"); c };
    rust.arg(tool).args(args);
    let expected = run(node, base);
    let got = run(rust, base);
    assert_eq!(got, expected, "{tool} {args:?}");
    got
}

fn world(tag: &str) -> (PathBuf, Tree) {
    let base = std::env::temp_dir().join(format!("ctxroute-ct-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    fleet(&base);
    (base.clone(), Tree(base))
}

#[test]
fn check_collisions_equals_node() {
    let (base, _t) = world("coll");
    let text = both(&base, "check-collisions", &[]);
    for family in ["Probable parent/child", "Ambiguous", "Potential duplicate"] {
        assert!(text.1.contains(family), "anti-vacuity: the {family} family is exercised:\n{}", text.1);
    }
    both(&base, "check-collisions", &["--json"]);
    std::fs::remove_dir_all(base.join("hooks").join("docs")).unwrap();
    put(&base.join("hooks").join("docs").join("solo.md"), &doc("match: solo.js", "Alone."));
    let none = both(&base, "check-collisions", &[]);
    assert!(none.1.contains("No cross-over detected."), "anti-vacuity: the empty verdict");
    both(&base, "check-collisions", &["--json"]);
}

#[test]
fn lint_corpus_equals_node() {
    let (base, _t) = world("lint");
    let full = both(&base, "lint-corpus", &[]);
    assert_eq!(full.0, 1, "anti-vacuity: the fleet has errors");
    assert!(full.2.contains("[") && full.1.contains("fleet lint"), "anti-vacuity: findings on both streams");
    for args in [&["--quiet"][..], &["--level", "warn"], &["--level", "error"], &["--level", "off"], &["--level"], &["--level", "nonsense"]] {
        both(&base, "lint-corpus", args);
    }
    config(&base, "not json");
    both(&base, "lint-corpus", &[]);
    config(&base, r#"{"skills":["acme"],"filterList":"srv"}"#);
    both(&base, "lint-corpus", &[]);
    // A healthy fleet: one valid doc, its server documented.
    std::fs::remove_dir_all(base.join("hooks").join("docs")).unwrap();
    put(&base.join("hooks").join("docs").join("ok.md"), &doc("match: ok.js", "Fine.\n[source: docs/ok.md]"));
    config(&base, r#"{"filterList":["srv","undocumented","other"]}"#);
    both(&base, "lint-corpus", &[]);
    both(&base, "lint-corpus", &["--level", "info"]);
    // A hollow fleet: no rule at all is exit 2, never a green lint.
    std::fs::remove_dir_all(base.join("hooks").join("docs")).unwrap();
    let hollow = both(&base, "lint-corpus", &[]);
    assert_eq!(hollow.0, 2, "anti-vacuity: the hollow fleet is refused");
}

#[test]
fn scope_reach_equals_node() {
    let (base, _t) = world("reach");
    let measured = both(&base, "scope-reach", &[]);
    assert!(measured.1.contains("patterns living INSIDE a real tool name : ") && measured.1.contains("mcp__srv__tool"), "anti-vacuity: a collision is found:\n{}", measured.1);
    config(&base, "not json");
    both(&base, "scope-reach", &[]);
    std::fs::remove_dir_all(base.join("transcripts")).unwrap();
    put(&base.join("transcripts").join("empty.jsonl"), "{\"type\":\"text\"}\n");
    assert_eq!(both(&base, "scope-reach", &[]).0, 2);
    std::fs::remove_dir_all(base.join("transcripts")).unwrap();
    assert_eq!(both(&base, "scope-reach", &[]).0, 2);
    std::fs::remove_dir_all(base.join("hooks")).unwrap();
    assert_eq!(both(&base, "scope-reach", &[]).0, 2);
}

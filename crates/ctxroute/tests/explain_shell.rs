//! `explain` as a PROCESS against Node's `tools/explain.js`, on one throwaway fleet: a doc for
//! every verdict `diagnose` can give (path match, tool match, tool not targeted, wildcard trap,
//! `keys` silence on both axes, `scope` unsatisfied, `exclude`, no pattern with its tested
//! contexts, git command, invalid frontmatter, `inject: never`, empty body, inert trigger, no
//! trigger), a filter list, a `response` doc, a `cost` doc, and every flag (`--tool`, `--input`,
//! `--file`, `--doc`, `--cwd`, `--json`, `--response`), including the three exit-2 paths.
//! Equal: stdout, stderr and the exit code, byte for byte. Every `CTXROUTE_*` variable of the
//! calling shell is removed, so neither side reads the real fleet or writes the real state.

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Tree, put};

fn doc(front: &str, body: &str) -> String {
    format!("---\n{front}\n---\n{body}\n")
}

fn fleet(base: &Path) {
    let d = base.join("filedocs");
    put(&d.join("api.md"), &doc("match: src/api.js", "Api doc."));
    put(&d.join("webfetch.md"), &doc("tool: [\"WebFetch\"]", "Fetch doc."));
    put(&d.join("wild.md"), &doc("tool: [\"*\"]\nscope: [\"docker run\"]", "Docker doc."));
    put(&d.join("toolkeys.md"), &doc("tool: [\"Bash\"]\nscope: [\"deploy\"]\nkeys: [\"-command\"]", "Tool keys doc."));
    put(&d.join("toolexcl.md"), &doc("tool: [\"Bash\"]\nexclude: [\"Bash\"]", "Tool exclude doc."));
    put(&d.join("pathkeys.md"), &doc("match: secret.txt\nkeys: [\"-command\",\"-commandPaths\"]", "Path keys doc."));
    put(&d.join("scoped.md"), &doc("match: lib/\nscope: [\"prod\"]", "Scoped doc."));
    put(&d.join("excluded.md"), &doc("match: lib/\nexclude: [\"vendor\"]", "Excluded doc."));
    put(&d.join("invalid.md"), &doc("mach: typo.js", "Invalid doc."));
    put(&d.join("never.md"), &doc("match: src/\ninject: never", "Never doc."));
    put(&d.join("empty.md"), &doc("match: src/", "  "));
    put(&d.join("inert.md"), &doc("mode: dumb", "Inert doc."));
    put(&d.join("answer.md"), &doc("match: src/api.js\nresponse: {\"scope\":[\"ERROR\"]}", "Answer doc."));
    put(&d.join("heavy.md"), &doc("match: src/api.js\ncost: 1", &"Heavy doc line.\n".repeat(20)));
    put(&d.join("filtered.md"), &doc("tool: [\"WebFetch\"]\nscope: [\"example\"]", "Filtered doc."));
    put(&d.join("tiered.md"), &doc("match: src/tier.js\nmode: once\ntiers: [{\"share\": \"30%\", \"mode\": \"dumb\"}, {\"share\": \"70%\", \"enforce\": \"lock\"}]", "Tiered doc."));
    put(&base.join("config.json"), r#"{"filterMode":"exclude","filterList":["WebSearch"],"frames":4}"#);
    std::fs::create_dir_all(base.join("mcpdocs")).unwrap();
    std::fs::create_dir_all(base.join("skills")).unwrap();
    std::fs::create_dir_all(base.join("state")).unwrap();
}

fn run(mut cmd: Command, base: &Path) -> (i32, String, String) {
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
        cmd.env_remove(k);
    }
    cmd.current_dir(base)
        .env("CTXROUTE_FILEDOCS_DIR", base.join("filedocs"))
        .env("CTXROUTE_FLEET_HOOKS_DIR", base.join("hooks"))
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .env("CTXROUTE_DOCS_DIR", base.join("mcpdocs"))
        .env("CTXROUTE_SKILLS_DIR", base.join("skills"))
        .env("CTXROUTE_STATE_DIR", base.join("state"))
        .env("CTXROUTE_HOME", base.join("home"));
    let out = cmd.output().expect("spawn");
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

fn both(base: &Path, args: &[&str]) -> (i32, String, String) {
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let mut node = Command::new("node");
    node.arg(repo.join("tools").join("explain.js")).args(args);
    let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("explain"); c };
    rust.args(args);
    let n = run(node, base);
    let r = run(rust, base);
    assert_eq!(r, n, "explain {args:?}");
    n
}

fn world(tag: &str) -> (PathBuf, Tree) {
    let base = std::env::temp_dir().join(format!("ctxroute-ex-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    fleet(&base);
    (base.clone(), Tree(base))
}

const API: &str = r#"{"file_path":"/w/src/api.js"}"#;

#[test]
fn explain_reports_like_node() {
    let (base, _t) = world("report");
    let read = both(&base, &["--tool", "Read", "--input", API, "--cwd", "/w"]);
    assert!(read.1.contains("api.md") && read.1.contains("DECISION:"), "anti-vacuity: a doc injects:\n{}", read.1);
    both(&base, &["--tool", "Read", "--input", API, "--json"]);
    both(&base, &["--file", "/w/src/api.js"]);
    both(&base, &["--tool", "Read", "--input", API, "--response", r#"{"out":"ERROR here"}"#]);
    both(&base, &["--tool", "Read", "--input", API, "--response", "plain text", "--json"]);
    // An answer longer than the 200 code units the report shows of it.
    // ASCII only: measured, Windows refuses to spawn `node` with this non-ASCII argument (os
    // error 5), so the case would test the spawn, not the tool.
    let long = format!("{{\"out\":\"{}ERROR\"}}", "ab".repeat(150));
    both(&base, &["--tool", "Read", "--input", API, "--response", &long]);
    both(&base, &["--tool", "WebFetch", "--input", r#"{"url":"https://example.com"}"#]);
    both(&base, &["--tool", "WebSearch", "--input", r#"{"query":"x"}"#]);
    both(&base, &[]);
    assert_eq!(both(&base, &["--input", "{nope"]).0, 2);
    assert_eq!(both(&base, &["--doc", "no-such-doc", "--tool", "Read"]).0, 2);
    let failure = both(&base, &["--tool", "Read", "--input", API, "--response"]);
    assert_eq!(failure.0, 2, "anti-vacuity: the TOOL FAILURE path:\n{}", failure.2);
    // Pressure: unknown (named), simulated under and over each tier, refused, absent value.
    const TIER: &str = r#"{"file_path":"/w/src/tier.js"}"#;
    let unknown = both(&base, &["--tool", "Read", "--input", TIER]);
    assert!(unknown.1.contains("PRESSURE") && unknown.1.contains("tier=none"), "anti-vacuity: an unknown pressure is named:\n{}", unknown.1);
    let mid = both(&base, &["--tool", "Read", "--input", TIER, "--pressure", "50%"]);
    assert!(mid.1.contains("tier=30%"), "anti-vacuity: a simulated tier is reached:\n{}", mid.1);
    let high = both(&base, &["--tool", "Read", "--input", TIER, "--pressure", "80%", "--json"]);
    assert!(high.1.contains("\"70%\""), "anti-vacuity: the highest tier reached, in JSON:\n{}", high.1);
    assert_eq!(both(&base, &["--tool", "Read", "--input", TIER, "--pressure", "120%"]).0, 2);
    assert_eq!(both(&base, &["--tool", "Read", "--input", TIER, "--pressure"]).0, 2);
    let calm = both(&base, &["--tool", "Read", "--input", API, "--pressure", "50%"]);
    assert!(!calm.1.contains("PRESSURE"), "no tier declared, no pressure block:\n{}", calm.1);
}

/// Each case through `--doc` (text and `--json`); `floor` = the distinct reasons it must reach.
fn diagnose_cases(tag: &str, cases: &[(&str, &str, &str)], floor: usize) {
    let (base, _t) = world(tag);
    let mut reasons = std::collections::BTreeSet::new();
    for (name, tool, input) in cases {
        let out = both(&base, &["--doc", name, "--tool", tool, "--input", input, "--cwd", "/w"]);
        let reason = out.1.lines().find(|l| l.starts_with("  REASON")).unwrap_or_default().chars().take(30).collect::<String>();
        reasons.insert(reason);
        both(&base, &["--doc", name, "--tool", tool, "--input", input, "--json"]);
    }
    assert!(reasons.len() >= floor, "anti-vacuity: distinct reasons exercised: {reasons:?}");
}

#[test]
fn explain_diagnoses_tools_like_node() {
    diagnose_cases("diag-a", &[
        ("api", "Read", API),
        ("api", "Read", r#"{"file_path":"/w/other.js"}"#),
        ("webfetch", "WebFetch", r#"{"url":"u"}"#),
        ("webfetch", "Read", API),
        ("wild", "", "{}"),
        ("wild", "Bash", r#"{"command":"ls"}"#),
        ("toolkeys", "Bash", r#"{"command":"deploy now"}"#),
        ("toolexcl", "Bash", r#"{"command":"ls"}"#),
    ], 6);
}

#[test]
fn explain_diagnoses_paths_like_node() {
    diagnose_cases("diag-b", &[
        ("pathkeys", "Bash", r#"{"command":"cat secret.txt"}"#),
        ("scoped", "Read", r#"{"file_path":"/w/lib/a.js"}"#),
        ("excluded", "Read", r#"{"file_path":"/w/lib/vendor/a.js"}"#),
        ("invalid", "Read", API),
        ("never", "Read", API),
        ("empty", "Read", API),
        ("inert", "Read", API),
        ("api", "Bash", r#"{"command":"git commit -m src/api.js"}"#),
    ], 6);
    let (base, _t) = world("diag-c");
    let deep = format!("{{\"a\":{}\"docker run\"{}}}", "[".repeat(25), "]".repeat(25));
    both(&base, &["--doc", "wild", "--tool", "Bash", "--input", &deep]);
}

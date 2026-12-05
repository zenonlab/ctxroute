//! `doctor` as a PROCESS against Node's `tools/doctor.js`, on throwaway worlds: the bare run and
//! its reduced-run notice (conventional settings absent and present), `--quiet` (healthy and
//! broken), `--settings` (a wiring with a split gate, a copy, a missing file and a divergent
//! bandwidth; invalid JSON; a directory; a file that never comes back, waited for on a real
//! signal; the declared address present and ABSENT, the latter printing this machine's
//! interfaces in Node's order), `--codex-hooks` (TOML and JSON), `--codex-config`, `--deployed`
//! (malformed, absent, no git, match, drift) and `--harness` / `--harnais`.
//! Equal: stdout, stderr and the exit code, byte for byte. Every `CTXROUTE_*` variable of the
//! calling shell is removed; the repository judged is Node's own (CTXROUTE_REPO_DIR, D53).
//! Each run probes every hook (about a second in Node), so the cases of a test run in parallel.

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Tree, put};

fn repo() -> PathBuf {
    PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"))
}

/// A forward-slash path, safe inside a JSON or TOML string.
fn fwd(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn world(tag: &str, config: &str) -> (PathBuf, Tree) {
    let base = std::env::temp_dir().join(format!("ctxroute-doc-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    put(&base.join("config.json"), config);
    put(&base.join("mcpdocs").join("srv.md"), "# srv\n");
    std::fs::create_dir_all(base.join("claude").join("hooks")).unwrap();
    (base.clone(), Tree(base))
}

type Outcome = (i32, String, String);

fn run(mut cmd: Command, base: &Path, env: &[(String, String)]) -> Outcome {
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
        cmd.env_remove(k);
    }
    cmd.current_dir(base)
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .env("CTXROUTE_DOCS_DIR", base.join("mcpdocs"))
        .env("CTXROUTE_STATE_DIR", base.join("state"))
        .env("CTXROUTE_FLEET_HOOKS_DIR", base.join("claude").join("hooks"))
        .env("CTXROUTE_REPO_DIR", repo());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("spawn");
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// One case: the arguments, and the environment added to both sides.
struct Case(Vec<String>, Vec<(String, String)>);

fn case(args: &[&str]) -> Case {
    Case(args.iter().map(|a| a.to_string()).collect(), Vec::new())
}

fn case_env(args: &[&str], env: &[(&str, &str)]) -> Case {
    Case(args.iter().map(|a| a.to_string()).collect(), env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
}

/// Every case on both sides at once; each Rust outcome must equal Node's, byte for byte.
fn batch(base: &Path, cases: Vec<Case>) -> Vec<Outcome> {
    std::thread::scope(|s| {
        let runs: Vec<_> = cases
            .iter()
            .map(|Case(args, env)| {
                let node = s.spawn(move || {
                    let mut c = Command::new("node");
                    c.arg(repo().join("tools").join("doctor.js")).args(args);
                    run(c, base, env)
                });
                let rust = s.spawn(move || {
                    let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute"));
                    c.arg("doctor").args(args);
                    run(c, base, env)
                });
                (args, node, rust)
            })
            .collect();
        runs.into_iter()
            .map(|(args, node, rust)| {
                let (n, r) = (node.join().unwrap(), rust.join().unwrap());
                assert_eq!(r, n, "assert: doctor {args:?}");
                n
            })
            .collect()
    })
}

#[test]
fn bare_and_quiet_equal_node() {
    let (base, _t) = world("bare", "{}");
    let (with, _w) = world("bare-settings", "{}");
    put(&with.join("claude").join("settings.json"), "{}");
    let settings = with.join("claude").join("settings.json").to_string_lossy().into_owned();
    let o = batch(&base, vec![case(&[]), case(&["--quiet"]), case(&["--quiet", "--settings", &settings])]);
    assert!(o[0].0 == 0 && o[0].1.contains("14 ok, 0 problem(s)"), "assert: anti-vacuity, a healthy probe:\n{}", o[0].1);
    assert_eq!(o[1].1, "", "assert: --quiet is silent when healthy");
    assert_eq!(o[2].0, 1, "assert: a broken wiring screams under --quiet:\n{}", o[2].2);
    let named = batch(&with, vec![case(&[])]);
    assert!(named[0].1.contains("EXISTS and was NOT read"), "assert: the conventional settings are named");
}

fn settings(base: &Path, gate_frames: u32) -> String {
    let hooks = repo().join("src").join("hooks");
    let copy = base.join("copy").join("src").join("hooks");
    put(&copy.join("ctxroute-reset.js"), "// a copy\n");
    let cmd = |dir: &Path, file: &str, tail: &str| format!(r#"{{"type":"command","command":"node {}/{file}{tail}"}}"#, fwd(dir));
    let gate: Vec<String> = (1..=gate_frames).map(|k| cmd(&hooks, "doc-inject.js", &format!(" --frame {k} --frames 3"))).collect();
    format!(
        r#"{{"hooks":{{"PreToolUse":[{{"matcher":"*","hooks":[{}]}}],"PreCompact":[{{"hooks":[{}]}}],"SessionStart":[{{"hooks":[{},{}]}}],"UserPromptSubmit":[{{"hooks":[{}]}}]}}}}"#,
        gate.join(","),
        cmd(&copy, "ctxroute-reset.js", ""),
        cmd(&hooks, "session-inject.js", ""),
        cmd(&base.join("gone"), "turn-count.js", " --client"),
        cmd(&hooks, "canary-check.js", ""),
    )
}

#[test]
fn settings_equal_node() {
    let (base, _t) = world("settings", r#"{"frames":3,"http":{"host":"127.0.0.1","port":47391}}"#);
    let (away, _a) = world("settings-away", r#"{"frames":2,"afterFrames":1,"http":{"host":"127.0.0.9","port":47391}}"#);
    put(&base.join("settings.json"), &settings(&base, 2));
    put(&away.join("settings.json"), &settings(&away, 3));
    put(&base.join("bad.json"), "{ not json");
    let p = |b: &Path, n: &str| b.join(n).to_string_lossy().into_owned();
    let o = batch(&base, vec![
        case(&["--settings", &p(&base, "settings.json")]),
        case(&["--settings", &p(&base, "bad.json")]),
        case(&["--settings", &p(&base, "claude")]),
        case_env(&["--settings", &p(&base, "never.json")], &[("CTXROUTE_TEST_CEILING_MS", "300")]),
    ]);
    assert!(o[0].1.contains("wired file exists") && o[0].1.contains("listening address exists"), "assert: anti-vacuity, files and address judged:\n{}", o[0].1);
    assert!(o[2].2.contains("EISDIR"), "assert: a directory is a read error with its code");
    assert!(o[3].1.contains("waiting for a real filesystem signal") && o[3].2.contains("gave up waiting"), "assert: the wait is announced and bounded:\n{}", o[3].1);
    let absent = batch(&away, vec![case(&["--settings", &p(&away, "settings.json")])]);
    assert!(absent[0].2.contains("Present here: "), "assert: the absent address lists this machine's interfaces:\n{}", absent[0].2);
}

#[test]
fn codex_equal_node() {
    let (base, _t) = world("codex", r#"{"afterFrames":1}"#);
    let hooks = fwd(&repo().join("src").join("hooks"));
    let toml = format!(
        "[[hooks.PreToolUse]]\ncommand = 'node {hooks}/codex-doc-inject.js'\nadditionalContextLimit = 0\n[[hooks.SessionStart]]\ncommand = 'node {hooks}/session-inject.js'\n[[hooks.PreCompact]]\ncommand = 'node C:/elsewhere/ctxroute-reset.js'\n# protect-files.js is no longer wired\n[[hooks.PostToolUse]]\ncommand = 'node C:/x/protect-files.js'\n"
    );
    put(&base.join("requirements.toml"), &toml);
    let json = format!(
        r#"{{"hooks":{{"PreToolUse":[{{"command":"node {hooks}/codex-doc-inject.js","additionalContextLimit":0}}],"PostToolUse":[{{"command":"node {hooks}/codex-doc-inject.js"}},{{"command":"node {hooks}/codex-doc-write-guard.js"}}],"SessionStart":[{{"command" : "node {hooks}/session-inject.js", "additionalContextLimit": 01}}],"PreCompact":[{{"command":"node {hooks}/ctxroute-reset.js"}}],"UserPromptSubmit":[{{"command":"node {hooks}/turn-count.js"}},{{"command":"node {hooks}/canary-check.js"}}]}}}}"#
    );
    put(&base.join("hooks.json"), &json);
    put(&base.join("config.toml"), "[features]\n  hooks = true \ncodex_hooks = true\n");
    put(&base.join("clean.toml"), "# codex_hooks = true is deprecated\n[features]\nhooks=true\r\n");
    let p = |n: &str| base.join(n).to_string_lossy().into_owned();
    let o = batch(&base, vec![
        case(&["--codex-hooks", &p("requirements.toml"), "--codex-config", &p("config.toml")]),
        case(&["--codex-hooks", &p("hooks.json"), "--codex-config", &p("clean.toml")]),
        case_env(&["--codex-hooks", &p("none.json")], &[("CTXROUTE_TEST_CEILING_MS", "50")]),
    ]);
    assert!(o[0].1.contains("additionalContextLimit = 0 (FULL delivery)") && o[0].0 == 1, "assert: anti-vacuity, blocks judged:\n{}", o[0].1);
}

fn git(dir: &Path, args: &[&str]) {
    let mut c = Command::new("git");
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("GIT_")) {
        c.env_remove(k);
    }
    let ok = c.args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "core.autocrlf=false"]).args(args).current_dir(dir).output().unwrap().status.success();
    assert!(ok, "assert: git {args:?}");
}

#[test]
fn deployed_equal_node() {
    let (base, _t) = world("deployed", "{}");
    let fake = base.join("fake");
    put(&fake.join("src").join("a.js"), "a\r\nb\n");
    put(&fake.join("src").join("b.js"), "b\n");
    git(&fake, &["init", "-q"]);
    git(&fake, &["add", "-A"]);
    for (dir, b) in [("same", "b\n"), ("drift", "changed\n")] {
        put(&base.join(dir).join("src").join("a.js"), "a\nb\n");
        put(&base.join(dir).join("src").join("b.js"), b);
    }
    let p = |n: &str| base.join(n).to_string_lossy().into_owned();
    let env = [("CTXROUTE_REPO_DIR", fake.to_str().unwrap())];
    let nogit = p("nogit");
    let o = batch(&base, vec![
        case_env(&["--deployed", &p("same")], &env),
        case_env(&["--deployed", &p("drift")], &env),
        case_env(&["--deployed", &p("none")], &env),
        case_env(&["--deployed", "relative/dir"], &env),
        case_env(&["--deployed", &p("same"), "--deployed", &p("same")], &env),
        case_env(&["--deployed"], &env),
        case_env(&["--deployed", &p("same")], &[("CTXROUTE_REPO_DIR", &nogit)]),
    ]);
    assert!(o[0].1.contains("(2 file(s) compared)") && o[0].0 == 0, "assert: anti-vacuity, a CRLF-only difference matches:\n{}", o[0].1);
    assert!(o[1].2.contains("DIVERGES"), "assert: a drift is named");
}

#[test]
fn harness_equal_node() {
    let (base, _t) = world("harness", "{}");
    put(&base.join("p.json"), r#"{"hook_event_name":"PreToolUse","session_id":"s","tool_name":"Read","tool_input":{"file_path":"/a","target_dir":"/b","source_dir":"/c"},"cwd":"/w","context_tokens":3,"context_window":9}"#);
    put(&base.join("bad.json"), "{ nope");
    put(&base.join("thin.json"), r#"{"x":1}"#);
    let o = batch(&base, vec![case(&["--harness", "p.json"]), case(&["--harnais", "thin.json"]), case(&["--harness", "bad.json"]), case(&["--harness", "missing.json"])]);
    let codes: Vec<i32> = o.iter().map(|x| x.0).collect();
    assert_eq!(codes, vec![0, 1, 2, 2], "assert: supported, incompatible, unreadable, missing");
}

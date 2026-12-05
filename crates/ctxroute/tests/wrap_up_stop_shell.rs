//! `wrap-up-stop` as a PROCESS against Node's hook file, on twin state dirs, at the debug level,
//! with judges that are REAL child programs (Node scripts started without a shell): a pass, a
//! failure by text, by structured findings, by stderr only, a spy that echoes its contract input
//! (sessionId, cwd, observation, touched files of its perimeter), a judge that cannot start, one
//! that overruns its 1 s bound, a judge outside the perimeter, output over the reason budget (the
//! overflow report) and over the 1 MiB stream cap; the nudge bound releasing a session, the
//! message and messageFile (found and missing), the silent-sensor notice said once, a sub-agent
//! scope, notices hidden, the option off, the framework off, null and a payload that is not JSON.
//! Each scenario has its own session, so scenarios run as parallel tests (the 10 s rule).
//! Equal: stdout, exit code, every state file, every overflow report, the journal.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod common;
use common::{Tree, files, hooks_journal};

fn spawn(mut cmd: Command, base: &Path, side: &str, stdin: &str) -> (i32, String) {
    cmd.current_dir(base).env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}"))).env("CTXROUTE_CONFIG_PATH", base.join("config.json")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    // Bounded: a judge tree that outlives its bound keeps the hook's pipes open, and an unbounded
    // wait would hang the test instead of failing it. On the bound, the judges THIS test recorded
    // (and only them) are stopped, then the test fails naming the defect.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    match rx.recv_timeout(std::time::Duration::from_secs(4)) {
        Ok(out) => {
            let out = out.unwrap();
            (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
        }
        Err(_) => {
            let pids = std::fs::read_to_string(base.join("pids.txt")).unwrap_or_default();
            for pid in pids.lines().filter(|l| !l.trim().is_empty()) {
                let _ = if cfg!(windows) { Command::new("taskkill").args(["-pid", pid.trim(), "-t", "-f"]).output() } else { Command::new("kill").args(["-KILL", pid.trim()]).output() };
            }
            panic!("the {side} hook did not return within 4 s: a judge tree outlived its bound and held the pipes");
        }
    }
}

fn json(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// One scenario's world: a base dir with a repo the judges cover, judge scripts and a config.
struct World {
    base: PathBuf,
    repo: PathBuf,
    node: PathBuf,
    _tree: Tree,
}

impl World {
    fn new(tag: &str) -> World {
        let base = std::env::temp_dir().join(format!("ctxroute-wus-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let repo = base.join("acme-repo");
        std::fs::create_dir_all(&repo).unwrap();
        let node = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
        World { _tree: Tree(base.clone()), base, repo, node }
    }

    /// A judge: `node <script>`, its argument vector as JSON.
    fn judge(&self, name: &str, body: &str) -> String {
        let script = self.base.join(format!("judge-{name}.js"));
        std::fs::write(&script, body).unwrap();
        format!("[\"node\",{}]", json(&script.to_string_lossy()))
    }

    fn config(&self, text: &str) {
        std::fs::write(self.base.join("config.json"), text).unwrap();
    }

    fn payload(&self, session: &str, extra: &str) -> String {
        format!(r#"{{"session_id":"{session}","cwd":{},"hook_event_name":"Stop"{extra}}}"#, json(&self.repo.to_string_lossy()))
    }

    /// Runs `hook` on both sides and compares everything.
    fn step(&self, hook: &str, stdin: &str) -> String {
        self.step_env(hook, stdin, &[])
    }

    fn step_env(&self, hook: &str, stdin: &str, env: &[(&str, &str)]) -> String {
        let mut node = Command::new("node");
        node.arg(self.node.join("src").join("hooks").join(format!("{hook}.js")));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg(hook);
        for (k, v) in env {
            node.env(k, v);
            rust.env(k, v);
        }
        let expected = spawn(node, &self.base, "node", stdin);
        let (code, out) = spawn(rust, &self.base, "rust", stdin);
        // The overflow report's path names each side's own state dir: the one expected difference.
        let got = (code, out.replace("state-rust", "state-node"));
        assert_eq!(got, expected, "{hook} on {stdin}");
        let (n, r) = (self.base.join("state-node"), self.base.join("state-rust"));
        assert_eq!(files(&r), files(&n), "state after {hook} on {stdin}");
        assert_eq!(files(&r.join("wrap-up-reports")), files(&n.join("wrap-up-reports")), "reports after {hook} on {stdin}");
        assert_eq!(hooks_journal(&r), hooks_journal(&n), "journal after {hook} on {stdin}");
        got.1
    }

    fn observe(&self, session: &str, extra: &str, percent: u32) {
        self.step("wrap-up-observe", &format!(r#"{{"session_id":"{session}"{extra},"context":{{"tokens":{},"window":200000}}}}"#, percent * 2000));
    }
}

fn wrap_up(settings: &str) -> String {
    format!(r#"{{"wrapUp":{{"enabled":true{settings}}},"logging":{{"level":"debug"}}}}"#)
}

const FAIL_TEXT: &str = "process.stdout.write('src/a.js has no doc'); process.exit(1)";

#[test]
fn passing_and_failing_judges_equal_node() {
    let w = World::new("verdicts");
    let ok = w.judge("ok", "process.exit(0)");
    let red = w.judge("red", FAIL_TEXT);
    let findings = w.judge("findings", "process.stdout.write(JSON.stringify({findings:[{file:'a.js',message:'undocumented'},{message:'b'}]})); process.exit(2)");
    let stderr = w.judge("stderr", "process.stderr.write('only on stderr'); process.exit(3)");
    let silent = w.judge("silent", "process.exit(4)");
    // A pass settles the context.
    w.config(&wrap_up(&format!(r#","judges":{{"ok":{{"command":{ok},"match":["acme-repo"]}}}}"#)));
    w.observe("s-pass", "", 75);
    assert_eq!(w.step("wrap-up-stop", &w.payload("s-pass", "")), "", "a pass releases in silence");
    w.step("wrap-up-stop", &w.payload("s-pass", ""));
    // Failures, by text, findings, stderr and exit code alone; the bound releases at 2.
    let judges = format!(r#""red":{{"command":{red},"match":["acme-repo"]}},"findings":{{"command":{findings},"match":["acme-repo"]}},"stderr":{{"command":{stderr},"match":["acme-repo"]}},"silent":{{"command":{silent},"match":["acme-repo"]}},"ok":{{"command":{ok},"match":["acme-repo"]}}"#);
    w.config(&wrap_up(&format!(r#","maxNudges":2,"judges":{{{judges}}}"#)));
    w.observe("s-fail", "", 80);
    let first = w.step("wrap-up-stop", &w.payload("s-fail", ""));
    assert!(first.contains("\"decision\":\"block\"") && first.contains("has no doc") && first.contains("only on stderr"), "anti-vacuity: a block naming the failures, {first}");
    w.step("wrap-up-stop", &w.payload("s-fail", ""));
    w.step("wrap-up-stop", &w.payload("s-fail", ""));
    w.step("wrap-up-stop", &w.payload("s-fail", ""));
}

#[test]
fn contract_input_and_perimeter_equal_node() {
    let w = World::new("contract");
    let spy = w.judge("spy", "let s='';process.stdin.on('data',d=>s+=d).on('end',()=>{process.stdout.write(s);process.exit(1)})");
    let other = w.judge("other", "process.exit(1)");
    w.config(&wrap_up(&format!(r#","judges":{{"spy":{{"command":{spy},"match":["acme-repo"]}},"other":{{"command":{other},"match":["other-repo"]}}}}"#)));
    let inside = w.repo.join("src").join("a.js");
    let outside = w.base.join("elsewhere").join("b.js");
    for file in [&inside, &outside] {
        w.step("wrap-up-touch", &format!(r#"{{"session_id":"s-spy","tool_name":"Edit","tool_input":{{"file_path":{}}}}}"#, json(&file.to_string_lossy())));
    }
    w.observe("s-spy", "", 90);
    let out = w.step("wrap-up-stop", &w.payload("s-spy", ""));
    assert!(out.contains("a.js") && out.contains("atPercent"), "anti-vacuity: the spy echoed its input with its file, {out}");
    // A sub-agent scope: its own record, the session's files.
    w.observe("s-spy", r#","agent_id":"a1""#, 90);
    w.step("wrap-up-stop", &w.payload("s-spy", r#","agent_id":"a1""#));
    // No judge covers the cwd: one nudge, then settled.
    w.config(&wrap_up(&format!(r#","judges":{{"other":{{"command":{other},"match":["other-repo"]}}}}"#)));
    w.observe("s-none", "", 90);
    w.step("wrap-up-stop", &w.payload("s-none", ""));
    w.step("wrap-up-stop", &w.payload("s-none", ""));
}

#[test]
fn broken_judges_equal_node() {
    let w = World::new("broken");
    // The slow judge starts a grandchild and records both pids: the bound must kill the TREE.
    let pids = w.base.join("pids.txt");
    let body = format!(
        "const fs=require('fs');const c=require('child_process').spawn(process.execPath,['-e','setInterval(()=>{{}},1000)'],{{stdio:'ignore'}});fs.appendFileSync({p},process.pid+'\\n'+c.pid+'\\n');setInterval(()=>{{}},1000)",
        p = json(&pids.to_string_lossy())
    );
    let slow = w.judge("slow", &body);
    w.config(&wrap_up(r#","judges":{"ghost":{"command":["definitely-not-a-command-ctxroute-wrap-up"],"match":["acme-repo"]}}"#));
    w.observe("s-ghost", "", 75);
    let out = w.step("wrap-up-stop", &w.payload("s-ghost", ""));
    assert!(out.contains("could not start"), "anti-vacuity: the ghost is named broken, {out}");
    w.config(&wrap_up(&format!(r#","judgeTimeoutSeconds":1,"judges":{{"slow":{{"command":{slow},"match":["acme-repo"]}}}}"#)));
    w.observe("s-slow", "", 75);
    let out = w.step("wrap-up-stop", &w.payload("s-slow", ""));
    assert!(out.contains("overran its time bound"), "anti-vacuity: the slow judge is stopped, {out}");
    let pids: Vec<u32> = std::fs::read_to_string(&pids).unwrap_or_default().lines().filter_map(|l| l.trim().parse().ok()).collect();
    assert_eq!(pids.len(), 4, "both sides' judge and grandchild recorded");
    // A killed process keeps its pid until it is REAPED (a zombie answers signal 0), and the
    // grandchild is reaped by whoever adopts it, a moment later: measured once on a Linux runner
    // 2026-11-27. So each pid is awaited under the shared bound; one that never goes still fails.
    for pid in pids {
        common::until(&format!("judge tree process {pid} to be gone"), &mut || ctxroute_sys::pid_is_dead(pid));
    }
}

#[test]
fn overflow_and_messages_equal_node() {
    let w = World::new("overflow");
    // The judges exit once their write is flushed: `process.exit` right after a write cuts a POSIX pipe
    // anywhere past 64 KB, so each runner received a different amount (measured on Linux 2026-11-27).
    let big = w.judge("big", "process.stdout.write('X'.repeat(20000), () => process.exit(1))");
    let huge = w.judge("huge", "process.stdout.write('Y'.repeat(1100000), () => process.exit(1))");
    let red = w.judge("red", FAIL_TEXT);
    w.config(&wrap_up(&format!(r#","judges":{{"big":{{"command":{big},"match":["acme-repo"]}},"huge":{{"command":{huge},"match":["acme-repo"]}}}}"#)));
    w.observe("s-big", "", 75);
    w.step("wrap-up-stop", &w.payload("s-big", ""));
    let reports = files(&w.base.join("state-rust").join("wrap-up-reports"));
    assert!(reports.len() == 1 && reports[0].1.contains("more bytes not kept"), "anti-vacuity: one report carrying the announced cut");
    std::fs::write(w.base.join("message.md"), "Write down what you learned.\n").unwrap();
    for (session, settings) in [("s-msg", r#","message":"Custom words.""#), ("s-file", r#","messageFile":"message.md""#), ("s-missing", r#","messageFile":"no-such.md""#)] {
        w.config(&wrap_up(&format!(r#"{settings},"judges":{{"red":{{"command":{red},"match":["acme-repo"]}}}}"#)));
        w.observe(session, "", 75);
        w.step("wrap-up-stop", &w.payload(session, ""));
    }
    // Notices hidden: the block stays, the systemMessage goes.
    w.config(&format!(r#"{{"showNotification":false,"wrapUp":{{"enabled":true,"judges":{{"red":{{"command":{red},"match":["acme-repo"]}}}}}},"logging":{{"level":"debug"}}}}"#));
    w.observe("s-quiet", "", 75);
    w.step("wrap-up-stop", &w.payload("s-quiet", ""));
}

#[test]
fn silent_sensor_and_off_equal_node() {
    let w = World::new("silent");
    w.config(&wrap_up(""));
    let prompt = r#"{"session_id":"s-silent","prompt":"go"}"#;
    w.step("wrap-up-stop", &w.payload("s-silent", ""));
    for _ in 0..3 {
        w.step("turn-count", prompt);
    }
    let said = w.step("wrap-up-stop", &w.payload("s-silent", ""));
    assert!(said.contains("no context measure has arrived"), "anti-vacuity: the silence is said, {said}");
    assert_eq!(w.step("wrap-up-stop", &w.payload("s-silent", "")), "", "said once");
    w.config(r#"{"logging":{"level":"debug"}}"#);
    w.step("wrap-up-stop", &w.payload("s-off", ""));
    w.config(r#"{"enabled":false,"wrapUp":{"enabled":true},"logging":{"level":"debug"}}"#);
    w.step("wrap-up-stop", &w.payload("s-off", ""));
    w.config(&wrap_up(r#","atPercent":0"#));
    w.step("wrap-up-stop", &w.payload("s-off", ""));
    w.config(&wrap_up(""));
    w.step("wrap-up-stop", "null");
    w.step("wrap-up-stop", "not json");
}

#[test]
fn own_deadline_outlives_the_judges_equal_node() {
    // A short default deadline (the variable every bare `arm()` reads) must NOT end wrap-up-stop:
    // its own deadline, the judges' ceiling plus a margin, wins, so a judge slower than the
    // default still gives its verdict.
    let w = World::new("deadline");
    let late = w.judge("late", "setTimeout(()=>{process.stdout.write('late verdict');process.exit(1)},1500)");
    w.config(&wrap_up(&format!(r#","judges":{{"late":{{"command":{late},"match":["acme-repo"]}}}}"#)));
    w.observe("s-late", "", 75);
    let out = w.step_env("wrap-up-stop", &w.payload("s-late", ""), &[("CTXROUTE_DEADLINE_MS", "500")]);
    assert!(out.contains("late verdict"), "anti-vacuity: the late judge was heard, {out}");
}

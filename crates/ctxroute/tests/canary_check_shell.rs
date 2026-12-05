//! `canary-check` as a PROCESS against Node's `src/hooks/canary-check.js`, on twin state dirs
//! seeded with the same emission counters: alive, dead and undecidable verdicts, a sub-agent
//! scope, an empty transcript, a mark beyond the 2 MiB window, no transcript path, a missing
//! transcript (journaled), a null payload and a payload that is not JSON. Equal: stdout, exit
//! code, `canary.json` (timestamp aside) and the journal (D41).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ctxroute_jsvalue::{JsStr, JsValue, parse};

mod common;
use common::{Tree};

fn journal(state: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(state.join("ctxroute-hooks.log")).unwrap_or_default();
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let l = l.split_once(' ').map_or(l, |(_, r)| r);
            let l = [l.find(" at="), l.find(" pid=")].into_iter().flatten().min().map_or(l, |i| &l[..i]);
            match (l.find(" error="), l.find(" code=")) {
                (Some(e), Some(c)) => format!("{}{}", &l[..e], &l[c..]),
                _ => l.to_string(),
            }
        })
        .collect()
}

/// `canary.json` with its timestamp removed (the only field that may differ).
fn health(state: &Path) -> Option<String> {
    let text = std::fs::read_to_string(state.join("canary.json")).ok()?;
    let mut v = parse(&JsStr::from(text.as_str())).expect("canary.json is JSON");
    if let JsValue::Object(o) = &mut v {
        assert!(matches!(o.get(&"timestamp".into()), Some(JsValue::Number(_))), "a numeric timestamp");
        o.insert("timestamp".into(), JsValue::Null);
    }
    Some(ctxroute_jsvalue::quote(&v))
}

fn spawn(mut cmd: Command, base: &Path, side: &str, stdin: &str) -> (i32, String) {
    cmd.env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}"))).env("CTXROUTE_CONFIG_PATH", base.join("config.json")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn");
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn canary_check_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-canary-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let _tree = Tree(base.clone());
    std::fs::write(base.join("config.json"), "{}").unwrap();
    for side in ["node", "rust"] {
        let s = base.join(format!("state-{side}"));
        std::fs::create_dir_all(&s).unwrap();
        std::fs::write(s.join("remainder-s1.json"), r#"{"segments":[],"emissions":40}"#).unwrap();
        std::fs::write(s.join("remainder-s2.json"), r#"{"segments":[],"emissions":3}"#).unwrap();
        std::fs::write(s.join("remainder-s1--a1.json"), r#"{"segments":[],"emissions":30}"#).unwrap();
    }
    let t = |name: &str, text: &[u8]| {
        let p = base.join(name);
        std::fs::write(&p, text).unwrap();
        p.to_string_lossy().replace('\\', "\\\\")
    };
    let alive = t("alive.jsonl", b"{\"x\":\"body\\n[source: docs/a.md]\"}\n");
    let dead = t("dead.jsonl", b"{\"x\":\"no mark, only [source: src/a.js]\"}\n");
    let empty = t("empty.jsonl", b"");
    let mut far = b"[source: docs/far.md]".to_vec();
    far.extend(std::iter::repeat_n(b'.', 2 * 1024 * 1024 + 10));
    let far = t("far.jsonl", &far);
    let missing = base.join("missing.jsonl").to_string_lossy().replace('\\', "\\\\");
    let p = |session: &str, agent: Option<&str>, path: &str| {
        let agent = agent.map_or(String::new(), |a| format!(r#","agent_id":"{a}""#));
        format!(r#"{{"session_id":"{session}"{agent},"transcript_path":"{path}"}}"#)
    };
    let cases = [
        p("s1", None, &alive),
        p("s1", None, &dead),
        p("s2", None, &dead),
        p("s1", Some("a1"), &dead),
        p("s1", None, &empty),
        p("s1", None, &far),
        r#"{"session_id":"s1"}"#.to_string(),
        p("s1", None, &missing),
        "null".to_string(),
        "not json".to_string(),
    ];
    let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
    let mut verdicts = Vec::new();
    for stdin in &cases {
        let mut node = Command::new("node");
        node.arg(repo.join("src").join("hooks").join("canary-check.js"));
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("hook"); c };
        rust.arg("canary-check");
        let expected = spawn(node, &base, "node", stdin);
        let got = spawn(rust, &base, "rust", stdin);
        assert_eq!(got, expected, "on {stdin}");
        let h = health(&base.join("state-rust"));
        assert_eq!(h, health(&base.join("state-node")), "canary.json after {stdin}");
        verdicts.push(h.unwrap_or_default());
    }
    let seen = |w: &str| verdicts.iter().any(|v| v.contains(w));
    assert!(seen("\"alive\"") && seen("\"dead\"") && seen("\"undecidable\""), "anti-vacuity: all three verdicts written");
    assert_eq!(journal(&base.join("state-rust")), journal(&base.join("state-node")), "journal");
    assert_eq!(journal(&base.join("state-rust")).len(), 2, "the missing transcript and the bad payload are journaled");
}

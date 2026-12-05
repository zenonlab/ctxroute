//! The journal writer against `src/log.js` + `src/lifecycle-log.js` on the REAL disk: one script
//! of calls runs in a fresh Node module and in a fresh Rust `Writer`, each over its own state
//! directory and the same config; every answer must be equal and the two directories must hold
//! the same files with the same lines (a line stamped by the system clock is compared after its
//! instant, proven separately by ctxroute-time).

use std::collections::BTreeMap;
use std::path::Path;

use ctxroute_jsvalue::{JsStr, JsValue, object, parse, quote};
use ctxroute_journal::lifecycle::RecordOpts;
use ctxroute_journal::{ErrorInfo, WriteOpts, Writer};
use ctxroute_oracle::testkit::Judge;
use ctxroute_paths::runtime::{Host, node_platform};

struct Tree(std::path::PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn read(p: &JsStr) -> Option<String> {
    std::fs::read(p.to_utf8_lossy()).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn is_dir(p: &JsStr) -> Option<bool> {
    std::fs::metadata(p.to_utf8_lossy()).ok().map(|m| m.is_dir())
}

fn text(v: &JsValue) -> Option<String> {
    v.as_str().map(|s| s.to_utf8_lossy())
}

fn file_of(v: &JsValue, state: &str) -> Option<JsStr> {
    text(v).map(|f| JsStr::from(f.replace("<STATE>", state).as_str()))
}

fn error_of(v: &JsValue) -> ErrorInfo {
    match v {
        JsValue::Object(_) => ErrorInfo { error: text(v.field("message")).unwrap_or_default(), code: text(v.field("code")), at: None },
        JsValue::String(s) => ErrorInfo { error: s.to_utf8_lossy(), code: None, at: None },
        other => ErrorInfo { error: quote(other), code: None, at: None },
    }
}

fn run(w: &Writer, state: &str, op: &JsValue) -> JsValue {
    let mut args = op.field("args").as_array().map(<[JsValue]>::to_vec).unwrap_or_default();
    args.resize(4.max(args.len()), JsValue::Undefined);
    let arg = |i: usize| args[i].clone();
    let name = |i: usize| text(&arg(i)).unwrap_or_default();
    match text(op.field("fn")).unwrap_or_default().as_str() {
        "settings" => w.settings(),
        "enabled" => JsValue::Bool(w.enabled(&name(0), &name(1))),
        "journalPath" => w.journal_path(&name(0)).expect("state dir").map_or(JsValue::Null, JsValue::String),
        "write" => {
            let o = arg(3);
            let opts = WriteOpts { file: file_of(o.field("file"), state), now: text(o.field("now")), settings: Some(o.field("settings").clone()).filter(|s| !matches!(s, JsValue::Undefined)) };
            JsValue::Bool(w.write(&name(0), &name(1), &arg(2), &opts))
        }
        "hookError" => JsValue::Bool(w.hook_error(&name(0), &error_of(&arg(1)))),
        "daemonError" => JsValue::Bool(w.daemon_error(&name(0), &error_of(&arg(1)))),
        "record" => {
            let o = arg(2);
            let opts = RecordOpts { file: file_of(o.field("file"), state), now: text(o.field("now")), max_bytes: Some(o.field("maxBytes").clone()).filter(|m| !matches!(m, JsValue::Undefined)) };
            JsValue::Bool(w.record(&name(0), &arg(1), opts))
        }
        other => panic!("unknown op {other}"),
    }
}

/// Every file under `dir`, lines whose instant came from the system clock shown as `<now>`.
fn snapshot(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in ctxroute_sys::dir::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                out.insert(p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/") + "/", String::new());
                stack.push(p);
                continue;
            }
            let body = std::fs::read_to_string(&p).unwrap_or_default();
            let lines: Vec<String> = body.split('\n').map(|l| if l.len() > 24 && l.as_bytes()[4] == b'-' && l.as_bytes()[23] == b'Z' { format!("<now>{}", &l[24..]) } else { l.to_string() }).collect();
            out.insert(p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/"), lines.join("\n"));
        }
    }
    out
}

fn scenario(j: &mut Judge, root: &Path, name: &str, config: Option<&str>, ops: &JsValue) -> BTreeMap<String, String> {
    let base = root.join(name);
    let config_path = base.join("ctxroute-config.json");
    std::fs::create_dir_all(&base).unwrap();
    if let Some(c) = config {
        std::fs::write(&config_path, c).unwrap();
    }
    let state = |side: &str| base.join(side).to_string_lossy().into_owned();
    let env = |side: &str| object(vec![("CTXROUTE_CONFIG_PATH", JsValue::from(config_path.to_string_lossy().as_ref())), ("CTXROUTE_STATE_DIR", JsValue::from(state(side).as_str()))]);
    let pid = j.oracle.call("log.io", &[env("node"), parse(&JsStr::from(r#"[{"fn":"pid"}]"#)).unwrap()]).unwrap().as_array().unwrap()[0].as_f64().unwrap() as u32;
    let rust_state = state("rust");
    let vars: BTreeMap<&str, String> = [("CTXROUTE_CONFIG_PATH", config_path.to_string_lossy().into_owned()), ("CTXROUTE_STATE_DIR", rust_state.clone())].into();
    let env_fn = |n: &str| vars.get(n).cloned();
    let cwd = JsStr::from(std::env::current_dir().unwrap().to_string_lossy().as_ref());
    let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: JsStr::from(base.to_string_lossy().as_ref()), root: JsStr::from(base.to_string_lossy().as_ref()), cwd, platform: node_platform().into(), read: &read, is_dir: &is_dir };
    let w = Writer::new(&h, pid);
    let mine: Vec<JsValue> = ops.as_array().unwrap().iter().map(|op| run(&w, &rust_state, op)).collect();
    // Node's own state directory replaces the Rust one in the paths it returns.
    let mine = JsValue::Array(mine.into_iter().map(|v| match v.as_str() { Some(p) => JsValue::from(p.to_utf8_lossy().replace(&rust_state, &state("node")).as_str()), None => v }).collect());
    j.check("log.io", name, vec![env("node"), ops.clone()], Ok(mine));
    let (n, r) = (snapshot(&base.join("node")), snapshot(&base.join("rust")));
    assert_eq!(r, n, "{name}: the Rust state directory differs from Node's");
    n
}

const OPS: &str = r#"[
 {"fn":"settings"},
 {"fn":"enabled","args":["daemon","request"]}, {"fn":"enabled","args":["hooks","hook-error"]}, {"fn":"enabled","args":["hooks","nope"]}, {"fn":"enabled","args":["nope","start"]},
 {"fn":"journalPath","args":["daemon"]}, {"fn":"journalPath","args":["hooks"]}, {"fn":"journalPath","args":["nope"]},
 {"fn":"write","args":["hooks","hook-trace",{"hook":"t"},{"now":"T0"}]},
 {"fn":"write","args":["hooks","hook-error",{"hook":"h","error":"line1\nline2\r\nline3","pid":7},{"now":"T1"}]},
 {"fn":"write","args":["hooks","cost-crossed",{"level":3,"ok":true,"none":null},{"now":"T2"}]},
 {"fn":"write","args":["hooks","no-such-event",{},{"now":"T3"}]},
 {"fn":"write","args":["nope","start",{},{"now":"T3"}]},
 {"fn":"write","args":["daemon","request",{"route":"/pretool"},{"now":"T4"}]},
 {"fn":"write","args":["daemon","start",{"pid":1},{"now":""}]},
 {"fn":"write","args":["daemon","start",{"pid":1,"x":"y"},{"now":"T5","file":"<STATE>/sub/dir/own.log"}]},
 {"fn":"hookError","args":["gate",{"message":"boom","code":"EACCES"}]},
 {"fn":"hookError","args":["gate",{"message":"boom","code":"EACCES"}]},
 {"fn":"hookError","args":["gate",{"message":"boom","code":"EPERM"}]},
 {"fn":"hookError","args":["other","plain text"]},
 {"fn":"daemonError","args":["route",{"message":"bad\nthing"}]},
 {"fn":"daemonError","args":["route",{"message":"bad\nthing"}]},
 {"fn":"record","args":["start",{"pid":2},{"now":"T6"}]},
 {"fn":"record","args":["request",{"pid":2},{"now":"T6"}]},
 {"fn":"record","args":["socket-cut",{"route":"/x","inFlight":true},{"now":"T7","file":"<STATE>/life.log","maxBytes":120}]},
 {"fn":"record","args":["socket-cut",{"route":"/x","inFlight":true},{"now":"T8","file":"<STATE>/life.log","maxBytes":120}]},
 {"fn":"record","args":["idle-exit",{"uptimeMs":5},{"now":"T9","file":"<STATE>/life.log","maxBytes":120}]}
]"#;

fn rotation_ops(then_one: bool) -> JsValue {
    let mut ops: Vec<String> = (0..14).map(|i| format!(r#"{{"fn":"write","args":["hooks","cost-crossed",{{"n":{i},"pad":"0123456789"}},{{"now":"R{i}","file":"<STATE>/rot.log","settings":{{"maxBytes":120,"keptFiles":3}}}}]}}"#)).collect();
    ops.extend((0..if then_one { 3 } else { 0 }).map(|i| format!(r#"{{"fn":"write","args":["hooks","cost-crossed",{{"n":{i}}},{{"now":"S{i}","file":"<STATE>/rot.log","settings":{{"maxBytes":60,"keptFiles":1}}}}]}}"#)));
    parse(&JsStr::from(format!("[{}]", ops.join(",")).as_str())).unwrap()
}

#[test]
fn journal_writer_equals_node() {
    let root = std::env::temp_dir().join(format!("ctxroute-journal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let _tree = Tree(root.clone());
    let mut j = Judge::spawn();
    let ops = parse(&JsStr::from(OPS)).unwrap();
    let configs: [(&str, Option<&str>); 7] = [
        ("absent", None),
        ("debug", Some(r#"{"logging":{"level":"debug","maxBytes":16384,"keptFiles":4,"note":"x"}}"#)),
        ("refused", Some(r#"{"logging":{"level":"loud"}}"#)),
        ("unknown-key", Some(r#"{"logging":{"colour":"red"}}"#)),
        ("broken", Some("{")),
        ("not-object", Some("[1]")),
        ("bom", Some("\u{feff}{\"logging\":{\"level\":\"debug\"}}")),
    ];
    let mut lines = 0;
    for (name, config) in configs {
        lines += scenario(&mut j, &root, name, config, &ops).values().map(|b| b.lines().count()).sum::<usize>();
    }
    let kept = scenario(&mut j, &root, "rotation", None, &rotation_ops(false));
    let rotated = scenario(&mut j, &root, "rotation-lowered", None, &rotation_ops(true));
    // Anti-vacuity: lines were written, the refusal was said, rotation kept its generations.
    assert!(lines > 40, "suspiciously few journal lines: {lines}");
    let refused = snapshot(&root.join("refused").join("node"));
    assert!(refused.values().any(|b| b.contains("event=logging-refused")), "no logging-refused line was written: {refused:?}");
    assert!(kept.contains_key("rot.log.2") && !kept.contains_key("rot.log.3"), "keptFiles 3 did not rotate into exactly two generations: {kept:?}");
    assert!(rotated.contains_key("rot.log") && !rotated.contains_key("rot.log.1"), "keptFiles 1 left a generation: {rotated:?}");
}

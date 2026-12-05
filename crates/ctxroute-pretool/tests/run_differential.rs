//! The PreToolUse body against `src/pretool-core.js` on a real tree, each side over its own state
//! directory and the same corpus and config: once / dumb / turn cadence, an `enforce` refusal and
//! its alternation, a document split over three frames of one invocation and memoised for frames
//! 2..N, another invocation carrying what the first left unserved, a per-source filter badge, the
//! cost meter, categories with a declared identity, the lock-less path under a
//! LIVING lock holder (withheld notice), a stored turn count and declared categories read back,
//! the tool's answer, and a payload that throws.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ctxroute_adapters::Collect;
use ctxroute_category::Identity;
use ctxroute_corpus::Corpus;
use ctxroute_journal::Writer;
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_oracle::testkit::Judge;
use ctxroute_paths::runtime::{Host, node_platform};
use ctxroute_pretool::run::{Io, Options, run};
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::{Resolved, doc_lock_dir};

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn seed(root: &Path) {
    write(root, "file/once.md", "---\nmatch: src/\nmode: once\n---\nonce body");
    write(root, "file/dumb.md", "---\nmatch: src/\nmode: dumb\n---\ndumb body");
    write(root, "file/turn.md", "---\nmatch: src/\nmode: smart\ndriftUnit: turn\nthreshold: 1\n---\nturn body");
    write(root, "file/cat.md", "---\nmatch: src/\nmode: dumb\ncategory: role:subagent\n---\nsubagent only body");
    write(root, "file/team.md", "---\nmatch: src/\nmode: dumb\ncategory: team:alpha\n---\nteam alpha body");
    write(root, "file/enforce.md", "---\nmatch: deny/\nmode: dumb\nenforce: true\n---\nrefusal body");
    let big: String = (0..60).map(|i| format!("line {i} of a document large enough to be split over several frames\n")).collect();
    write(root, "file/big.md", &format!("---\nmatch: big/\nmode: dumb\n---\n# Big doc\n{big}"));
    write(root, "file/cost.md", "---\nmatch: cost/\nmode: dumb\ncost: {\"gesture\": 10}\n---\ncost body that crosses the gesture level");
    write(root, "file/sess.md", "---\nmatch: cost/\nmode: dumb\ncost: {\"session\": 150}\n---\nsession level body");
    write(root, "file/readtool.md", "---\ntool: Read\nmode: dumb\n---\nread tool body");
    // Pressure: a `once` doc that becomes `dumb` past 10% of the window, and a watcher at 20%.
    write(root, "file/tier.md", "---\nmatch: tier/\nmode: once\ntiers: [{\"share\": \"10%\", \"mode\": \"dumb\"}]\n---\ntier body");
    write(root, "file/share.md", "---\nmatch: tier/\nmode: dumb\ncost: {\"share\": \"20%\"}\n---\nshare watcher body");
    write(root, "config.json", r#"{"defaults": {"file": {"filterMode": "blacklist", "filterList": ["Read"]}}}"#);
}

const OPS: &str = r#"[
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/src/a.js"},"session_id":"s1","cwd":"/repo"},"opts":{},"frames":1},
 {"save":["turn-count-","s1",{"turns":2}]},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/src/a.js"},"session_id":"s1","cwd":"/repo"},"opts":{},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/deny/x"},"session_id":"s1","cwd":"/repo"},"opts":{},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/deny/x"},"session_id":"s1","cwd":"/repo"},"opts":{},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/big/x"},"session_id":"s1","cwd":"/repo"},"opts":{"budget":1200,"nbFrames":3,"invocationId":"inv1"},"frames":3},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/src/big/x"},"session_id":"s1","cwd":"/repo"},"opts":{"budget":1200,"nbFrames":3,"invocationId":"inv2","pending":[{"invocationId":"inv1","served":1},{"invocationId":"","served":1},{"invocationId":"ghost","served":2}]},"frames":3},
 {"data":{"tool_name":"Read","tool_input":{"file_path":"/repo/src/big/a.js"},"session_id":"s1","cwd":"/repo"},"opts":{"budget":1200,"nbFrames":3,"invocationId":"inv3"},"frames":3},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/cost/x"},"session_id":"s1","cwd":"/repo"},"opts":{},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/cost/x"},"session_id":"s1","cwd":"/repo"},"opts":{},"frames":1},
 {"save":["category-","s2",{"categories":["team:alpha"]}]},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/src/b.js"},"session_id":"s2","agent_id":"ag1","agent_type":"explorer","cwd":"/repo"},"opts":{"identity":{"idField":"agent_id","typeField":"agent_type","sendsAgentId":true}},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/src/b.js"},"session_id":"s2","cwd":"/repo"},"opts":{"identity":{"idField":"agent_id","typeField":"agent_type","sendsAgentId":true}},"frames":1},
 {"busy":"s3"},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/src/big/c.js"},"session_id":"s3","cwd":"/repo"},"opts":{"budget":1200,"nbFrames":2,"invocationId":"inv4"},"frames":2},
 {"free":"s3"},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/src/c.js"},"session_id":"s3","cwd":"/repo"},"opts":{},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/cost/y"},"session_id":"s4","cwd":"/repo"},"opts":{"after":{"result":"done"}},"frames":1},
 {"save":["wrap-up-","s5",{"observation":{"window":100}}]},
 {"save":["cost-","s5",{"chars":50,"kept":"another writer's key"}]},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/tier/x"},"session_id":"s5","cwd":"/repo"},"opts":{"charsPerToken":2},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/tier/x"},"session_id":"s5","cwd":"/repo"},"opts":{"charsPerToken":2},"frames":1},
 {"data":{"tool_name":"Edit","tool_input":{"file_path":"/repo/tier/x"},"session_id":"s5","cwd":"/repo"},"opts":{},"frames":1},
 {"data":null,"opts":{},"frames":1}
]"#;

fn read(p: &JsStr) -> Option<String> {
    std::fs::read(p.to_utf8_lossy()).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn is_dir(p: &JsStr) -> Option<bool> {
    std::fs::metadata(p.to_utf8_lossy()).ok().map(|m| m.is_dir())
}

/// The event name of each journal line, by the same rule as the oracle.
fn events(journal: &Path) -> JsValue {
    let text = std::fs::read_to_string(journal).unwrap_or_default();
    let name = |l: &str| {
        let words: Vec<&str> = l.split(' ').collect();
        words.iter().find(|w| w.starts_with("event=")).or_else(|| words.get(1)).map_or(JsValue::Undefined, |w| JsValue::from(*w))
    };
    JsValue::Array(text.lines().filter(|l| !l.is_empty()).map(name).collect())
}

fn identity(v: &JsValue) -> Option<Identity> {
    let text = |k: &str| prop(v, &k.into()).as_str().cloned();
    matches!(v, JsValue::Object(_)).then(|| Identity { id_field: text("idField"), type_field: text("typeField"), sends_agent_id: prop(v, &"sendsAgentId".into()) == JsValue::Bool(true) })
}

#[test]
fn pretool_run_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-pretool-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    seed(&base);
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let env_for = |side: &str| -> BTreeMap<&'static str, String> {
        BTreeMap::from([
            ("CTXROUTE_FILEDOCS_DIR", s(&base.join("file"))),
            ("CTXROUTE_DOCS_DIR", s(&base.join("mcp"))),
            ("CTXROUTE_SKILLS_DIR", s(&base.join("skills"))),
            ("CTXROUTE_STATE_DIR", s(&base.join(format!("state-{side}")))),
            ("CTXROUTE_CONFIG_PATH", s(&base.join("config.json"))),
            (if cfg!(windows) { "USERPROFILE" } else { "HOME" }, s(&base)),
        ])
    };
    let env = env_for("rust");
    let env_fn = |n: &str| env.get(n).cloned();
    let root = JsStr::from(base.to_string_lossy().as_ref());
    let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: root.clone(), root: root.clone(), cwd: root, platform: node_platform().into(), read: &read, is_dir: &is_dir };
    let writer = Writer::new(&h, std::process::id());
    let disk = DiskStore { host: &h, writer: &writer };
    let store = Resolved::Disk(&disk);
    let mut corpus = Corpus::default();
    let mut io = Io { collect: Collect { host: &h, corpus: &mut corpus, writer: &writer }, store: &store };
    let ops = parse(&JsStr::from(OPS)).unwrap();
    let st_save = |a: &[JsValue]| store.save_state(&a[0].as_str().unwrap().to_utf8_lossy(), &a[1], &a[2]);
    let mut decisions = std::collections::BTreeSet::new();
    let out: Vec<JsValue> = ops
        .as_array()
        .unwrap()
        .iter()
        .map(|op| {
            if let Some(scope) = prop(op, &"busy".into()).as_str() {
                let dir = doc_lock_dir(&h, &JsValue::String(scope.clone())).unwrap();
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join("holder"), std::process::id().to_string()).unwrap();
                return JsValue::Null;
            }
            if let JsValue::Array(save) = prop(op, &"save".into()) {
                st_save(&save);
                return JsValue::Null;
            }
            if let Some(scope) = prop(op, &"free".into()).as_str() {
                let _ = std::fs::remove_dir_all(doc_lock_dir(&h, &JsValue::String(scope.clone())).unwrap());
                return JsValue::Null;
            }
            let opts = prop(op, &"opts".into());
            let o = |k: &str| prop(&opts, &k.into());
            let pending = o("pending");
            let pending_fn = || pending.clone();
            let harvested = Mutex::new(Vec::<JsValue>::new());
            let on_harvested = |id: &JsStr| harvested.lock().unwrap().push(JsValue::String(id.clone()));
            let mut frames = Vec::new();
            for k in 1..=prop(op, &"frames".into()).as_f64().unwrap_or(1.0) as u32 {
                let options = Options {
                    budget: o("budget").as_f64(),
                    nb_frames: o("nbFrames").as_f64(),
                    frame: Some(f64::from(k)),
                    invocation_id: o("invocationId").as_str().cloned(),
                    after: Some(o("after")).filter(|a| *a != JsValue::Undefined),
                    identity: identity(&o("identity")),
                    pending: Some(&pending_fn),
                    on_harvested: Some(&on_harvested),
                    lock: Some(ctxroute_lock::Options { timeout_ms: 150, unidentified_ms: ctxroute_lock::UNIDENTIFIED_HOLDER_MS }),
                    chars_per_token: o("charsPerToken").as_f64(),
                    collect: None,
                    split: None,
                };
                let mut got = JsValue::Null;
                run(&mut io, &prop(op, &"data".into()), &mut |d, doc, msg| got = JsValue::Array(vec![d.clone(), JsValue::String(doc.clone()), JsValue::String(msg.clone())]), &options);
                if let Some(d) = got.as_array().and_then(|a| a[0].as_str()) {
                    decisions.insert(d.to_utf8_lossy());
                }
                frames.push(got);
            }
            object(vec![("frames", JsValue::Array(frames)), ("harvested", JsValue::Array(harvested.into_inner().unwrap()))])
        })
        .collect();
    let mine = object(vec![("out", JsValue::Array(out)), ("events", events(&base.join("state-rust").join("ctxroute-hooks.log")))]);
    let all = ctxroute_jsvalue::quote(&mine);
    assert!(decisions.contains("deny") && decisions.contains("allow"), "the run never refused and allowed: {decisions:?}");
    // Pressure: the window share, a tier crossing and a count the lock refused, all reached.
    for witness in ["WITHHELD", "DEFERRED", "excluded by filterMode", "excluded by category", "chunk", "inv1", "of the compaction window", "event=tier-crossed", "event=cost-lost"] {
        assert!(all.contains(witness), "the run never exercised {witness:?}: {all}");
    }
    let node_env = env_for("node");
    let env_value = object(node_env.iter().map(|(k, v)| (*k, JsValue::from(v.as_str()))).collect());
    let mut j = Judge::spawn();
    j.check("pretool.run", "pretool", vec![env_value, JsValue::Number(150.0), ops], Ok(mine));
}

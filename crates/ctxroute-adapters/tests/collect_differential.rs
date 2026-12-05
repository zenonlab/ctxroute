//! The collection against `src/collect-core.js` + `src/source-adapters.js` on a real tree: a
//! file corpus (match, tool, empty body, invalid frontmatter, nested), an MCP corpus (server,
//! tool, sub-tool, empty body), a skills store (body, empty body, absent), under several configs
//! (object, `null`, notifications off, per-source defaults). Every accumulator, every badge and
//! every journal line must be equal.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ctxroute_adapters::{Collect, MessageCtx, Source, collect_all};
use ctxroute_corpus::Corpus;
use ctxroute_journal::Writer;
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_oracle::testkit::Judge;
use ctxroute_paths::runtime::{Host, node_platform};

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
    write(root, "file/a.md", "---\nmatch: src/\nmode: dumb\n---\nalpha body");
    write(root, "file/b.md", "---\ntool: WebFetch\nmode: dumb\n---\nbeta body");
    write(root, "file/c.md", "---\nmatch: src/\n---\n   \n");
    write(root, "file/d.md", "---\nmatch: src/\nunknownkey: 1\n---\ninvalid frontmatter body");
    write(root, "file/sub/e.md", "---\nmatch: src/\ntool: [\"WebFetch\", \"Read\"]\nenforce: true\n---\nnested body");
    write(root, "file/f.md", "---\ntool: WebFetch\n---\n");
    write(root, "file/notes.txt", "not a doc");
    write(root, "mcp/srv.md", "---\nmode: once\n---\nserver body");
    write(root, "mcp/srv/run.md", "tool body without frontmatter");
    write(root, "mcp/srv/deploy.md", "---\nmode: dumb\n---\n");
    write(root, "mcp/srv/build.md", "sub-tool body");
    write(root, "mcp/other.md", "other server");
    write(root, "skills/alpha.md", "---\ndescription: a skill\n---\nalpha skill body");
    write(root, "skills/beta.md", "---\ndescription: only metadata\n---\n");
}

const CONFIGS: &str = r#"[
 {"skills": {"alpha": {"match": ["src/"]}, "beta": {"match": ["src/"], "mode": "dumb"}, "ghost": {"match": ["src/"]}},
  "servers": {"srv": {"subToolParam": "action"}}},
 {"showNotification": false, "skills": {"alpha": {"match": ["src/"]}}, "servers": {"srv": {"subToolParam": "action"}},
  "defaults": {"file": {"exclude": ["src/skip"]}}},
 null,
 {"skills": 5, "servers": 7}
]"#;

const CASES: &str = r#"[
 {"payload": {"toolName": "Read", "toolInput": {"file_path": "/repo/src/x.js"}, "cwd": "/repo"}, "fullDoc": "alpha body", "emitted": ["docs/a.md"]},
 {"payload": {"toolName": "Read", "toolInput": {"file_path": "/repo/src/skip/y.js"}, "cwd": "/repo"}, "fullDoc": "", "emitted": []},
 {"payload": {"toolName": "WebFetch", "toolInput": {"url": "https://example.com"}, "cwd": "/repo"}, "fullDoc": "beta body", "emitted": ["docs/b.md"]},
 {"payload": {"toolName": "mcp__srv__run", "toolInput": {"action": "build"}, "cwd": "/repo"}, "fullDoc": "", "emitted": []},
 {"payload": {"toolName": "mcp__srv__deploy", "toolInput": {"action": "deploy"}, "cwd": "/repo"}, "fullDoc": "", "emitted": []},
 {"payload": {"toolName": "mcp__absent__x", "toolInput": {}, "cwd": "/repo"}, "fullDoc": "", "emitted": []},
 {"payload": {"toolName": "Bash", "toolInput": {"command": "cat src/a.js"}, "cwd": "/repo"}, "fullDoc": "", "emitted": []}
]"#;

fn none_read(p: &JsStr) -> Option<String> {
    std::fs::read(p.to_utf8_lossy()).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn is_dir(p: &JsStr) -> Option<bool> {
    std::fs::metadata(p.to_utf8_lossy()).ok().map(|m| m.is_dir())
}

fn hooks_in(journal: &Path) -> JsValue {
    let text = std::fs::read_to_string(journal).unwrap_or_default();
    // The `hook=` token of each line (the error text itself is Rust's, D31).
    let hook = |l: &str| l.split_whitespace().find_map(|w| w.strip_prefix("hook=")).map_or(JsValue::Null, JsValue::from);
    JsValue::Array(text.lines().filter(|l| !l.is_empty()).map(hook).collect())
}

fn run_rust(root: &Path, state: &Path, env: &BTreeMap<&str, String>, config: &JsValue, cases: &JsValue) -> JsValue {
    let env_fn = |n: &str| env.get(n).cloned();
    let base = JsStr::from(root.to_string_lossy().as_ref());
    let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: base.clone(), root: base.clone(), cwd: base, platform: node_platform().into(), read: &none_read, is_dir: &is_dir };
    let writer = Writer::new(&h, std::process::id());
    let mut corpus = Corpus::default();
    let mut cx = Collect { host: &h, corpus: &mut corpus, writer: &writer };
    let out: Vec<JsValue> = cases
        .as_array()
        .unwrap()
        .iter()
        .map(|c| match collect_all(&mut cx, config, &prop(c, &"payload".into())) {
            Err(e) => object(vec![("error", JsValue::from(e.error.as_str()))]),
            Ok(acc) => {
                let ctx = MessageCtx { full_doc: prop(c, &"fullDoc".into()), config: config.clone(), emitted: prop(c, &"emitted".into()), acc: &acc };
                let mut messages = Vec::new();
                for a in ctxroute_adapters::ADAPTERS {
                    let injected: Vec<JsStr> = acc.matched.iter().filter(|d| acc.owner.get(d).and_then(JsValue::as_str) == Some(&JsStr::from(a.id()))).cloned().collect();
                    if !injected.is_empty() {
                        let m = Source::message(a, &injected, &ctx).map_or_else(|e| object(vec![("error", JsValue::from(e.error.as_str()))]), JsValue::String);
                        messages.push((a.id(), m));
                    }
                }
                object(vec![("acc", acc.to_value()), ("messages", object(messages))])
            }
        })
        .collect();
    object(vec![("out", JsValue::Array(out)), ("hooks", hooks_in(&state.join("ctxroute-hooks.log"))), ("loaded", ctxroute_adapters::load_config(&h))])
}

#[test]
fn collection_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-collect-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    seed(&base);
    let configs = parse(&JsStr::from(CONFIGS)).unwrap();
    let cases = parse(&JsStr::from(CASES)).unwrap();
    let mut j = Judge::spawn();
    let mut owners = std::collections::BTreeSet::new();
    for (i, config) in configs.as_array().unwrap().iter().enumerate() {
        // One state directory per side and per config: each side's journal is its own.
        // The config FILE loadConfig reads: valid JSON, a BOM before JSON, `null`, not JSON.
        let file_text = ["{\"showNotification\": false, \"skills\": {}}", "\u{feff}{\"showNotification\": true}", "null", "{not json"][i];
        std::fs::write(base.join(format!("config-{i}.json")), file_text).unwrap();
        let mut answers = Vec::new();
        for side in ["node", "rust"] {
            let state = base.join(format!("state-{side}-{i}"));
            std::fs::create_dir_all(&state).unwrap();
            let s = |p: &Path| p.to_string_lossy().into_owned();
            let env: BTreeMap<&str, String> = BTreeMap::from([
                ("CTXROUTE_FILEDOCS_DIR", s(&base.join("file"))),
                ("CTXROUTE_DOCS_DIR", s(&base.join("mcp"))),
                ("CTXROUTE_SKILLS_DIR", s(&base.join("skills"))),
                ("CTXROUTE_STATE_DIR", s(&state)),
                ("CTXROUTE_CONFIG_PATH", s(&base.join(format!("config-{i}.json")))),
                (if cfg!(windows) { "USERPROFILE" } else { "HOME" }, s(&base)),
            ]);
            answers.push((env, state));
        }
        let (node_env, _) = &answers[0];
        let (rust_env, rust_state) = &answers[1];
        let mine = run_rust(&base, rust_state, rust_env, config, &cases);
        let all = ctxroute_jsvalue::quote(&mine);
        for id in ["file", "tool", "mcp", "skill"] {
            if all.contains(&format!("\"{id}\":\"")) {
                owners.insert(id);
            }
        }
        let env_value = object(node_env.iter().map(|(k, v)| (*k, JsValue::from(v.as_str()))).collect());
        j.check("collect.io", &format!("config #{i}"), vec![env_value, config.clone(), cases.clone()], Ok(mine));
    }
    assert_eq!(owners.len(), 4, "a source never collected anything: {owners:?}");
}

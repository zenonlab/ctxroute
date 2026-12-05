//! `volume_watched` against `src/collect-core.js` `volumeWatched` on real trees: a volume word
//! (`cost`/`gap`/`tiers`) declared by the config alone, by a file doc (valid or not), by an MCP
//! doc, or only NAMED in a body (no declaration). Each tree is judged with the cache OFF (a
//! spawned hook) and ON (the daemon), and both must equal Node.
//! DECLARED DIVERGENCE (D118, the only one): on a tree whose corpus folder is ABSENT the Node
//! oracle (frozen at 7502d00) throws, which killed every injection of an install without
//! `docs/mcp/`; Rust answers false (an absent root holds no doc). The exception is typed and
//! must stay alive: Node must still throw there, and Rust must answer false where it does.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ctxroute_adapters::{Collect, volume_watched};
use ctxroute_corpus::Corpus;
use ctxroute_journal::Writer;
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_oracle::testkit::Judge;
use ctxroute_paths::runtime::{Host, node_platform};

struct Tree(PathBuf);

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

const TIERS: &str = "tiers: [{\"share\": \"10%\", \"mode\": \"dumb\"}]";

/// Which corpus folders a tree has. Only `Both` is compared with Node as is (D118).
#[derive(Clone, Copy, PartialEq)]
enum Folders {
    Both,
    /// The oracle throws on the absent root: the declared divergence.
    NoneAtAll,
    NoMcp,
}

/// (name, files under the tree, its folders).
fn trees() -> Vec<(&'static str, Vec<(&'static str, String)>, Folders)> {
    use Folders::{Both, NoMcp, NoneAtAll};
    vec![
        ("empty", vec![], Both),
        ("absent folders", vec![], NoneAtAll),
        ("absent mcp folder", vec![("file/a.md", "---\nmatch: src/\n---\nbody".into())], NoMcp),
        ("file doc", vec![("file/a.md", "---\nmatch: src/\ncost: {\"gesture\": 10}\n---\nbody".into())], Both),
        ("invalid file doc", vec![("file/a.md", "---\nmatch: src/\ncost: {\"gesture\": 10}\nresponse: x\n---\nbody".into())], Both),
        ("named in a body", vec![("file/a.md", "---\nmatch: src/\n---\ncost: 5 and gap: 3 and tiers: none".into()), ("mcp/b.md", "---\nmcp: srv\n---\ngap: 9".into())], Both),
        ("mcp doc", vec![("file/a.md", "---\nmatch: src/\n---\nbody".into()), ("mcp/b.md", format!("---\nmcp: srv\n{TIERS}\n---\nbody"))], Both),
        ("nested mcp doc", vec![("mcp/sub/c.md", "---\nmcp: srv\ngap: {\"chars\": 5}\n---\nbody".into())], Both),
    ]
}

const CONFIGS: &str = r#"[
 {},
 {"defaults": {"file": {"cost": {"gesture": 5}}}},
 {"defaultGap": {"chars": 10}},
 {"skills": {"s": {"gap": {"chars": 5}}}},
 {"defaults": {"mcp": {"mode": "dumb"}}}
]"#;

fn rust(root: &Path, env: &BTreeMap<&str, String>, configs: &JsValue, cached: bool) -> JsValue {
    let env_fn = |n: &str| env.get(n).cloned();
    let base = JsStr::from(root.to_string_lossy().as_ref());
    let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: base.clone(), root: base.clone(), cwd: base, platform: node_platform().into(), read: &read, is_dir: &is_dir };
    let writer = Writer::new(&h, std::process::id());
    let mut corpus = Corpus::default();
    if cached {
        corpus.enable_cache(ctxroute_corpus::kernel_watch(), 0, 0, 0);
    }
    let mut cx = Collect { host: &h, corpus: &mut corpus, writer: &writer };
    // Twice per config with the cache: the second answer comes from the memo.
    let rounds = if cached { 2 } else { 1 };
    let answers: Vec<JsValue> = configs
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let mut last = JsValue::Null;
            for _ in 0..rounds {
                last = volume_watched(&mut cx, c).map_or_else(|_| JsValue::from("ERR"), JsValue::Bool);
            }
            last
        })
        .collect();
    JsValue::Array(answers)
}

#[test]
fn volume_watched_equals_node() {
    let configs = parse(&JsStr::from(CONFIGS)).unwrap();
    let mut j = Judge::spawn();
    let (mut armed, mut asleep) = (0, 0);
    let mut defects = 0;
    for (i, (name, files, folders)) in trees().into_iter().enumerate() {
        let base = std::env::temp_dir().join(format!("ctxroute-volume-{}-{i}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let _tree = Tree(base.clone());
        std::fs::create_dir_all(&base).unwrap();
        if folders != Folders::NoneAtAll {
            std::fs::create_dir_all(base.join("file")).unwrap();
        }
        if folders == Folders::Both {
            std::fs::create_dir_all(base.join("mcp")).unwrap();
        }
        for (rel, text) in &files {
            let p = base.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let s = |p: &Path| p.to_string_lossy().into_owned();
        let env = BTreeMap::from([
            ("CTXROUTE_FILEDOCS_DIR", s(&base.join("file"))),
            ("CTXROUTE_DOCS_DIR", s(&base.join("mcp"))),
            ("CTXROUTE_SKILLS_DIR", s(&base.join("skills"))),
            ("CTXROUTE_STATE_DIR", s(&base.join("state"))),
            ("CTXROUTE_CONFIG_PATH", s(&base.join("config.json"))),
            (if cfg!(windows) { "USERPROFILE" } else { "HOME" }, s(&base)),
        ]);
        let cold = rust(&base, &env, &configs, false);
        let warm = rust(&base, &env, &configs, true);
        assert_eq!(cold, warm, "{name}: the daemon (cache on) and a spawned hook (cache off) disagree");
        for v in cold.as_array().unwrap() {
            match v {
                JsValue::Bool(true) => armed += 1,
                JsValue::Bool(false) => asleep += 1,
                _ => {}
            }
        }
        let env_value = object(env.iter().map(|(k, v)| (*k, JsValue::from(v.as_str()))).collect());
        if folders == Folders::Both {
            j.check("collect.volumeWatched", name, vec![env_value, configs.clone()], Ok(cold));
            continue;
        }
        // D118: where Node throws, Rust says false; everywhere else they agree.
        let node = j.oracle.call("collect.volumeWatched", &[env_value, configs.clone()]).expect("oracle");
        for (n, r) in node.as_array().unwrap().iter().zip(cold.as_array().unwrap()) {
            if *n == JsValue::from("ERR") {
                defects += 1;
                assert_eq!(*r, JsValue::Bool(false), "{name}: an absent root must arm nothing");
            } else {
                assert_eq!(n, r, "{name}: outside the declared divergence Node and Rust must agree");
            }
        }
    }
    assert!(defects >= 4, "the declared divergence D118 is dead ({defects} oracle throws): remove the exception");
    // Anti-vacuity: the corpora alone arm it (first config `{}`) and leave it asleep.
    assert!(armed >= 10 && asleep >= 4, "anti-vacuity: armed {armed}, asleep {asleep}");
}

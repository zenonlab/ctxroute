//! The write guard against `src/guard-core.js` on a real tree: a valid doc is silence, a broken
//! doc of each corpus (file, MCP, session) blocks with its validator's reasons, the FIRST broken
//! path wins, a path outside the fleet, a missing file, a directory named `.md` and a path that
//! is not a string are fail-open, the folder match ignores case and separators, and a refused
//! docs folder (a relative `docsDir` in the config) is said in the hooks journal.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ctxroute_hooks::guard::run;
use ctxroute_journal::Writer;
use ctxroute_jsvalue::{JsStr, JsValue, object};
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

fn read(p: &JsStr) -> Option<String> {
    std::fs::read(p.to_utf8_lossy()).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn is_dir(p: &JsStr) -> Option<bool> {
    std::fs::metadata(p.to_utf8_lossy()).ok().map(|m| m.is_dir())
}

fn s(p: &Path) -> JsValue {
    JsValue::from(p.to_string_lossy().as_ref())
}

/// Up to the first ` at=` or ` pid=` (a stack place, a process id: neither is behaviour).
fn cut(l: &str) -> &str {
    [l.find(" at="), l.find(" pid=")].into_iter().flatten().min().map_or(l, |i| &l[..i])
}

/// The journal's lines without their timestamp, by the oracle's rule.
fn lines(journal: &Path) -> JsValue {
    let text = std::fs::read_to_string(journal).unwrap_or_default();
    JsValue::Array(text.lines().filter(|l| !l.is_empty()).map(|l| JsValue::from(cut(l.split_once(' ').map_or(l, |(_, rest)| rest)))).collect())
}

#[test]
fn guard_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-guard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    write(&base, "file/ok.md", "---\nmatch: src/\nmode: once\n---\nfine body");
    write(&base, "file/bad.md", "---\nmatch: src/\nmode: bogus\n---\nbroken body");
    write(&base, "file/sub/nested.md", "---\nmatch: src/\nthreshold: -3\n---\nnested broken body");
    write(&base, "mcp/bad.md", "---\nmode: bogus\n---\nmcp body");
    write(&base, "session/bad.md", "---\nmode: dumb\n---\nsession body");
    write(&base, "refusing.json", r#"{"docsDir": "relative/mcp"}"#);
    write(&base, "session/ok.md", "---\nnote: fine\n---\nsession body");
    std::fs::create_dir_all(base.join("file/folder.md")).unwrap();
    let f = |rel: &str| s(&base.join(rel));
    let upper = JsValue::from(base.join("FILE").join("BAD.MD").to_string_lossy().replace('\\', "/").as_str());
    let lists = JsValue::Array(vec![
        JsValue::Array(vec![f("file/ok.md")]),
        JsValue::Array(vec![f("file/bad.md")]),
        JsValue::Array(vec![f("mcp/bad.md")]),
        JsValue::Array(vec![f("session/bad.md")]),
        JsValue::Array(vec![f("session/ok.md")]),
        JsValue::Array(vec![upper]),
        JsValue::Array(vec![f("file/ok.md"), f("file/missing.md"), f("file/bad.md"), f("mcp/bad.md")]),
        JsValue::Array(vec![f("file/folder.md")]),
        JsValue::Array(vec![JsValue::Number(42.0), JsValue::Null, f("file/notes.txt"), f("file/sub/nested.md")]),
        JsValue::Array(vec![s(&base.join("elsewhere").join("bad.md"))]),
        JsValue::Array(vec![]),
    ]);
    let env_for = |side: &str, docs: Option<String>| -> BTreeMap<&'static str, String> {
        let mut env = BTreeMap::from([
            ("CTXROUTE_FILEDOCS_DIR", base.join("file").to_string_lossy().into_owned()),
            ("CTXROUTE_SESSIONDOCS_DIR", base.join("session").to_string_lossy().into_owned()),
            ("CTXROUTE_STATE_DIR", base.join(format!("state-{side}")).to_string_lossy().into_owned()),
            ("CTXROUTE_CONFIG_PATH", base.join("refusing.json").to_string_lossy().into_owned()),
            (if cfg!(windows) { "USERPROFILE" } else { "HOME" }, base.to_string_lossy().into_owned()),
        ]);
        if let Some(d) = docs {
            env.insert("CTXROUTE_DOCS_DIR", d);
        }
        env
    };
    let mut j = Judge::spawn();
    let mut blocked = 0;
    for (case, docs) in [("good", Some(base.join("mcp").to_string_lossy().into_owned())), ("refused", None)] {
        let env = env_for(&format!("rust-{case}"), docs.clone());
        let env_fn = |n: &str| env.get(n).cloned();
        let root = JsStr::from(base.to_string_lossy().as_ref());
        let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: root.clone(), root: root.clone(), cwd: root, platform: node_platform().into(), read: &read, is_dir: &is_dir };
        let writer = Writer::new(&h, std::process::id());
        let out: Vec<JsValue> = lists.as_array().unwrap().iter().map(|l| run(&h, &writer, l.as_array().unwrap()).unwrap_or(JsValue::Null)).collect();
        blocked += out.iter().filter(|v| **v != JsValue::Null).count();
        let logged = lines(&base.join(format!("state-rust-{case}")).join("ctxroute-hooks.log"));
        if case == "refused" {
            assert!(logged.as_array().is_some_and(|l| !l.is_empty()), "the refused docs folder was never said in the journal");
        }
        let mine = object(vec![("out", JsValue::Array(out)), ("lines", logged)]);
        let node_env = env_for(&format!("node-{case}"), docs);
        let env_value = object(node_env.iter().map(|(k, v)| (*k, JsValue::from(v.as_str()))).collect());
        j.check("guard.run", case, vec![env_value, lists.clone()], Ok(mine));
    }
    assert!(blocked >= 5, "the guard blocked only {blocked} time(s): the broken docs were never judged");
}

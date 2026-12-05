//! The corpus reader and its cache against `src/corpus.js` + `src/corpus-cache.js` on the real
//! disk, each side over its own identical tree, both caches driven by the SAME scripted watch
//! (`fire` = the kernel reports a directory, `failWatch` = it refuses to watch one): every answer,
//! every count and the set of open watches must be equal. The kernel watch itself is proven in
//! ctxroute-sys; here, a real-kernel cell proves the production cache never serves a stale doc.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use ctxroute_corpus::Corpus;
use ctxroute_corpus::cache::Watch;
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_oracle::testkit::Judge;

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[derive(Default)]
struct Script {
    fires: HashMap<String, u64>,
    failing: HashSet<String>,
    open: Vec<(u64, String)>,
    next: u64,
}

struct Fake {
    id: u64,
    dir: String,
    seen_fires: u64,
    script: Rc<RefCell<Script>>,
}

impl Watch for Fake {
    fn changed(&mut self) -> bool {
        self.script.borrow().fires.get(&self.dir).copied().unwrap_or(0) > self.seen_fires
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.script.borrow_mut().open.retain(|(id, _)| *id != self.id);
    }
}

fn arm(script: &Rc<RefCell<Script>>) -> Box<ctxroute_corpus::cache::Arm> {
    let script = script.clone();
    Box::new(move |d: &PathBuf| {
        let dir = d.to_string_lossy().into_owned();
        let mut s = script.borrow_mut();
        if s.failing.contains(&dir) {
            return Err(io::Error::other("watch refused"));
        }
        s.next += 1;
        let (id, seen_fires) = (s.next, s.fires.get(&dir).copied().unwrap_or(0));
        s.open.push((id, dir.clone()));
        Ok(Box::new(Fake { id, dir, seen_fires, script: script.clone() }) as Box<dyn Watch>)
    })
}

fn err(e: &io::Error) -> JsValue {
    let code = if e.kind() == io::ErrorKind::NotFound { "ENOENT" } else { "EOTHER" };
    object(vec![("error", JsValue::from(code))])
}

fn strings<I: IntoIterator<Item = String>>(v: I) -> JsValue {
    JsValue::Array(v.into_iter().map(|x| JsValue::from(x.as_str())).collect())
}

fn run(c: &mut Corpus, script: &Rc<RefCell<Script>>, root: &str, op: &JsValue) -> JsValue {
    let mut a = op.field("args").as_array().map(<[JsValue]>::to_vec).unwrap_or_default();
    a.resize(3.max(a.len()), JsValue::Undefined);
    let text = |v: &JsValue| v.as_str().map(|s| s.to_utf8_lossy()).unwrap_or_default();
    let fix = |v: &JsValue| text(v).replace("<ROOT>", root).replace("<SEP>", std::path::MAIN_SEPARATOR_STR);
    let num = |v: &JsValue| v.as_f64().unwrap_or(0.0) as usize;
    match text(op.field("fn")).as_str() {
        "enable" => {
            c.enable_cache(arm(script), num(&a[0]), num(&a[1]), num(&a[2]));
            JsValue::Null
        }
        "disable" => {
            c.disable_cache();
            JsValue::Null
        }
        "read" => c.read_corpus(&fix(&a[0]), &text(&a[1])).unwrap_or_else(|e| err(&e)),
        "readDirs" => {
            let mut dirs = Vec::new();
            match c.read_corpus_with_dirs(&fix(&a[0]), &text(&a[1]), &mut dirs) {
                Ok(corpus) => object(vec![("c", corpus), ("d", strings(dirs.iter().map(|d| d.to_string_lossy().into_owned())))]),
                Err(e) => err(&e),
            }
        }
        "readDoc" => c.read_doc(&fix(&a[0])).map_or_else(|e| err(&e), |t| JsValue::from(t.as_str())),
        "fire" => {
            *script.borrow_mut().fires.entry(fix(&a[0])).or_insert(0) += 1;
            JsValue::Null
        }
        "failWatch" => {
            script.borrow_mut().failing.insert(fix(&a[0]));
            JsValue::Null
        }
        "write" => {
            std::fs::write(fix(&a[0]), text(&a[1])).unwrap();
            JsValue::Null
        }
        "counts" => JsValue::Array(vec![c.cache_size(), c.cached_files(), c.cached_watchers()].into_iter().map(|n| JsValue::Number(n as f64)).collect()),
        "open" => {
            // Node's watcher callbacks run between requests: drop what has fired first.
            c.cached_watchers();
            strings(script.borrow().open.iter().map(|(_, d)| d.clone()))
        }
        other => panic!("unknown op {other}"),
    }
}

fn seed(root: &Path) {
    let docs = root.join("docs");
    std::fs::create_dir_all(docs.join("sub").join("deep")).unwrap();
    std::fs::create_dir_all(docs.join("empty")).unwrap();
    std::fs::create_dir_all(root.join("other")).unwrap();
    std::fs::create_dir_all(root.join("third")).unwrap();
    std::fs::write(docs.join("a.md"), "alpha").unwrap();
    std::fs::write(docs.join("b.md"), "\u{feff}bom \u{e9}\u{4e2d}\u{1f600}").unwrap();
    std::fs::write(docs.join("notes.txt"), "not a doc").unwrap();
    std::fs::write(docs.join("README.MD"), "upper case extension is not .md").unwrap();
    std::fs::write(docs.join("sub").join("c.md"), "charlie\r\nline").unwrap();
    std::fs::write(docs.join("sub").join("deep").join("d.md"), [0x66, 0xff, 0xfe, 0x6f, 0xc3]).unwrap();
    std::fs::write(docs.join("big.md"), "x".repeat(80)).unwrap();
    std::fs::write(root.join("other").join("o.md"), "other").unwrap();
    std::fs::write(root.join("third").join("t.md"), "third").unwrap();
}

const OPS: &str = r#"[
 {"fn":"read","args":["<ROOT><SEP>docs",""]}, {"fn":"readDirs","args":["<ROOT><SEP>docs","p/"]},
 {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>a.md"]}, {"fn":"read","args":["<ROOT><SEP>missing",""]}, {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>none.md"]},
 {"fn":"counts"},
 {"fn":"enable","args":[2,2,50]},
 {"fn":"read","args":["<ROOT><SEP>docs",""]}, {"fn":"counts"}, {"fn":"open"},
 {"fn":"write","args":["<ROOT><SEP>docs<SEP>a.md","alpha changed"]},
 {"fn":"read","args":["<ROOT><SEP>docs",""]},
 {"fn":"fire","args":["<ROOT><SEP>docs<SEP>sub<SEP>deep"]}, {"fn":"counts"}, {"fn":"open"},
 {"fn":"read","args":["<ROOT><SEP>docs",""]}, {"fn":"counts"},
 {"fn":"read","args":["<ROOT><SEP>other","x/"]}, {"fn":"read","args":["<ROOT><SEP>third",""]}, {"fn":"counts"},
 {"fn":"read","args":["<ROOT><SEP>docs","again/"]}, {"fn":"counts"},
 {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>a.md"]}, {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>big.md"]}, {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>b.md"]},
 {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>sub<SEP>c.md"]}, {"fn":"counts"}, {"fn":"open"},
 {"fn":"write","args":["<ROOT><SEP>docs<SEP>big.md","rewritten big"]}, {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>big.md"]},
 {"fn":"write","args":["<ROOT><SEP>docs<SEP>a.md","alpha third"]}, {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>a.md"]},
 {"fn":"fire","args":["<ROOT><SEP>docs"]}, {"fn":"readDoc","args":["<ROOT><SEP>docs<SEP>a.md"]}, {"fn":"counts"},
 {"fn":"failWatch","args":["<ROOT><SEP>docs<SEP>sub"]}, {"fn":"read","args":["<ROOT><SEP>docs",""]}, {"fn":"counts"}, {"fn":"open"},
 {"fn":"readDirs","args":["<ROOT><SEP>docs",""]},
 {"fn":"disable"}, {"fn":"counts"}, {"fn":"open"},
 {"fn":"enable","args":[0,0,0]}, {"fn":"read","args":["<ROOT><SEP>other",""]}, {"fn":"counts"}, {"fn":"disable"}
]"#;

#[test]
fn corpus_reads_equal_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-corpus-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    let (node_root, rust_root) = (base.join("node"), base.join("rust"));
    seed(&node_root);
    seed(&rust_root);
    let ops = parse(&JsStr::from(OPS)).unwrap();
    let rust_text = rust_root.to_string_lossy().into_owned();
    let script = Rc::new(RefCell::new(Script::default()));
    let mut c = Corpus::default();
    let mine: Vec<JsValue> = ops.as_array().unwrap().iter().map(|op| run(&mut c, &script, &rust_text, op)).collect();
    // Paths come back with the Rust root; Node's come back as <ROOT>.
    let mine = parse(&JsStr::from(ctxroute_jsvalue::quote(&JsValue::Array(mine)).replace(&ctxroute_jsvalue::quote(&JsValue::from(rust_text.as_str())).trim_matches('"').to_string(), "<ROOT>").as_str())).unwrap();
    let mut j = Judge::spawn();
    j.check("corpus.io", "corpus", vec![JsValue::from(node_root.to_string_lossy().as_ref()), ops], Ok(mine.clone()));
    // Anti-vacuity: the cache held and served a stale root until fired, then the fresh text.
    let all = ctxroute_jsvalue::quote(&mine);
    // One root cached with one watch per walked directory (docs, empty, sub, deep), the rewrite
    // served stale until the kernel spoke, then fresh.
    assert!(all.contains("[1,0,4]"), "the cached root did not hold four watches: {all}");
    assert!(all.contains("rewritten big"), "a doc over the character ceiling was served from the cache: {all}");
    assert!(all.contains("alpha changed") && all.contains("alpha third"), "the stale-then-fresh sequence was not exercised: {all}");
}

#[test]
fn a_derived_root_releases_its_texts_yet_never_serves_them_empty() {
    let base = std::env::temp_dir().join(format!("ctxroute-corpus-release-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    seed(&base);
    let docs = base.join("docs").to_string_lossy().into_owned();
    let mut c = Corpus::default();
    c.enable_cache(ctxroute_corpus::kernel_watch(), 0, 0, 0);
    let count = |v: &JsValue| v.as_array().map_or(0, <[JsValue]>::len);
    let a = c.derived(&docs, "", &count).unwrap();
    let b = c.derived(&docs, "", &count).unwrap();
    assert!(*a > 0, "anti-vacuity: the seeded corpus is empty");
    assert!(std::sync::Arc::ptr_eq(&a, &b), "the derived value was rebuilt while nothing changed");
    let fresh = ctxroute_corpus::walk(&docs, "", &mut Vec::new()).map(JsValue::Array).unwrap();
    assert_eq!(c.read_corpus(&docs, "").unwrap(), fresh, "a plain read after the release did not serve the full texts");
    std::fs::write(base.join("docs").join("added.md"), "added").unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while *c.derived(&docs, "", &count).unwrap() != *a + 1 {
        assert!(std::time::Instant::now() < end, "the derived value did not see a doc added after the release");
        std::thread::yield_now();
    }
}

#[test]
fn the_kernel_cache_never_serves_a_stale_doc() {
    let base = std::env::temp_dir().join(format!("ctxroute-corpus-kernel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    seed(&base);
    let docs = base.join("docs").to_string_lossy().into_owned();
    let mut c = Corpus::default();
    c.enable_cache(ctxroute_corpus::kernel_watch(), 0, 0, 0);
    let first = c.read_corpus(&docs, "").unwrap();
    assert_eq!(c.cache_size(), 1, "the kernel cache did not hold the root");
    assert_eq!(c.read_corpus(&docs, "").unwrap(), first);
    for (i, change) in ["rewrite", "create", "remove"].iter().enumerate() {
        let target = base.join("docs").join("sub").join(if *change == "create" { "new.md" } else { "c.md" });
        match *change {
            "remove" => std::fs::remove_file(&target).unwrap(),
            _ => std::fs::write(&target, format!("version {i}")).unwrap(),
        }
        let fresh = ctxroute_corpus::walk(&docs, "", &mut Vec::new()).map(JsValue::Array).unwrap();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while c.read_corpus(&docs, "").unwrap() != fresh {
            assert!(std::time::Instant::now() < end, "{change}: the cache kept serving a stale corpus");
            std::thread::yield_now();
        }
    }
}

#[test]
fn read_derived_reuses_its_value_until_the_kernel_says_the_root_moved() {
    let base = std::env::temp_dir().join(format!("ctxroute-corpus-read-derived-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    seed(&base);
    let docs = base.join("docs").to_string_lossy().into_owned();
    let mut c = Corpus::default();
    let count = |v: &JsValue| v.as_array().map_or(0, <[JsValue]>::len);
    let any = |v: &JsValue| v.as_array().is_some_and(|a| !a.is_empty());
    // Cache off (a spawned hook): derived at every call.
    let (x, y) = (c.read_derived(&docs, "", &count).unwrap(), c.read_derived(&docs, "", &count).unwrap());
    assert!(*x > 0 && *x == *y && !std::sync::Arc::ptr_eq(&x, &y), "cache off must derive afresh");
    c.enable_cache(ctxroute_corpus::kernel_watch(), 0, 0, 0);
    let a = c.read_derived(&docs, "", &count).unwrap();
    assert!(std::sync::Arc::ptr_eq(&a, &c.read_derived(&docs, "", &count).unwrap()), "the value was rebuilt while nothing changed");
    // Two value types on one root live side by side, and the texts stay served whole.
    assert!(*c.read_derived(&docs, "", &any).unwrap());
    assert!(std::sync::Arc::ptr_eq(&a, &c.read_derived(&docs, "", &count).unwrap()), "a second type evicted the first");
    let fresh = ctxroute_corpus::walk(&docs, "", &mut Vec::new()).map(JsValue::Array).unwrap();
    assert_eq!(c.read_corpus(&docs, "").unwrap(), fresh, "the kept texts were released");
    std::fs::write(base.join("docs").join("added.md"), "added").unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while *c.read_derived(&docs, "", &count).unwrap() != *a + 1 {
        assert!(std::time::Instant::now() < end, "the value did not see a doc added under the watch");
        std::thread::yield_now();
    }
}

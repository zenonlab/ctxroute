//! The state stores against Node on the REAL disk: one script of calls (disk store, lock
//! addresses, backends, the turn increment, named memory stores with their snapshot, the sweep)
//! runs in fresh Node modules and in Rust, each over its own state directory; the answers must be
//! equal and the two directories must hold the same files with the same bytes.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::{Duration, SystemTime};

use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_journal::Writer;
use ctxroute_lock::Options;
use ctxroute_oracle::testkit::Judge;
use ctxroute_paths::runtime::{Host, node_platform};
use ctxroute_store::disk::DiskStore;
use ctxroute_store::eviction::{SweepOpts, sweep};
use ctxroute_store::memory::MemoryStore;
use ctxroute_store::resolve::{Resolved, doc_lock_dir, lock_dir_for_key, resolve_backend, resolve_store, turn_lock_dir};
use ctxroute_store::turn::bump;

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

fn s(v: &JsValue) -> String {
    v.as_str().map(|x| x.to_utf8_lossy()).unwrap_or_default()
}

fn path(r: Result<std::path::PathBuf, String>) -> JsValue {
    match r {
        Ok(p) => JsValue::from(p.to_string_lossy().as_ref()),
        Err(e) => object(vec![("error", JsValue::from(e.as_str()))]),
    }
}

fn n(x: usize) -> JsValue {
    JsValue::Number(x as f64)
}

fn strings(v: Vec<String>) -> JsValue {
    JsValue::Array(v.iter().map(|x| JsValue::from(x.as_str())).collect())
}

/// Every file under `dir` with its bytes (directories by name).
fn snapshot(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for e in ctxroute_sys::dir::read_dir(dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let body = if e.path().is_dir() { "<dir>".to_string() } else { std::fs::read_to_string(e.path()).unwrap_or_default() };
        // A journal line: the system-clock instant (ctxroute-time) and Node's JS stack frame
        // (`at=`, no Rust equivalent, D30) are not compared.
        let body = if name.ends_with(".log") { body.split('\n').map(|l| { let l = if l.len() > 24 && l.as_bytes()[23] == b'Z' { format!("<now>{}", &l[24..]) } else { l.to_string() }; match (l.find(" at="), l.find(" pid=")) { (Some(a), Some(p)) if a < p => format!("{}{}", &l[..a], &l[p..]), _ => l } }).collect::<Vec<_>>().join("\n") } else { body };
        out.insert(name, body);
    }
    out
}

#[allow(clippy::too_many_lines)]
fn run<'a>(disk: &'a DiskStore<'a>, w: &'a Writer<'a>, state: &str, mems: &mut HashMap<String, MemoryStore<'a>>, op: &JsValue) -> JsValue {
    let mut a = op.field("args").as_array().map(<[JsValue]>::to_vec).unwrap_or_default();
    a.resize(5.max(a.len()), JsValue::Undefined);
    let fix = |v: &JsValue| s(v).replace("<STATE>", state);
    let h = disk.host;
    match s(op.field("fn")).as_str() {
        "storeFile" => disk.store_file(&s(&a[0]), &a[1]).map_or(JsValue::Null, JsValue::String),
        "loadState" => disk.load_state(&s(&a[0]), &a[1]),
        "saveState" => {
            disk.save_state(&s(&a[0]), &a[1], &a[2]);
            JsValue::Null
        }
        "purgeByPrefix" => n(disk.purge_by_prefix(&s(&a[0]), a[1].as_array().map(|l| l.iter().map(s).collect()))),
        "docLockDir" => path(doc_lock_dir(h, &a[0])),
        "turnLockDir" => path(turn_lock_dir(h, &a[0])),
        "lockDirForKey" => path(lock_dir_for_key(h, &s(&a[0]))),
        "resolve" => {
            let name = a[0].as_str().map(|x| x.to_utf8_lossy());
            match resolve_backend(name.as_deref()).and_then(|b| resolve_store(b, disk)) {
                Err(e) => object(vec![("error", JsValue::from(e.as_str()))]),
                Ok(r) => {
                    let kind = match &r {
                        Resolved::Disk(_) => "disk",
                        Resolved::Absent => "none",
                        Resolved::Memory(_) => "memory",
                    };
                    let locked = r.with_lock(&Path::new(state).join(".lock-probe"), || "ran", &Options::default()).unwrap_or("fallback");
                    object(vec![("kind", JsValue::from(kind)), ("locked", JsValue::from(locked))])
                }
            }
        }
        "bumpDisk" => JsValue::Number(bump(&Resolved::Disk(disk), &s(&a[0]), &a[1])),
        "memNew" => {
            let snap = (!matches!(a[1], JsValue::Null)).then(|| fix(&a[1]));
            let durable = (a[2] == JsValue::Bool(true)).then_some(disk);
            mems.insert(s(&a[0]), MemoryStore::new(snap, durable, w));
            JsValue::Null
        }
        "memLoad" => mems[&s(&a[0])].load_state(&s(&a[1]), &a[2]),
        "memSave" => {
            mems[&s(&a[0])].save_state(&s(&a[1]), &a[2], &a[3]);
            JsValue::Null
        }
        "memPurge" => n(mems[&s(&a[0])].purge(&s(&a[1]))),
        "memFlush" => JsValue::Bool(mems[&s(&a[0])].flush()),
        "memRestore" => n(mems[&s(&a[0])].restore()),
        "memSize" => n(mems[&s(&a[0])].size()),
        "memScopes" => JsValue::Array(mems[&s(&a[0])].scopes().into_iter().map(JsValue::String).collect()),
        "bumpMem" => {
            let m = mems.remove(&s(&a[0])).expect("memory store");
            let r = Resolved::Memory(m);
            let v = bump(&r, &s(&a[1]), &a[2]);
            if let Resolved::Memory(m) = r {
                mems.insert(s(&a[0]), m);
            }
            JsValue::Number(v)
        }
        "sweep" => {
            let r = sweep(w, &SweepOpts { dir: Some(fix(&a[0])), now: a[1].as_f64(), max_age_ms: a[2].as_f64() });
            object(vec![("removed", strings(r.removed)), ("unclassified", strings(r.unclassified)), ("failed", strings(r.failed))])
        }
        other => panic!("unknown op {other}"),
    }
}

const OPS: &str = r#"[
 {"fn":"storeFile","args":["doc-seen-","s1"]}, {"fn":"storeFile","args":["turn-count-","a/b:c*?"]}, {"fn":"storeFile","args":["x-",42]},
 {"fn":"loadState","args":["doc-seen-","s1"]},
 {"fn":"saveState","args":["doc-seen-","s1",{"seen":{"a.md":3},"list":[1,"two",null]}]},
 {"fn":"loadState","args":["doc-seen-","s1"]},
 {"fn":"saveState","args":["doc-seen-","s2",{"k":"\u00e9\u4e2d"}]},
 {"fn":"saveState","args":["remainder-","s1",[]]},
 {"fn":"loadState","args":["remainder-","s1"]},
 {"fn":"loadState","args":["broken-","x"]},
 {"fn":"bumpDisk","args":["turn-count-","s1"]}, {"fn":"bumpDisk","args":["turn-count-","s1"]}, {"fn":"bumpDisk","args":["turn-count-","s3"]},
 {"fn":"docLockDir","args":["s1"]}, {"fn":"turnLockDir","args":["../evil"]},
 {"fn":"lockDirForKey","args":["doc-seen-s1"]}, {"fn":"lockDirForKey","args":["turn-count-s1"]}, {"fn":"lockDirForKey","args":["wrap-up-z"]},
 {"fn":"lockDirForKey","args":["plan-p"]}, {"fn":"lockDirForKey","args":["unknown-k"]}, {"fn":"lockDirForKey","args":[""]},
 {"fn":"resolve","args":[null]}, {"fn":"resolve","args":["disk"]}, {"fn":"resolve","args":["client"]}, {"fn":"resolve","args":["none"]}, {"fn":"resolve","args":["daemon"]}, {"fn":"resolve","args":["mongo"]},
 {"fn":"memNew","args":["m","<STATE>/snap/daemon-state.json",true]},
 {"fn":"memLoad","args":["m","plan-","inv1"]},
 {"fn":"memSave","args":["m","plan-","inv1",{"chunks":[1,2]}]},
 {"fn":"memSave","args":["m","doc-seen-","s9",{"through":true}]},
 {"fn":"memLoad","args":["m","plan-","inv1"]}, {"fn":"memLoad","args":["m","doc-seen-","s9"]},
 {"fn":"memSave","args":["m","plan-",7,{"n":7}]},
 {"fn":"bumpMem","args":["m","turn-count-","s9"]},
 {"fn":"memSize","args":["m"]}, {"fn":"memScopes","args":["m"]},
 {"fn":"memFlush","args":["m"]}, {"fn":"memFlush","args":["m"]},
 {"fn":"memNew","args":["m2","<STATE>/snap/daemon-state.json",true]},
 {"fn":"memRestore","args":["m2"]}, {"fn":"memScopes","args":["m2"]},
 {"fn":"memPurge","args":["m2","plan-"]}, {"fn":"memPurge","args":["m2","doc-seen-"]}, {"fn":"memPurge","args":["m2",""]},
 {"fn":"memSize","args":["m2"]}, {"fn":"memFlush","args":["m2"]},
 {"fn":"memNew","args":["bare",null,false]}, {"fn":"memSave","args":["bare","doc-seen-","q",{"ram":1}]}, {"fn":"memLoad","args":["bare","doc-seen-","q"]}, {"fn":"memFlush","args":["bare"]},
 {"fn":"memNew","args":["absent","<STATE>/none/daemon-state.json",false]}, {"fn":"memRestore","args":["absent"]},
 {"fn":"purgeByPrefix","args":["",null]}, {"fn":"purgeByPrefix","args":["turn-count-",null]}, {"fn":"purgeByPrefix","args":["doc-seen-",["doc-seen-ghost.json","doc-seen-s2.json","other.json"]]},
 {"fn":"loadState","args":["doc-seen-","s2"]}
]"#;

/// The position of the first op named `name` in `OPS`.
fn ops_index(name: &str) -> usize {
    parse(&JsStr::from(OPS)).unwrap().as_array().unwrap().iter().position(|o| o.field("fn") == &JsValue::from(name)).unwrap()
}

fn sweep_ops() -> JsValue {
    parse(&JsStr::from(r#"[{"fn":"sweep","args":["<STATE>",1000000000000,300000]},{"fn":"sweep","args":["<STATE>/missing",1000000000000,300000]},{"fn":"sweep","args":["<STATE>",1000000000000,-1]}]"#)).unwrap()
}

/// Files whose age decides the sweep: old and fresh plans and temporaries, durables, a stranger.
fn seed_sweep(dir: &Path) {
    std::fs::create_dir_all(dir.join(".lock-doc-x")).unwrap();
    let now = SystemTime::UNIX_EPOCH + Duration::from_millis(1_000_000_000_000);
    for (name, age_s) in [("plan-old.json", 3600), ("plan-new.json", 10), ("doc-seen-a.json", 9_999_999), ("turn-count-b.json", 5), ("doc-seen-a.json.123.x.tmp", 3600), ("doc-seen-a.json.124.y.tmp", 1), ("stranger.txt", 9_999_999), ("daemon-state.json", 3600)] {
        let p = dir.join(name);
        std::fs::write(&p, "{}").unwrap();
        std::fs::File::options().write(true).open(&p).unwrap().set_modified(now - Duration::from_secs(age_s)).unwrap();
    }
}

fn scenario(j: &mut Judge, root: &Path, name: &str, ops: &JsValue, seed: bool) -> (BTreeMap<String, String>, Vec<JsValue>) {
    let base = root.join(name);
    let state = |side: &str| base.join(side).to_string_lossy().into_owned();
    if seed {
        seed_sweep(&base.join("node"));
        seed_sweep(&base.join("rust"));
    }
    let config = base.join("absent-config.json").to_string_lossy().into_owned();
    let env = |side: &str| object(vec![("CTXROUTE_CONFIG_PATH", JsValue::from(config.as_str())), ("CTXROUTE_STATE_DIR", JsValue::from(state(side).as_str()))]);
    let pid = j.oracle.call("store.io", &[env("node"), parse(&JsStr::from(r#"[{"fn":"pid"}]"#)).unwrap()]).unwrap().as_array().unwrap()[0].as_f64().unwrap() as u32;
    let rust_state = state("rust");
    let vars: BTreeMap<&str, String> = [("CTXROUTE_CONFIG_PATH", config.clone()), ("CTXROUTE_STATE_DIR", rust_state.clone())].into();
    let env_fn = |k: &str| vars.get(k).cloned();
    let cwd = JsStr::from(std::env::current_dir().unwrap().to_string_lossy().as_ref());
    let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: JsStr::from(base.to_string_lossy().as_ref()), root: JsStr::from(base.to_string_lossy().as_ref()), cwd, platform: node_platform().into(), read: &read, is_dir: &is_dir };
    let w = Writer::new(&h, pid);
    let disk = DiskStore { host: &h, writer: &w };
    let mut mems = HashMap::new();
    let mine: Vec<JsValue> = ops.as_array().unwrap().iter().map(|op| run(&disk, &w, &rust_state, &mut mems, op)).collect();
    drop(mems);
    let swap = |v: JsValue| match v.as_str() {
        Some(p) => JsValue::from(p.to_utf8_lossy().replace(&rust_state, &state("node")).as_str()),
        None => v,
    };
    let mine = JsValue::Array(mine.into_iter().map(swap).collect());
    let answers = mine.as_array().unwrap().to_vec();
    j.check("store.io", name, vec![env("node"), ops.clone()], Ok(mine));
    let (nd, rd) = (snapshot(&base.join("node")), snapshot(&base.join("rust")));
    assert_eq!(rd, nd, "{name}: the Rust state directory differs from Node's");
    (nd, answers)
}

#[test]
fn state_stores_equal_node() {
    let root = std::env::temp_dir().join(format!("ctxroute-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let _tree = Tree(root.clone());
    let mut j = Judge::spawn();
    let (files, answers) = scenario(&mut j, &root, "stores", &parse(&JsStr::from(OPS)).unwrap(), false);
    // Anti-vacuity: what survives is exactly what no purge reached; the memory purge of a durable
    // prefix removed its disk files too (write-through), and the disk purge its own.
    assert_eq!(files.keys().cloned().collect::<Vec<_>>(), vec!["remainder-s1.json".to_string(), "snap".to_string()], "{files:?}");
    let snap = std::fs::read_to_string(root.join("stores").join("node").join("snap").join("daemon-state.json")).unwrap();
    // The second store restored the first one's snapshot (two ephemeral keys), then purged them
    // and flushed an empty snapshot.
    let restored = ops_index("memRestore");
    assert_eq!(answers[restored], JsValue::Number(2.0), "the snapshot was not restored");
    assert_eq!(snap, "[]", "the flush after the purge did not rewrite the snapshot");
    let (swept, _) = scenario(&mut j, &root, "sweep", &sweep_ops(), true);
    // A directory whose NAME a plan would target is never touched: only files are swept.
    for side in ["node", "rust"] {
        let d = root.join("sweep-dirs").join(side);
        std::fs::create_dir_all(d.join("plan-dir.json")).unwrap();
        std::fs::write(d.join("plan-x.json"), "{}").unwrap();
    }
    let future = parse(&JsStr::from(r#"[{"fn":"sweep","args":["<STATE>",4000000000000,300000]}]"#)).unwrap();
    let (dirs, _) = scenario(&mut j, &root, "sweep-dirs", &future, false);
    assert_eq!(dirs.keys().cloned().collect::<Vec<_>>(), vec!["plan-dir.json".to_string()], "{dirs:?}");
    assert!(!swept.contains_key("plan-old.json") && swept.contains_key("plan-new.json") && swept.contains_key("stranger.txt") && swept.contains_key("doc-seen-a.json"), "{swept:?}");
}

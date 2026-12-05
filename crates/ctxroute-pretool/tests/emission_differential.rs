//! The emission layer against `src/emission-core.js` on the real disk store: segments that do
//! not fit wait in the agent's queue and leave first next time, carried segments join the
//! queue, the counter moves only when content leaves, an index outside the frames names no
//! frame, and malformed stored states read as an empty queue and a zero count.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ctxroute_budget::Segment;
use ctxroute_journal::Writer;
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsStr, JsValue, object, parse};
use ctxroute_oracle::testkit::Judge;
use ctxroute_paths::runtime::{Host, node_platform};
use ctxroute_pretool::emission::{REMAINDER_PREFIX, emission_count, emit, load_queue};
use ctxroute_store::disk::DiskStore;
use ctxroute_store::resolve::Resolved;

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

const OPS: &str = r#"[
 {"fn":"count","scopeId":"s1"}, {"fn":"queue","scopeId":"s1"},
 {"fn":"emit","fresh":[],"budgetMax":400,"nbFrames":2,"index":1,"scopeId":"s1","carried":[]},
 {"fn":"count","scopeId":"s1"},
 {"fn":"emit","fresh":[{"id":"a","text":"alpha body that is long enough to fill a little of the frame budget, alpha alpha alpha","label":"docs/a.md"},
   {"id":"b","text":"beta body that is long enough to fill a little of the frame budget, beta beta beta beta","label":"docs/b.md"},
   {"id":"c","text":"gamma body that will most likely not fit in two small frames, gamma gamma gamma gamma gamma gamma","label":"docs/c.md"}],
  "budgetMax":400,"nbFrames":2,"index":1,"scopeId":"s1","carried":[]},
 {"fn":"queue","scopeId":"s1"}, {"fn":"count","scopeId":"s1"},
 {"fn":"emit","fresh":[{"id":"d","text":"delta body","label":"docs/d.md"}],"budgetMax":400,"nbFrames":2,"index":2,"scopeId":"s1",
  "carried":[{"id":"k","text":"carried body from another invocation","label":"docs/k.md"}]},
 {"fn":"queue","scopeId":"s1"}, {"fn":"count","scopeId":"s1"},
 {"fn":"emit","fresh":[{"id":"e","text":"epsilon","label":"docs/e.md"}],"budgetMax":4000,"nbFrames":3,"index":0,"scopeId":"s2","carried":[]},
 {"fn":"emit","fresh":[{"id":"f","text":"phi","label":"docs/f.md"}],"budgetMax":4000,"nbFrames":3,"index":7,"scopeId":"s2","carried":[]},
 {"fn":"emit","fresh":[{"id":"g","text":"gamma","label":"docs/g.md"}],"budgetMax":4000,"nbFrames":3,"index":1.5,"scopeId":"s2","carried":[]},
 {"fn":"count","scopeId":"s2"},
 {"fn":"save","scopeId":"s3","value":{"segments":"not an array","emissions":"3"}}, {"fn":"queue","scopeId":"s3"}, {"fn":"count","scopeId":"s3"},
 {"fn":"save","scopeId":"s3","value":{"segments":[],"emissions":2.5}}, {"fn":"count","scopeId":"s3"},
 {"fn":"save","scopeId":"s3","value":{"emissions":-4}}, {"fn":"count","scopeId":"s3"},
 {"fn":"save","scopeId":"s3","value":{"emissions":7}}, {"fn":"count","scopeId":"s3"},
 {"fn":"emit","fresh":[{"id":"h","text":"eta","label":"docs/h.md"}],"budgetMax":4000,"nbFrames":1,"index":1,"scopeId":"s3","carried":[]},
 {"fn":"count","scopeId":"s3"}
]"#;

fn segs(v: &JsValue) -> Vec<Segment> {
    v.items().iter().map(Segment::from_value).collect()
}

fn values(list: &[Segment]) -> JsValue {
    JsValue::Array(list.iter().map(Segment::to_value).collect())
}

#[test]
fn emission_equals_node() {
    let base = std::env::temp_dir().join(format!("ctxroute-emission-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _tree = Tree(base.clone());
    let ops = parse(&JsStr::from(OPS)).unwrap();
    let mut j = Judge::spawn();
    let mut answers = Vec::new();
    for side in ["node", "rust"] {
        let state = base.join(side);
        std::fs::create_dir_all(&state).unwrap();
        let env: BTreeMap<&str, String> = BTreeMap::from([
            ("CTXROUTE_STATE_DIR", state.to_string_lossy().into_owned()),
            ("CTXROUTE_CONFIG_PATH", base.join("absent.json").to_string_lossy().into_owned()),
            (if cfg!(windows) { "USERPROFILE" } else { "HOME" }, base.to_string_lossy().into_owned()),
        ]);
        answers.push(env);
    }
    let env = &answers[1];
    let env_fn = |n: &str| env.get(n).cloned();
    let root = JsStr::from(base.to_string_lossy().as_ref());
    let h = Host { env: &env_fn, argv: vec![JsValue::from("node")], home: root.clone(), root: root.clone(), cwd: root, platform: node_platform().into(), read: &read, is_dir: &is_dir };
    let writer = Writer::new(&h, std::process::id());
    let disk = DiskStore { host: &h, writer: &writer };
    let st = Resolved::Disk(&disk);
    let mut grew = false;
    let mine: Vec<JsValue> = ops
        .as_array()
        .unwrap()
        .iter()
        .map(|op| {
            let f = |k: &str| prop(op, &k.into());
            let num = |k: &str| f(k).as_f64().unwrap_or(f64::NAN);
            let scope = f("scopeId");
            match f("fn").as_str().map(JsStr::to_utf8_lossy).as_deref() {
                Some("emit") => {
                    let e = emit(&segs(&f("fresh")), num("budgetMax"), num("nbFrames"), num("index"), &scope, &st, &segs(&f("carried")));
                    grew |= e.frames.last().is_some_and(|p| !p.deferred.is_empty());
                    let frames = JsValue::Array(e.frames.iter().map(|p| p.to_value()).collect());
                    object(vec![("segments", values(&e.segments)), ("frames", frames), ("plan", e.plan.map_or(JsValue::Undefined, |p| p.to_value()))])
                }
                Some("queue") => values(&load_queue(&scope, &st)),
                Some("count") => JsValue::Number(emission_count(&scope, &st)),
                Some("save") => {
                    st.save_state(REMAINDER_PREFIX, &scope, &f("value"));
                    JsValue::Null
                }
                other => panic!("unknown op {other:?}"),
            }
        })
        .collect();
    assert!(grew, "no emission ever deferred a segment: the queue was never exercised");
    let env_value = object(answers[0].iter().map(|(k, v)| (*k, JsValue::from(v.as_str()))).collect());
    j.check("emission.io", "emission", vec![env_value, ops], Ok(JsValue::Array(mine)));
}

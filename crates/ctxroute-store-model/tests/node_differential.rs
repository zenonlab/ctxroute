//! The store model equals Node's `memory-store-pure.js` and `state-eviction-pure.js`: random but
//! seeded operation sequences replayed on both sides step by step (result AND the state left,
//! both maps in LRU order, the ephemeral byte count), the pure helpers, and the eviction plan over
//! a generated grid of file sets x options.

use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::{Oracle, same};
use ctxroute_store_model as m;
use ctxroute_jsvalue::{object, quote};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn n(x: f64) -> JsValue {
    JsValue::Number(x)
}

/// A seeded generator (xorshift64): the same sequences on every run.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

const KEYS: [&str; 8] = ["doc-seen-a", "doc-seen-b", "cost-x", "turn-count-a", "plan-1", "plan-2", "plan-3", "plan-\u{e9}"];
const PREFIXES: [&str; 5] = ["plan-", "doc-", "cost-x", "zzz", ""];

fn value(r: &mut Rng) -> JsValue {
    let pad = "x".repeat(r.below(40));
    object(vec![("n", n(r.below(9) as f64)), ("pad", s(&pad)), ("u", s(["", "\u{e9}", "\u{1f600}"][r.below(3)]))])
}

fn raw_list(r: &mut Rng) -> JsValue {
    let pair = |k: JsValue, v: JsValue| JsValue::Array(vec![k, v]);
    let mut items = vec![pair(s(KEYS[r.below(KEYS.len())]), value(r)), pair(s(KEYS[r.below(KEYS.len())]), value(r))];
    items.push([pair(n(1.0), value(r)), pair(s("plan-9"), JsValue::Array(vec![])), pair(s("plan-9"), JsValue::Null), JsValue::Array(vec![s("x")]), s("bare")][r.below(5)].clone());
    JsValue::Array(items)
}

/// One operation, as `[name, ...args]`.
fn op(r: &mut Rng) -> Vec<JsValue> {
    match r.below(10) {
        0..=3 => vec![s("set"), s(KEYS[r.below(KEYS.len())]), value(r)],
        4 => vec![s("touch"), s(KEYS[r.below(KEYS.len())])],
        5 => vec![s("evict"), n(1.0 + r.below(4) as f64), n(1.0 + r.below(3) as f64), n(20.0 + 40.0 * r.below(5) as f64)],
        6 => vec![s("purge"), s(PREFIXES[r.below(PREFIXES.len())])],
        7 => vec![s("adopt"), raw_list(r), n(2.0 + r.below(3) as f64), n(1.0 + r.below(3) as f64)],
        8 => vec![s("keys")],
        _ => vec![[s("size"), s("entries")][r.below(2)].clone()],
    }
}

fn pairs<'a>(it: impl Iterator<Item = (&'a JsStr, &'a JsValue)>) -> JsValue {
    JsValue::Array(it.map(|(k, v)| JsValue::Array(vec![JsValue::String(k.clone()), v.clone()])).collect())
}

fn strs(list: Vec<JsStr>) -> JsValue {
    JsValue::Array(list.into_iter().map(JsValue::String).collect())
}

fn apply(st: &mut m::State, op: &[JsValue]) -> JsValue {
    let text = |i: usize| match &op[i] {
        JsValue::String(t) => t.clone(),
        other => panic!("not a string: {other:?}"),
    };
    let num = |i: usize| op[i].as_f64().expect("a number");
    let name = match &op[0] {
        JsValue::String(t) => t.to_utf8_lossy(),
        other => panic!("not an op name: {other:?}"),
    };
    match name.as_str() {
        "set" => {
            st.set(text(1), op[2].clone());
            JsValue::Undefined
        }
        "touch" => st.touch(&text(1)).unwrap_or(JsValue::Undefined),
        "evict" => n(st.evict(num(1) as usize, Some(num(2) as usize), Some(num(3))) as f64),
        "purge" => n(st.purge(&text(1)) as f64),
        "adopt" => n(st.adopt(&op[1], num(2) as usize, Some(num(3) as usize)) as f64),
        "keys" => strs(st.keys()),
        "size" => n(st.size() as f64),
        "entries" => JsValue::Array(st.entries().into_iter().map(|(k, v)| JsValue::Array(vec![JsValue::String(k), v])).collect()),
        other => panic!("unknown op {other}"),
    }
}

#[test]
fn replayed_operations_equal_node_step_by_step() {
    let mut o = Oracle::spawn().expect("oracle");
    let (mut steps, mut evicted, mut over_bytes) = (0, 0, 0);
    for seed in 1..=60u64 {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let ops: Vec<Vec<JsValue>> = (0..60).map(|_| op(&mut r)).collect();
        let node = o.call("store.replay", &[JsValue::Array(ops.iter().cloned().map(JsValue::Array).collect())]).expect("call");
        let mut st = m::State::default();
        for (i, (op, want)) in ops.iter().zip(node.as_array().expect("steps")).enumerate() {
            let before = st.size();
            let result = apply(&mut st, op);
            let got = object(vec![("result", result.clone()), ("durable", pairs(st.durable.iter())), ("ephemeral", pairs(st.ephemeral.iter())), ("bytes", n(st.ephemeral_bytes))]);
            assert!(same(&got, want), "seed {seed} step {i} {}:\n  rust={}\n  node={}", quote(&JsValue::Array(op.clone())), quote(&got), quote(want));
            steps += 1;
            if op[0] == s("evict") && result != n(0.0) {
                evicted += 1;
                over_bytes += usize::from(st.ephemeral.len() < before);
            }
        }
    }
    // ANTI-VACUITY: the sequences must evict, and by bytes as well as by count.
    assert!(steps == 3600 && evicted > 50 && over_bytes > 20, "suspicious replay: {steps} steps, {evicted} evictions, {over_bytes} ephemeral");
}

#[test]
fn helpers_and_constants_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let c = o.call("store.constants", &[]).expect("call");
    let mine = object(vec![
        ("MAX_SCOPES", n(m::MAX_SCOPES as f64)),
        ("MAX_EPHEMERAL", n(m::MAX_EPHEMERAL as f64)),
        ("MAX_EPHEMERAL_BYTES", n(m::MAX_EPHEMERAL_BYTES)),
        ("EPHEMERAL_PREFIX", s(m::EPHEMERAL_PREFIX)),
        ("PERSIST_EVERY", n(f64::from(m::PERSIST_EVERY))),
        ("DEADLINE_MULTIPLE", n(m::eviction::DEADLINE_MULTIPLE)),
        ("MAX_DURABLE", n(m::eviction::MAX_DURABLE as f64)),
        ("durablePrefixes", JsValue::Array(m::durable_prefixes().into_iter().map(s).collect())),
    ]);
    assert!(same(&mine, &c), "constants: rust={} node={}", quote(&mine), quote(&c));
    let stores = JsValue::Array(m::STATE_STORES.iter().map(|x| object(vec![("prefix", s(x.prefix)), ("lock", s(x.lock.name())), ("durable", JsValue::Bool(x.durable))])).collect());
    assert!(same(&stores, &o.call("store.fn", &[s("stateStores")]).expect("call")), "stateStores");
    for k in KEYS.iter().chain(["", "plan", "PLAN-1"].iter()) {
        let key = JsStr::from(*k);
        for (name, mine) in [("isEphemeral", m::is_ephemeral(&key)), ("isWriteThrough", m::is_write_through(&key))] {
            assert!(same(&JsValue::Bool(mine), &o.call("store.fn", &[s(name), s(k)]).expect("call")), "{name}({k:?})");
        }
        let joined = JsValue::String(m::key(&JsStr::from("doc-seen-"), &key));
        assert!(same(&joined, &o.call("store.fn", &[s("key"), s("doc-seen-"), s(k)]).expect("call")), "key({k:?})");
    }
    for (pending, every) in [(0, 64), (62, 64), (63, 64), (0, 1), (5, 3)] {
        let (p, persist) = m::persist_tick(pending, every);
        let mine = object(vec![("pending", n(f64::from(p))), ("persist", JsValue::Bool(persist))]);
        assert!(same(&mine, &o.call("store.fn", &[s("persistTick"), n(f64::from(pending)), n(f64::from(every))]).expect("call")), "persistTick({pending},{every})");
        assert!(same(&JsValue::Bool(m::should_flush(pending)), &o.call("store.fn", &[s("shouldFlush"), n(f64::from(pending))]).expect("call")));
    }
    let mut r = Rng(7);
    for _ in 0..30 {
        let v = value(&mut r);
        assert!(same(&n(m::weight_of(&v)), &o.call("store.fn", &[s("weightOf"), v.clone()]).expect("call")), "weightOf {}", quote(&v));
    }
}

fn plan_value(p: &m::Plan) -> JsValue {
    let list = |l: &[String]| JsValue::Array(l.iter().map(|x| s(x)).collect());
    object(vec![("remove", list(&p.remove)), ("expired", list(&p.expired)), ("overflow", list(&p.overflow)), ("unclassified", list(&p.unclassified))])
}

fn class_name(c: Option<m::Class>) -> JsValue {
    match c {
        Some(m::Class::Scratch) => s("scratch"),
        Some(m::Class::Durable) => s("durable"),
        Some(m::Class::Ephemeral) => s("ephemeral"),
        None => JsValue::Null,
    }
}

#[test]
fn eviction_plan_equals_node_on_the_grid() {
    let names = ["doc-seen-a.json", "doc-seen-b.json", "cost-x.json", "plan-1.json", "plan-2.json", "plan-3.json", "x.tmp", "doc-seen-c.tmp", "foreign.json", "notes.txt", "plan-4.json", "turn-count-a.json", "B.json", "plan-0.json"];
    let mut r = Rng(42);
    let mut calls = Vec::new();
    let mut mine = Vec::new();
    for _ in 0..400 {
        let mut entries: Vec<m::Entry> = Vec::new();
        for x in names {
            if r.below(3) > 0 {
                entries.push(m::Entry { name: x.into(), mtime_ms: (r.below(5) * 100) as f64 });
            }
        }
        let now = [None, Some(500.0), Some(250.0)][r.below(3)];
        let max_age_ms = [0.0, -1.0, 100.0, 300.0, f64::NAN][r.below(5)];
        let max_ephemeral = [None, Some(0), Some(1), Some(2)][r.below(4)];
        let max_durable = [None, Some(0), Some(1), Some(3)][r.below(4)];
        let opts = m::Options { now, max_age_ms, max_ephemeral, max_durable };
        let mut o = JsObject::new();
        if let Some(t) = now {
            o.insert("now".into(), n(t));
        }
        o.insert("maxAgeMs".into(), n(max_age_ms));
        if let Some(x) = max_ephemeral {
            o.insert("maxEphemeral".into(), n(x as f64));
        }
        if let Some(x) = max_durable {
            o.insert("maxDurable".into(), n(x as f64));
        }
        let wire = JsValue::Array(entries.iter().map(|e| object(vec![("name", s(&e.name)), ("mtimeMs", n(e.mtime_ms))])).collect());
        calls.push(JsValue::Array(vec![s("planEviction"), wire, JsValue::Object(o)]));
        mine.push(match m::plan_eviction(&entries, opts) {
            Ok(p) => object(vec![("ok", plan_value(&p))]),
            Err(e) => object(vec![("error", s(&e))]),
        });
    }
    for name in names.iter().chain(["", ".json", "plan-", "plan-.tmp"].iter()) {
        calls.push(JsValue::Array(vec![s("classify"), s(name)]));
        mine.push(object(vec![("ok", class_name(m::classify(name)))]));
    }
    calls.push(JsValue::Array(vec![s("ageBound"), n(4500.0)]));
    mine.push(object(vec![("ok", n(m::age_bound(4500.0)))]));
    let mut o = Oracle::spawn().expect("oracle");
    let node = o.call("eviction.batch", &[JsValue::Array(calls.clone())]).expect("call");
    let (mut removed, mut refused) = (0, 0);
    for ((c, want), got) in calls.iter().zip(node.as_array().expect("list")).zip(&mine) {
        assert!(same(got, want), "{}: rust={} node={}", quote(c), quote(got), quote(want));
        refused += usize::from(got.get("error").is_some());
        removed += usize::from(got.get("ok").and_then(|p| p.get("remove")).and_then(JsValue::as_array).is_some_and(|l| !l.is_empty()));
    }
    assert!(refused > 50 && removed > 100, "suspicious eviction grid: {refused} refusals, {removed} plans removing files");
}

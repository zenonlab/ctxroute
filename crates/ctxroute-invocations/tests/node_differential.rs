//! The per-invocation tables equal Node's modules: seeded operation sequences replayed on both
//! sides step by step (the result AND the table's entries in LRU order), with ids, indices and
//! ceilings drawn from valid and invalid values alike; then the split key's canonical text, the
//! notice messages, `unserved` and the snapshot (encode, decode, adopt).

use ctxroute_invocations as inv;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::{Oracle, same};
use ctxroute_jsvalue::{object, quote};
use ctxroute_oracle::testkit::case;

const U: JsValue = JsValue::Undefined;

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn n(x: f64) -> JsValue {
    JsValue::Number(x)
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn pick(&mut self, list: &[&str]) -> JsValue {
        case(list[self.below(list.len())])
    }
}

const IDS: [&str; 7] = ["\"a\"", "\"b\"", "\"c\"", "\"d\"", "\"\"", "5", "null"];
const INTS: [&str; 9] = ["1", "2", "3", "4", "0", "-1", "1.5", "\"2\"", "~"];
const CAPS: [&str; 7] = ["1", "2", "3", "0", "-1", "2.5", "~"];

fn pair(k: &JsStr, x: JsValue) -> JsValue {
    JsValue::Array(vec![JsValue::String(k.clone()), x])
}

fn text(x: &JsValue) -> JsStr {
    match x {
        JsValue::String(t) => t.clone(),
        _ => JsStr::from("\u{0}not-a-key"),
    }
}

/// One step on the Rust side: `(result, entries)`, shaped as the oracle's step.
fn step(t: &mut Tables, table: &str, op: &[JsValue]) -> JsValue {
    let a = |i: usize| op.get(i).cloned().unwrap_or(U);
    let name = text(&op[0]).to_utf8_lossy();
    let result = match (table, name.as_str()) {
        ("sequencer", "nextIndex") => n(t.seq.next_index(&a(1), &a(2), &a(3), &a(4))),
        ("freshness", "alreadyVerified") => JsValue::Bool(t.fresh.already_verified(&a(1), &a(2))),
        ("notice", "observe") => match t.notice.observe(&a(1), &a(2), &a(3), &a(4)) {
            Some(inv::DeliveryNotice::Complete { nb_frames }) => object(vec![("kind", s("complete")), ("nbFrames", n(nb_frames))]),
            Some(inv::DeliveryNotice::Deferred { remaining }) => object(vec![("kind", s("deferred")), ("remaining", n(remaining))]),
            None => JsValue::Null,
        },
        ("collect", "lookup") => t.collect.lookup(&a(1)).unwrap_or(JsValue::Null),
        ("collect", "remember") => JsValue::Bool(t.collect.remember(&a(1), &a(2), &a(3), &a(4))),
        ("split", "lookup") => t.split.lookup(&a(1)).unwrap_or(JsValue::Null),
        ("split", "remember") => JsValue::Bool(t.split.remember(&a(1), &a(2), &a(3))),
        ("carryover", "observe") => {
            t.carry.observe(&a(1), &a(2), &a(3), &a(4), &a(5));
            JsValue::Null
        }
        ("carryover", "isHarvested") => JsValue::Bool(t.carry.is_harvested(&text(&a(1)))),
        ("carryover", "pendingFor") => JsValue::Array(
            t.carry.pending_for(&text(&a(1)), &text(&a(2))).into_iter().map(|(id, served)| object(vec![("invocationId", JsValue::String(id)), ("served", n(served))])).collect(),
        ),
        ("carryover", "markHarvested") => {
            t.carry.mark_harvested(&text(&a(1)));
            JsValue::Null
        }
        ("carryover", "takeOver") => {
            t.carry.take_over(&a(1), &a(2), &a(3));
            JsValue::Null
        }
        other => panic!("no Rust step for {other:?}"),
    };
    let entries: Vec<JsValue> = match table {
        "sequencer" => t.seq.served.iter().map(|(k, x)| pair(k, n(*x))).collect(),
        "freshness" => t.fresh.seen.iter().map(|(k, _)| pair(k, n(1.0))).collect(),
        "notice" => t.notice.pending.iter().map(|(k, p)| pair(k, inv::snapshot::pending_value(p))).collect(),
        "collect" => t.collect.entries.iter().map(|(k, (acc, w))| pair(k, object(vec![("acc", acc.clone()), ("weight", n(*w))]))).collect(),
        "split" => t.split.frames.iter().map(|(k, f)| pair(k, f.clone())).collect(),
        _ => t.carry.entries.iter().map(|(k, c)| pair(k, inv::snapshot::carried_value(c))).collect(),
    };
    object(vec![("result", result), ("entries", JsValue::Array(entries))])
}

#[derive(Default)]
struct Tables {
    seq: inv::Sequencer,
    fresh: inv::Freshness,
    notice: inv::Notices,
    collect: inv::CollectScope,
    split: inv::SplitScope,
    carry: inv::Carryover,
}

fn acc(r: &mut Rng) -> JsValue {
    let bodies = ["{\"x\":\"aaaa\",\"y\":\"bb\"}", "{\"x\":\"aaaaaaaaaaaa\"}", "[\"abc\",4]", "null", "{\"x\":5}", "{}", "{\"x\":\"\u{e9}\u{1f600}\"}"];
    let mut o = JsObject::new();
    if r.below(5) > 0 {
        o.insert("bodies".into(), case(bodies[r.below(bodies.len())]));
    }
    o.insert("n".into(), n(r.below(9) as f64));
    [JsValue::Object(o), JsValue::Null, s("str")][if r.below(8) == 0 { 1 + r.below(2) } else { 0 }].clone()
}

/// One random operation of a table, as `[fn, ...args]`.
fn op(r: &mut Rng, table: &str) -> Vec<JsValue> {
    match table {
        "sequencer" => vec![s("nextIndex"), r.pick(&IDS), r.pick(&INTS), r.pick(&INTS), r.pick(&CAPS)],
        "freshness" => vec![s("alreadyVerified"), r.pick(&IDS), r.pick(&CAPS)],
        "notice" => vec![s("observe"), r.pick(&IDS), r.pick(&["1", "2", "3", "4", "0", "1.5", "~"]), r.pick(&["2", "3", "4", "5", "1", "\"3\""]), r.pick(&CAPS)],
        "collect" if r.below(3) == 0 => vec![s("lookup"), r.pick(&IDS)],
        "collect" => vec![s("remember"), r.pick(&IDS), acc(r), r.pick(&CAPS), r.pick(&["8", "20", "0", "~", "3"])],
        "split" if r.below(3) == 0 => vec![s("lookup"), r.pick(&IDS)],
        "split" => vec![s("remember"), r.pick(&IDS), r.pick(&["[{\"segments\":[1]}]", "[]", "{}", "null"]), r.pick(&CAPS)],
        _ => match r.below(6) {
            0 | 1 => vec![s("observe"), r.pick(&["\"s1\"", "\"s2\"", "\"\""]), r.pick(&IDS), r.pick(&INTS), r.pick(&INTS), r.pick(&CAPS)],
            2 => vec![s("pendingFor"), r.pick(&["\"s1\"", "\"s2\""]), r.pick(&IDS)],
            3 => vec![s("markHarvested"), r.pick(&IDS)],
            4 => vec![s("takeOver"), r.pick(&["\"s1\"", "\"s2\"", "\"\""]), r.pick(&IDS), r.pick(&CAPS)],
            _ => vec![s("isHarvested"), r.pick(&IDS)],
        },
    }
}

#[test]
fn replayed_tables_equal_node_step_by_step() {
    let mut o = Oracle::spawn().expect("oracle");
    for table in ["sequencer", "freshness", "notice", "collect", "split", "carryover"] {
        let (mut steps, mut eventful) = (0, 0);
        for seed in 1..=40u64 {
            let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ table.len() as u64);
            let ops: Vec<Vec<JsValue>> = (0..50).map(|_| op(&mut r, table)).collect();
            let wire = JsValue::Array(ops.iter().cloned().map(JsValue::Array).collect());
            let node = o.call("invocations.replay", &[s(table), wire]).expect("call");
            let mut t = Tables::default();
            for (i, (op, want)) in ops.iter().zip(node.as_array().expect("steps")).enumerate() {
                let got = step(&mut t, table, op);
                assert!(same(&got, want), "{table} seed {seed} step {i} {}:\n  rust={}\n  node={}", quote(&JsValue::Array(op.clone())), quote(&got), quote(want));
                steps += 1;
                let result = got.get("result").cloned().unwrap_or(U);
                eventful += usize::from(!matches!(result, JsValue::Null | JsValue::Bool(false)) && result != n(1.0));
            }
        }
        // ANTI-VACUITY: each table must do something beyond its guards.
        assert!(steps == 2000 && eventful > 100, "suspicious {table} replay: {eventful} eventful of {steps}");
    }
}

#[test]
fn split_key_notice_messages_and_unserved_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let segs = [
        "[{\"id\":\"a\",\"text\":\"hello\"},{\"id\":\"b\",\"text\":\"w\u{e9}\u{1f600}\"}]",
        "[{\"text\":\"no id\"}]",
        "[{\"id\":5,\"text\":\"num id\"}]",
        "[{\"id\":\"a\"}]",
        "[null]",
        "[\"str\"]",
        "[]",
        "{}",
        "[{\"id\":\"ab\",\"text\":\"c\"}]",
        "[{\"id\":\"a\",\"text\":\"bc\"}]",
    ];
    let mut keys = std::collections::HashSet::new();
    for seg in segs {
        for (budget, frames) in [("8000", "32"), ("8000.5", "32"), ("8000", "~"), ("0", "1")] {
            let (sv, bv, fv) = (case(seg), case(budget), case(frames));
            let mine = s(&inv::signature(&sv, &bv, &fv));
            let node = o.call("invocations.splitSignature", &[sv, bv, fv]).expect("call");
            assert!(same(&mine, &node), "signature({seg}, {budget}, {frames}): rust={} node={}", quote(&mine), quote(&node));
            keys.insert(quote(&mine));
        }
    }
    assert!(keys.len() >= 8, "suspicious split domain: {} distinct keys", keys.len());
    let notices = [None, Some(inv::DeliveryNotice::Complete { nb_frames: 32.0 }), Some(inv::DeliveryNotice::Deferred { remaining: 3.0 })];
    let wire = [JsValue::Null, case("{\"kind\":\"complete\",\"nbFrames\":32}"), case("{\"kind\":\"deferred\",\"remaining\":3}")];
    for (notice, w) in notices.iter().zip(wire) {
        let mine = s(&inv::message_for(notice.as_ref()));
        assert!(same(&mine, &o.call("invocations.fn", &[s("messageFor"), w]).expect("call")), "messageFor {notice:?}");
    }
    let frames = case("[{\"segments\":[1,2]},null,{\"segments\":[3]},{\"x\":1},{\"segments\":\"no\"},{\"segments\":[4,5]}]");
    for served in ["0", "1", "2", "5", "6", "9", "-1", "1.5", "~"] {
        let mine = JsValue::Array(inv::unserved(&frames, &case(served)));
        let node = o.call("invocations.fn", &[s("unserved"), frames.clone(), case(served)]).expect("call");
        assert!(same(&mine, &node), "unserved({served}): rust={} node={}", quote(&mine), quote(&node));
    }
}

fn lists(t: &inv::Tables) -> JsValue {
    let e = inv::encode(t);
    object(vec![("sequencer", e.get("sequencer").cloned().unwrap_or(U)), ("notice", e.get("notice").cloned().unwrap_or(U)), ("carryover", e.get("carryover").cloned().unwrap_or(U))])
}

#[test]
fn snapshot_equals_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let good = "{\"v\":1,\"sequencer\":[[\"i1\",2],[\"i2\",1]],\"notice\":[[\"i1\",{\"nbFrames\":4,\"served\":2}]],\"carryover\":[[\"i1\",{\"scopeId\":\"s\",\"served\":2,\"nbFrames\":4,\"harvested\":false}]]}";
    let raws = [
        good,
        "{\"v\":2,\"sequencer\":[],\"notice\":[],\"carryover\":[]}",
        "{\"v\":2,\"sequencer\":[[\"i1\",2]],\"notice\":[],\"carryover\":[]}",
        "{\"v\":\"1\",\"sequencer\":[[\"i1\",2]],\"notice\":[],\"carryover\":[]}",
        "{\"v\":1,\"sequencer\":[],\"notice\":[]}",
        "{\"v\":1,\"sequencer\":[[\"i\",\"x\"]],\"notice\":[],\"carryover\":[]}",
        "{\"v\":1,\"sequencer\":[[5,1]],\"notice\":[],\"carryover\":[]}",
        "{\"v\":1,\"sequencer\":[[\"i\"]],\"notice\":[],\"carryover\":[]}",
        "{\"v\":1,\"sequencer\":[[\"i\",1],[\"i\",2]],\"notice\":[],\"carryover\":[]}",
        "null",
        "[]",
        "\"x\"",
    ];
    let mut restored = 0;
    for raw in raws {
        let rv = case(raw);
        let mine = lists(&inv::decode(&rv));
        let node = o.call("invocations.snapshot", &[s("decode"), rv.clone()]).expect("call");
        assert!(same(&mine, &node), "decode({raw}): rust={} node={}", quote(&mine), quote(&node));
        restored += usize::from(quote(&mine).contains("i1") || quote(&mine).contains("\"i\""));
        let mut live = inv::decode(&case("{\"v\":1,\"sequencer\":[[\"i2\",7],[\"z\",1]],\"notice\":[],\"carryover\":[]}"));
        let live_wire = lists(&live);
        let count = inv::adopt(&mut live, inv::decode(&rv));
        let mine = object(vec![("n", n(count as f64)), ("live", lists(&live))]);
        let node = o.call("invocations.snapshot", &[s("adopt"), live_wire, rv]).expect("call");
        assert!(same(&mine, &node), "adopt({raw}): rust={} node={}", quote(&mine), quote(&node));
    }
    assert!(restored >= 2, "suspicious snapshot domain: {restored} restored");
    let t = inv::decode(&case(good));
    let encoded = inv::encode(&t);
    let node = o.call("invocations.snapshot", &[s("encode"), lists(&t)]).expect("call");
    assert!(same(&encoded, &node), "encode: rust={} node={}", quote(&encoded), quote(&node));
}

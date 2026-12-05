//! `ctxroute-budget` equals Node's `budget.js` text for text: single blocks, N frames, chunking
//! (line cuts, monster lines, header-less chunks), deferred notices, ids and queue order, over a
//! generated grid of segment sets x budgets x frame counts.

use ctxroute_budget as b;
use ctxroute_budget::{Plan, Segment};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::{Oracle, assert_same};

fn s(t: &str) -> JsStr {
    JsStr::from(t)
}

fn seg(id: &str, text: &str, label: JsValue) -> Segment {
    Segment::new(s(id), s(text), label)
}

fn seg_value(x: &Segment) -> JsValue {
    let back = Segment::from_value(&x.to_value());
    assert_eq!(&back, x, "to_value / from_value round trip");
    x.to_value()
}

fn segs(list: &[Segment]) -> JsValue {
    JsValue::Array(list.iter().map(seg_value).collect())
}

fn plan_value(p: &Plan) -> JsValue {
    // Every segment the plan carries must survive the round trip; the shape is Plan's own.
    p.deferred.iter().chain(&p.segments).for_each(|x| {
        seg_value(x);
    });
    p.to_value()
}

fn call(o: &mut Oracle, name: &str, args: &[JsValue]) -> JsValue {
    let mut full = vec![JsValue::from(name)];
    full.extend_from_slice(args);
    o.call("budget.fn", &full).unwrap_or_else(|e| panic!("node refused {name}: {e}"))
}

fn lines(n: usize, width: usize, tag: &str) -> String {
    (0..n).map(|i| format!("{tag}{i:03} {}", "x".repeat(width))).collect::<Vec<_>>().join("\n")
}

/// Segment sets: small, around the half-budget seal, larger than a frame, a monster line,
/// duplicate and undefined labels, non-ASCII text, more than five distinct deferred labels.
fn sets() -> Vec<Vec<Segment>> {
    let l = |t: &str| JsValue::from(t);
    let many: Vec<Segment> = (0..8).map(|i| seg(&format!("d{i}.md"), &lines(6, 40, "m"), l(&format!("docs/d{i}.md")))).collect();
    vec![
        vec![],
        vec![seg("a.md", "short", l("docs/a.md"))],
        vec![seg("a.md", &lines(10, 30, "a"), l("docs/a.md")), seg("b.md", &lines(14, 30, "b"), l("docs/b.md"))],
        vec![seg("big.md", &lines(120, 60, "g"), l("docs/big.md")), seg("c.md", "tail", JsValue::Undefined)],
        vec![seg("mon.md", &format!("head\n{}\nend", "M".repeat(2600)), l("mon")), seg("u.md", "\u{e9}t\u{e9} \u{1f600} ok", JsValue::Undefined)],
        vec![seg("x.md", &lines(30, 20, "x"), l("same")), seg("y.md", &lines(30, 20, "y"), l("same")), seg("z.md", &lines(30, 20, "z"), JsValue::from("undefined"))],
        many,
    ]
}

const BUDGETS: [f64; 8] = [120.0, 400.0, 700.0, 1500.0, 8000.0, 333.5, -1.0, f64::INFINITY];
const FRAMES: [f64; 6] = [1.0, 2.0, 3.0, 5.0, 32.0, 2.5];

#[test]
fn plans_and_frames_equal_node_on_the_grid() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut cases = 0;
    for set in sets() {
        for budget in BUDGETS.into_iter().chain([f64::NAN]) {
            let args = [segs(&set), JsValue::Number(budget)];
            assert_same!(plan_value(&b::plan(&set, budget)), call(&mut o, "plan", &args), "plan {budget}");
            for frames in FRAMES {
                let rust = JsValue::Array(b::plan_frames(&set, budget, frames).iter().map(plan_value).collect());
                assert_same!(rust, call(&mut o, "planFrames", &[segs(&set), JsValue::Number(budget), JsValue::Number(frames)]), "frames {budget} x {frames}");
                cases += 1;
            }
            let cap = b::frame_capacity(budget, 3.0);
            assert_same!(JsValue::Number(cap), call(&mut o, "frameCapacity", &[JsValue::Number(budget), JsValue::Number(3.0)]));
            for capability in [cap, 50.0, 200.5] {
                assert_same!(segs(&b::fragment(&set, capability)), call(&mut o, "fragment", &[segs(&set), JsValue::Number(capability)]), "fragment {capability}");
            }
        }
    }
    // Degenerate capabilities (1-unit chunks, no header room): once per set, their output is large.
    for set in sets() {
        for capability in [10.0, 0.0] {
            assert_same!(segs(&b::fragment(&set, capability)), call(&mut o, "fragment", &[segs(&set), JsValue::Number(capability)]), "fragment {capability}");
        }
    }
    assert!(cases >= 300, "anti-vacuity: {cases} frame plans");
    assert_same!(JsValue::Number(b::envelope_size() as f64), call(&mut o, "envelopeSize", &[]));
    for t in ["", "a", "\u{1f600}\u{e9}", "###END:x"] {
        assert_same!(JsValue::String(b::fingerprint(&s(t))), call(&mut o, "fingerprint", &[JsValue::from(t)]));
    }
}

#[test]
fn ids_suffixes_and_queue_order_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let ids = ["a.md", "a.md#1/3", "a.md#2/3", "b#x#10/12", "c#1/", "c#/2", "d#01/007", "e#1/2/3", "f#1a/2", "g#99999999999999999999/1"];
    for id in ids {
        let v = JsValue::from(id);
        assert_same!(JsValue::String(b::base_id(&s(id))), call(&mut o, "baseId", std::slice::from_ref(&v)), "baseId {id}");
        let part = b::chunk_part(&v).map_or(JsValue::Null, |(j, m)| {
            let mut p = JsObject::new();
            p.insert("j".into(), JsValue::Number(j));
            p.insert("m".into(), JsValue::Number(m));
            JsValue::Object(p)
        });
        assert_same!(part, call(&mut o, "chunkPart", &[v]), "chunkPart {id}");
    }
    let emitted: Vec<JsValue> = ids.iter().map(|i| JsValue::from(*i)).chain([JsValue::Number(4.0)]).collect();
    assert_same!(JsValue::String(b::chunk_suffix(&emitted)), call(&mut o, "chunkSuffix", &[JsValue::Array(emitted.clone())]));
    let pending = vec![seg("a.md#2/3", "p", JsValue::from("a")), seg("b.md", "q", JsValue::from("b"))];
    let fresh = vec![seg("a.md", "r", JsValue::from("a")), seg("c.md", "s", JsValue::from("c")), seg("b.md#1/2", "t", JsValue::from("b"))];
    assert_same!(segs(&b::order_segments(&pending, &fresh)), call(&mut o, "orderSegments", &[segs(&pending), segs(&fresh)]));
    let constants = o.call("budget.constants", &[]).expect("call");
    assert_same!(constants.get("DEFAULT_BUDGET").cloned().expect("c"), JsValue::Number(b::DEFAULT_BUDGET));
    assert_same!(constants.get("MARKER_SIZE").cloned().expect("c"), JsValue::Number(b::MARKER_SIZE as f64));
}

/// The BOUNDARIES, where `<=` and `<` part: a frame filled to the unit, a single block filled to
/// the unit, and a bare body at exactly half the budget; each also one unit over.
#[test]
fn exact_fits_are_admitted_like_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let text = |n: usize| "y".repeat(n);
    let label = || JsValue::from("lbl");
    let mut cases = 0;
    for budget in [1000.0, 2400.0] {
        let cap = b::frame_capacity(budget, 3.0) as usize;
        let env = b::envelope_size();
        for slack in [0usize, 1] {
            let frame_set = vec![
                seg("f1", &text(300), label()),
                seg("f2", &text(cap - 300 - 7 + slack), label()),
                seg("f3", &text(cap / 2), label()),
                seg("f4", &text(cap / 2), label()),
            ];
            let one = budget as usize - env;
            let block_set = vec![seg("p1", &text(one / 2), label()), seg("p2", &text(one - one / 2 - 7 + slack), label())];
            let half = vec![seg("h1", &text(budget as usize / 2 + slack), label())];
            for set in [frame_set, block_set, half] {
                let rust = JsValue::Array(b::plan_frames(&set, budget, 3.0).iter().map(plan_value).collect());
                assert_same!(rust, call(&mut o, "planFrames", &[segs(&set), JsValue::Number(budget), JsValue::Number(3.0)]), "frames {budget} slack {slack}");
                assert_same!(plan_value(&b::plan(&set, budget)), call(&mut o, "plan", &[segs(&set), JsValue::Number(budget)]), "plan {budget} slack {slack}");
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 12);
}

//! THE OTHER HALF OF THE LANGUAGE, judged: the Rust gate equals Node's `gate.js` AND the
//! independent model `cadence-spec.js` on the exhaustive domain of Node's
//! `test/cadence-differential.test.js` (cascade of every setting, `category` exclusion, `response`,
//! delivery and drift, memory/alternation/filter, `cost` and its window share, the two moments,
//! `category` at the decision, `gap`, the pressure `tiers` and `"lock"`). The domain is a PORT of
//! that file, pinned by its SHA-256: when Node's domain
//! changes, this test turns red until the copy is re-ported.

mod cadence;

use cadence::cases::*;
use cadence::domain::{arr, s};
use ctxroute_gate as gate;
use ctxroute_jsvalue::JsValue;
use ctxroute_oracle::{Oracle, same};
use std::thread;
use ctxroute_jsvalue::quote;

const CADENCE_TEST: &str = "test/cadence-differential.test.js";
const CADENCE_TEST_SHA256: &str = "095c6297efc0a652b6e3abc6af04283b1d57a5b73e247fe157fb04b8b6b53b6d";

/// Runs every case through one oracle per thread, the Rust side computed in that same thread.
/// Returns the Rust values (in case order) and the divergences.
fn confront(cases: &[Case]) -> (Vec<JsValue>, Vec<String>) {
    const THREADS: usize = 8;
    const BATCH: usize = 4000;
    let per = cases.len().div_ceil(THREADS);
    thread::scope(|scope| {
        let workers: Vec<_> = cases
            .chunks(per.max(1))
            .map(|part| {
                scope.spawn(move || {
                    let mut oracle = Oracle::spawn().expect("oracle");
                    let (mut values, mut out) = (Vec::new(), Vec::new());
                    for batch in part.chunks(BATCH) {
                        let wire: Vec<JsValue> = batch.iter().map(Case::wire).collect();
                        let answers = oracle.call("gate.pairs", &[arr(wire)]).unwrap_or_else(|e| panic!("node refused a batch: {e}"));
                        for (c, pair) in batch.iter().zip(answers.as_array().expect("an answer list")) {
                            let rust = c.rust();
                            let pair = pair.as_array().expect("[engine, model]");
                            let (engine, model) = (&pair[0], &pair[1]);
                            if !same(&rust, engine) {
                                out.push(format!("RUST != NODE GATE  {}\n    rust={}\n    node={}", c.label(), quote(&rust), quote(engine)));
                            }
                            // The port of the model: the Rust model says EXACTLY what Node's says.
                            let ported = c.rust_model();
                            if quote(&ported) != quote(model) {
                                out.push(format!("RUST MODEL != NODE MODEL  {}\n    rust ={}\n    node ={}", c.label(), quote(&ported), quote(model)));
                            }
                            let (rust_view, model_view) = if c.pick { (pick_of(&rust), pick_of(model)) } else { (quote(&rust), quote(model)) };
                            if rust_view != model_view {
                                out.push(format!("RUST != MODEL  {}\n    rust ={rust_view}\n    model={model_view}", c.label()));
                            }
                            values.push(rust);
                        }
                    }
                    (values, out)
                })
            })
            .collect();
        let (mut values, mut out) = (Vec::new(), Vec::new());
        for w in workers {
            let (v, d) = w.join().expect("worker");
            values.extend(v);
            out.extend(d);
        }
        (values, out)
    })
}

fn count(values: &[JsValue], pred: impl Fn(&JsValue) -> bool) -> usize {
    values.iter().filter(|r| pred(r)).count()
}

fn names_in(x: &JsValue, key: &str) -> usize {
    x.get(key).and_then(JsValue::as_array).map_or(0, <[JsValue]>::len)
}

#[test]
fn the_ported_domain_is_the_node_domain() {
    let mut o = Oracle::spawn().expect("oracle");
    let hash = o.call("repo.sha256", &[s(CADENCE_TEST)]).expect("call");
    assert!(
        same(&hash, &s(CADENCE_TEST_SHA256)),
        "{CADENCE_TEST} changed (sha256 {}): re-port its domain here, then record the new hash",
        quote(&hash)
    );
}

/// Every section of the exhaustive domain, with the floor its size must reach.
fn sections() -> Vec<(&'static str, Vec<Case>, usize)> {
    vec![
        ("cascade", scalar_cascades(), 1000),
        ("category cascade + exclusion", category_cases(), 200 * 18),
        ("response/cost cascades", object_cascades(), 500 + 200),
        ("delivery/drift", delivery_cases(), 300),
        ("memory/alternation/filter", memory_cases(), 3000),
        ("cost watcher", cost_cases(), 400),
        ("moment/answer", moment_cases(), 400),
        ("category at the decision", category_decision_cases(), 300),
        ("gap/tiers cascades", volume_cascades(), 2000 + 4000),
        ("gap", gap_cases(), 1000),
        ("tiers", tier_cases(), 2000),
    ]
}

/// THE CADENCE JUDGED WITHOUT NODE: the Rust gate against the Rust model on the whole domain. This
/// is the judge a NEW cadence word is taught to (Node is frozen); the test above proves the model
/// is the port of Node's, word for word.
#[test]
fn cadence_equals_the_rust_model_without_node() {
    let mut total = 0;
    let mut divergences = Vec::new();
    for (name, cases, floor) in sections() {
        assert!(cases.len() >= floor, "suspicious {name} domain: {} cases", cases.len());
        total += cases.len();
        for c in &cases {
            let (engine, model) = (c.rust(), c.rust_model());
            if c.view(&engine) != c.view(&model) {
                divergences.push(format!("GATE != MODEL  {}\n    gate ={}\n    model={}", c.label(), c.view(&engine), c.view(&model)));
            }
        }
    }
    println!("  -> cadence without Node: {total} cases, {} divergence(s)", divergences.len());
    assert!(divergences.is_empty(), "{} divergence(s), first:\n{}", divergences.len(), divergences.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn cadence_equals_node_engine_and_model_on_the_exhaustive_domain() {
    let started = std::time::Instant::now();
    let sections = sections();
    let mut bounds = Vec::new();
    let mut total = 0;
    for (name, cases, floor) in &sections {
        assert!(cases.len() >= *floor, "suspicious {name} domain: {} cases", cases.len());
        bounds.push((*name, total..total + cases.len()));
        total += cases.len();
    }
    let all: Vec<Case> = sections.into_iter().flat_map(|(_, c, _)| c).collect();
    let built = started.elapsed();
    let (values, divergences) = confront(&all);
    println!("  -> cadence: {total} cases, {} divergence(s); built in {built:?}, confronted in {:?}", divergences.len(), started.elapsed() - built);
    assert!(divergences.is_empty(), "{} divergence(s), first:\n{}", divergences.len(), divergences.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
    // ANTI-VACUITY: every branch Node's floors guard must OCCUR in the ported domain too.
    let range = |name: &str| bounds.iter().find(|(n, _)| *n == name).map(|(_, r)| r.clone()).expect("section");
    let cost = &values[range("cost watcher")];
    let awake = count(cost, |r| r.get("meter").is_some_and(|m| names_in(m, "awake") > 0));
    assert!(awake > 50 && cost.len() - awake > 50, "suspicious cost domain: {awake} awake of {}", cost.len());
    let moments = range("moment/answer");
    let delivered = moments
        .clone()
        .filter(|&i| !matches!(all[i].args[8], JsValue::Undefined) && values[i].get("inject").and_then(JsValue::as_array).is_some_and(|a| a.contains(&s("a"))))
        .count();
    assert!(delivered > 20 && delivered < moments.len() / 2, "suspicious delivery after the answer: {delivered}/{}", moments.len());
    let silent = count(&values[range("category at the decision")], |r| names_in(r, "inject") == 0 && names_in(r, "categoryOut") == 0);
    assert!(silent > 0, "no silent identity exclusion in the domain");
    let denied = count(&values[range("memory/alternation/filter")], |r| r.get("decision") == Some(&s("deny")));
    assert!(denied > 100, "suspicious alternation domain: {denied} refusals");
    // (8) Node's floors: a `gap` both holds back and delivers.
    let delivers_a = |i: usize| values[i].get("inject").and_then(JsValue::as_array).is_some_and(|l| l.contains(&s("a")));
    let matched_a = |i: usize| all[i].args[2].as_array().is_some_and(|l| l.contains(&s("a")));
    let gap = range("gap");
    let delivered = gap.clone().filter(|&i| matched_a(i) && delivers_a(i)).count();
    let held = gap.filter(|&i| matched_a(i) && !delivers_a(i) && all[i].args[3].get("a").and_then(|e| e.get("at")).is_some()).count();
    assert!(held > 20 && delivered > 20, "suspicious gap domain: {held} held back, {delivered} delivered");
    // (9) Node's floors: a tier changes decisions, is crossed, and is stayed in.
    let tiers = range("tiers");
    let moved = tiers.clone().filter(|&i| !same(&calm_of(&all[i]), &values[i])).count();
    let crossings = tiers.clone().filter(|&i| names_in(&values[i], "crossed") > 0).count();
    let stayed = tiers
        .filter(|&i| names_in(&values[i], "crossed") == 0)
        .filter(|&i| {
            let before = all[i].args[3].get("a").and_then(|e| e.get("tier"));
            before.is_some() && values[i].get("state").and_then(|st| st.get("a")).and_then(|e| e.get("tier")) == before
        })
        .count();
    assert!(moved > 100, "suspicious tiers domain: a tier changed only {moved} decisions");
    assert!(crossings > 20 && stayed > 20, "suspicious tiers domain: {crossings} crossing(s), {stayed} stay(s)");
}

#[test]
fn doc_label_equals_node() {
    let texts = [
        "", "plain text", "# Title", "#Title", "####### seven", "#  ", "#   x", "## \tTabbed title", "text\n### Third line title\nmore",
        "\r\n# CRLF title\r\n", "# A title much longer than forty characters, cut at forty", "[source: docs/a/b.md] body",
        "[source:  C:\\x\\y.md]", "[source: ]", "[source:   ]", "[source:x]", "[source: a.md.md]", "[source: a.mdx]",
        "# T\n[source: later.md]", "[source: one.md] [source: two.md]", "[source: no-close", "[source: dir/]", "\u{2028}# after LS",
    ];
    let mut o = Oracle::spawn().expect("oracle");
    let calls: Vec<JsValue> = texts.iter().map(|t| arr(vec![s("gate"), s("docLabel"), s(t)])).collect();
    let node = o.call("gate.batch", &[arr(calls)]).expect("call");
    let node = node.as_array().expect("list");
    let mut labelled = 0;
    for (t, n) in texts.iter().zip(node) {
        let r = JsValue::String(gate::doc_label(&s(t)));
        assert!(same(&r, n), "docLabel({t:?}): rust={} node={}", quote(&r), quote(n));
        labelled += usize::from(r != s(""));
    }
    assert!(labelled >= 10, "suspicious label domain: {labelled} non-empty labels");
}

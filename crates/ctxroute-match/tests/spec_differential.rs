//! P3 proof for the `file` source: on the EXHAUSTIVE domain of the Node repository's
//! spec-differential (883,386 cases), the Rust engine's verdict equals the Node engine's AND the
//! independent model's (`language-spec.js`), case by case. The domain copy is pinned by hash.

use ctxroute_specdomain::file::{gestures, rules};
use ctxroute_specdomain::{SPEC_TEST, SPEC_TEST_SHA256};
use ctxroute_frontmatter::RULE_KEYS;
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_oracle::Oracle;

/// The Rust verdicts, rule-major like the Node loop, computed on every core.
fn rust_verdicts(rules: &[JsValue], gestures: &[JsValue]) -> Vec<u8> {
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let chunk = rules.len().div_ceil(threads);
    std::thread::scope(|scope| {
        let handles: Vec<_> = rules
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    let mut out = Vec::with_capacity(part.len() * gestures.len());
                    for rule in part {
                        let one = JsValue::Array(vec![rule.clone()]);
                        out.extend(gestures.iter().map(|g| if ctxroute_match::matching_docs(&one, g).is_empty() { b'0' } else { b'1' }));
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("worker")).collect()
    })
}

#[test]
fn the_domain_exercises_every_matching_operator() {
    let produced: Vec<JsStr> = rules().iter().filter_map(JsValue::as_object).flat_map(|o| o.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>()).collect();
    let missing: Vec<&str> = RULE_KEYS.iter().copied().filter(|k| !["pattern", "rank"].contains(k)).filter(|k| !produced.contains(&JsStr::from(*k))).collect();
    assert!(missing.is_empty(), "operators the exhaustive domain never exercises: {missing:?}");
}

#[test]
fn file_source_equals_node_engine_and_spec_on_the_exhaustive_domain() {
    let mut o = Oracle::spawn().expect("oracle");
    let node_hash = o.call("repo.sha256", &[JsValue::from(SPEC_TEST)]).expect("call");
    assert_eq!(
        node_hash,
        JsValue::from(SPEC_TEST_SHA256),
        "{SPEC_TEST} changed: re-port its generators into ctxroute-specdomain, then record its new SHA-256"
    );
    let (r, g) = (rules(), gestures());
    assert_eq!((r.len(), g.len()), (5166, 171), "anti-vacuity: the domain is the Node one (883,386 cases)");
    let node = o.call("spec.fileMatrix", &[JsValue::Array(r.clone()), JsValue::Array(g.clone())]).expect("call");
    let text = |k: &str| node.get(k).and_then(JsValue::as_str).map(JsStr::to_utf8_lossy).expect("verdicts");
    let (engine, spec) = (text("engine"), text("spec"));
    let rust = rust_verdicts(&r, &g);
    assert_eq!(rust.len(), engine.len());
    let mut divergences = Vec::new();
    for (i, ((ours, theirs), model)) in rust.iter().zip(engine.bytes()).zip(spec.bytes()).enumerate() {
        if *ours != theirs || *ours != model {
            divergences.push(format!("rule {} gesture {}: rust={} node={} spec={}", i / g.len(), i % g.len(), *ours as char, theirs as char, model as char));
        }
    }
    let injected = rust.iter().filter(|&&b| b == b'1').count();
    assert!(injected > 1000 && injected < rust.len(), "both verdicts exercised: {injected} of {}", rust.len());
    assert!(divergences.is_empty(), "{} divergence(s), first: {:?}", divergences.len(), &divergences[..divergences.len().min(5)]);
}

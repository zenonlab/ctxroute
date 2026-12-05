//! `src/canary.js` against Node: the constants, `verdict` over integers around the threshold and
//! every non-integer shape, `sourceTag` of each verdict, and `countInjections` over labels of
//! emitted and non-emitted shape (`.md`, `skill/`, too long, unclosed, padded, nested, cited in
//! prose, non-ASCII, a lone surrogate).

use ctxroute_doctor_model::canary::{BYTE_WINDOW, EMISSIONS_THRESHOLD, INJECTION_MARK, count_injections, source_tag, verdict};
use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_oracle::{Oracle, same};

#[test]
fn canary_equals_node() {
    let mut oracle = Oracle::spawn().expect("oracle");
    let c = oracle.call("canary.constants", &[]).unwrap();
    let ours = object(vec![("threshold", JsValue::Number(EMISSIONS_THRESHOLD as f64)), ("window", JsValue::Number(BYTE_WINDOW as f64)), ("mark", INJECTION_MARK.into())]);
    assert!(same(&ours, &c), "constants: node {c:?}");

    let mut values: Vec<JsValue> = [-3.0, -0.0, 0.0, 1.0, 2.0, 24.0, 25.0, 26.0, 1e9, 2.5, f64::NAN, f64::INFINITY].iter().map(|n| JsValue::Number(*n)).collect();
    values.extend([JsValue::Null, JsValue::Undefined, JsValue::Bool(true), "25".into(), JsValue::Array(vec![])]);
    let mut verdicts = std::collections::BTreeSet::new();
    for e in &values {
        for i in &values {
            let node = oracle.call("canary.fn", &["verdict".into(), e.clone(), i.clone()]).unwrap();
            let rust = verdict(e, i);
            assert!(same(&JsValue::from(rust), &node), "verdict({e:?}, {i:?}): rust {rust}, node {node:?}");
            verdicts.insert(rust);
        }
    }
    assert_eq!(verdicts.len(), 3, "anti-vacuity: all three verdicts reached");
    for v in ["alive", "dead", "undecidable", "other"] {
        let node = oracle.call("canary.fn", &["sourceTag".into(), v.into()]).unwrap();
        assert!(same(&JsValue::from(source_tag(v)), &node), "sourceTag({v})");
    }

    let long = format!("[source: {}.md]", "a".repeat(200));
    let edge = format!("[source:{}.md]", "a".repeat(197));
    let cases: Vec<JsStr> = [
        "", "[source: docs/a.md]", "[source: skill/x]", "[source: src/a.js]", "[source: docs/a.md", "x [source:   docs/a.md  ] y",
        "[source: [source: docs/a.md]", "text citing [source: `file.md`] and [source: skill/y] twice [source: skill/y]",
        "[source: caf\u{e9}.md][source: \u{1f4a1}/skill.md]", "[source: .md]", "[source: skill/]", "[source:]", "[SOURCE: a.md]",
        &long, &edge,
    ]
    .iter()
    .map(|s| JsStr::from(*s))
    .chain([JsStr::from_units([JsStr::from("[source: a").units(), &[0xD800], JsStr::from(".md]").units()].concat())])
    .collect();
    let mut counted = 0;
    for s in &cases {
        let node = oracle.call("canary.fn", &["countInjections".into(), JsValue::String(s.clone())]).unwrap();
        let rust = count_injections(s);
        assert!(same(&JsValue::Number(rust as f64), &node), "countInjections({s:?}): rust {rust}, node {node:?}");
        counted += rust;
    }
    for v in [JsValue::Null, JsValue::Number(3.0)] {
        let node = oracle.call("canary.fn", &["countInjections".into(), v]).unwrap();
        assert!(same(&JsValue::Number(0.0), &node), "a non-string counts 0");
    }
    assert!(counted >= 8, "anti-vacuity: {counted} marks counted");
}

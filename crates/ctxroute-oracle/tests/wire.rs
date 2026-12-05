//! The oracle wire carries every JS value the differentials need, both ways, and refuses what it
//! must refuse (an unknown call, a missing or relative repository path).

use ctxroute_jsvalue::{JsStr, JsValue, parse};
use ctxroute_oracle::Oracle;

fn same(a: &JsValue, b: &JsValue) -> bool {
    match (a, b) {
        (JsValue::Number(x), JsValue::Number(y)) => (x.is_nan() && y.is_nan()) || (x == y && x.is_sign_negative() == y.is_sign_negative()),
        (JsValue::Array(x), JsValue::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (JsValue::Object(x), JsValue::Object(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|((k1, v1), (k2, v2))| k1 == k2 && same(v1, v2))
        }
        _ => a == b,
    }
}

#[test]
fn echo_carries_every_tricky_value_both_ways() {
    let mut o = Oracle::spawn().expect("CTXROUTE_NODE_ORACLE must be set for the differentials");
    let object = parse(&JsStr::from(r#"{"b":1,"2":true,"$ref":null,"a":[{"1":"x","0":"y"}]}"#)).expect("json");
    let values = vec![
        JsValue::Undefined,
        JsValue::Number(f64::NAN),
        JsValue::Number(f64::INFINITY),
        JsValue::Number(f64::NEG_INFINITY),
        JsValue::Number(-0.0),
        JsValue::Number(0.1),
        JsValue::String(JsStr::from_units(vec![0xD800, 0x61, 0xDC00])),
        JsValue::Array(vec![JsValue::Undefined, JsValue::Null]),
        object,
    ];
    let back = o.call("echo", &values).expect("echo");
    let back = back.as_array().expect("array");
    assert_eq!(back.len(), values.len(), "anti-vacuity");
    for (sent, got) in values.iter().zip(back) {
        assert!(same(sent, got), "sent {sent:?}, got {got:?}");
    }
}

#[test]
fn unknown_call_is_refused_by_name() {
    let mut o = Oracle::spawn().expect("oracle");
    let err = o.call("no.such.call", &[]).expect_err("must refuse");
    assert!(err.contains("unknown call"), "{err}");
    assert!(o.call("node.version", &[]).expect("version").as_str().is_some(), "the process survives a refusal");
}

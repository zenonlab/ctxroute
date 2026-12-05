//! `ctxroute-jsops` equals Node on every value of a fixed domain: truthiness, String(), Number()
//! (the StringToNumber grammar, radix integers past 2^53), Number.isInteger, v[key] on own data,
//! and === / includes on every pair.

use ctxroute_jsops::{is_integer, prop, same_value_zero, strict_equals, to_js_string, to_number, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::Oracle;
use ctxroute_oracle::testkit::case;

const NUMBER_TEXTS: [&str; 40] = [
    "", " ", " 12 ", "\u{a0}7\u{feff}", "\u{2028}3", "1e3", "1E+3", "1e-3", "1e", "e3", ".5", "5.", ".", "+.5", "-.5", "--1", "+-1",
    "0x1F", "0X1f", "0x", "-0x1", "0o17", "0b101", "0b102", "0x1fffffffffffff", "0x20000000000001", "0x20000000000003",
    "0xffffffffffffffffffffffffffffffffff", "Infinity", "-Infinity", "+Infinity", "infinity", "inf", "nan", "NaN", "1_000", "00012", "1.5e400",
    "123456789012345678901234567890", "\u{0660}",
];

fn values() -> Vec<JsValue> {
    let mut out: Vec<JsValue> = ["null", "true", "false", "0", "-0", "1", "1.5", "-2", "1e21", "[]", "[5]", "[1,2]", "[null,[3,null],true]", "{}", "{\"a\":1}", "\"abc\"", "[\"x\"]"]
        .iter()
        .map(|t| case(t))
        .collect();
    out.push(JsValue::Undefined);
    out.extend([f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 9007199254740993.0, 0.1].map(JsValue::Number));
    out.extend(NUMBER_TEXTS.iter().map(|t| JsValue::from(*t)));
    out
}

#[test]
fn conversions_and_property_reads_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let keys = ["a", "length", "0", "1", "00", "-0", "1.0", "b", ""];
    let vals = values();
    assert!(vals.len() > 60, "anti-vacuity");
    for (i, v) in vals.iter().enumerate() {
        let key = keys[i % keys.len()];
        let node = o.call("js.ops", &[v.clone(), JsValue::from(key)]).expect("call");
        let mut m = JsObject::new();
        m.insert("truthy".into(), JsValue::Bool(truthy(v)));
        m.insert("string".into(), JsValue::String(to_js_string(v)));
        m.insert("number".into(), JsValue::Number(to_number(v)));
        m.insert("isInteger".into(), JsValue::Bool(is_integer(v)));
        m.insert("prop".into(), prop(v, &JsStr::from(key)));
        m.insert("propRef".into(), ctxroute_jsops::prop_ref(v, &JsStr::from(key)).into_owned());
        let rust = JsValue::Object(m);
        let same_number = match (rust.get("number"), node.get("number")) {
            (Some(JsValue::Number(a)), Some(JsValue::Number(b))) => a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
            _ => false,
        };
        assert!(same_number, "Number({v:?}): {rust:?} vs {node:?}");
        for field in ["truthy", "string", "isInteger", "prop"] {
            assert_eq!(rust.get(field), node.get(field), "{field} of {v:?} [{key}]");
        }
        assert_eq!(rust.get("propRef"), node.get("prop"), "assert: prop_ref of {v:?} [{key}]");
    }
}

#[test]
fn object_prototype_keys_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let node = o.call("js.protoKeys", &[]).expect("call");
    let mut names: Vec<String> = node.as_array().expect("list").iter().filter_map(JsValue::as_str).map(JsStr::to_utf8_lossy).collect();
    let mut ours: Vec<String> = ctxroute_jsops::OBJECT_PROTOTYPE_KEYS.iter().map(|k| (*k).to_string()).collect();
    names.sort();
    ours.sort();
    assert_eq!(ours, names);
}

#[test]
fn equality_equals_node_on_every_pair() {
    let mut o = Oracle::spawn().expect("oracle");
    let vals: Vec<JsValue> = values().into_iter().take(25).collect();
    let mut pairs = 0;
    for a in &vals {
        for b in &vals {
            let node = o.call("js.eq", &[a.clone(), b.clone()]).expect("call");
            assert_eq!(node.get("strict"), Some(&JsValue::Bool(strict_equals(a, b))), "{a:?} === {b:?}");
            assert_eq!(node.get("includes"), Some(&JsValue::Bool(same_value_zero(a, b))), "[{a:?}].includes({b:?})");
            pairs += 1;
        }
    }
    assert_eq!(pairs, 625, "anti-vacuity");
}

/// The ordering alphabet: every modelled character alone and in pairs and boundary forms
/// (prefix, case only, accent only, accent against case), each pair compared both ways.
fn collation_texts() -> Vec<JsValue> {
    let singles: Vec<String> = ('\u{20}'..='\u{7e}').chain(['\t', '\n', '\u{b}', '\u{c}', '\r', '\u{1}']).map(String::from).collect();
    let accents = "\u{e0}\u{e1}\u{e2}\u{e3}\u{e4}\u{e5}\u{e7}\u{e8}\u{e9}\u{ea}\u{eb}\u{ec}\u{ed}\u{ee}\u{ef}\u{f1}\u{f2}\u{f3}\u{f4}\u{f5}\u{f6}\u{f9}\u{fa}\u{fb}\u{fc}\u{fd}\u{ff}\u{c9}\u{c8}\u{c7}";
    let mut out: Vec<String> = singles;
    out.extend(accents.chars().map(String::from));
    for w in ["e", "E", "\u{e9}", "\u{c9}", "ea", "\u{e9}a", "e\u{e1}", "Ea", "eA", "\u{e9}e", "e\u{e9}", "a-b", "ab", "a_b", "a.b", "a b", "a1", "aB", "Ab", "a\u{1}b"] {
        out.push(w.to_string());
    }
    for w in ["tools.md", "cite-a-fact.md", "memory-is-a-budget.md", "policies-wall.md", "what-we-know.md", "example.md.example", "Tools.md", "x/y.md", "x-y.md"] {
        out.push(w.to_string());
    }
    out.into_iter().map(|s| JsValue::from(s.as_str())).collect()
}

#[test]
fn locale_compare_equals_node_on_every_pair() {
    let mut o = Oracle::spawn().expect("oracle");
    let texts = collation_texts();
    let node = o.call("js.localeCompare", &[JsValue::Array(texts.clone())]).expect("call");
    let node = node.as_array().expect("signs");
    assert!(texts.len() > 150 && node.len() == texts.len() * texts.len(), "anti-vacuity: {} texts", texts.len());
    let mut bad = Vec::new();
    for (i, a) in texts.iter().enumerate() {
        for (j, b) in texts.iter().enumerate() {
            let ours = ctxroute_jsops::locale_compare(a.as_str().expect("s").units(), b.as_str().expect("s").units()) as i8;
            if JsValue::Number(f64::from(ours)) != node[i * texts.len() + j] {
                bad.push(format!("{:?} vs {:?}: rust {ours} node {:?}", a, b, node[i * texts.len() + j]));
            }
        }
    }
    assert!(bad.is_empty(), "{} pair(s) differ, first: {:?}", bad.len(), &bad[..bad.len().min(6)]);
}

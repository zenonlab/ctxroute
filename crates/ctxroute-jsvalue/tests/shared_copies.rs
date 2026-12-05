//! Objects and strings are SHARED between copies and copied on write: a write through one copy
//! never shows through another, and the own-key order survives the lazy index.

use ctxroute_jsvalue::{JsObject, JsStr, JsValue, stringify};

#[test]
fn a_written_copy_never_changes_the_original() {
    let mut original = JsObject::new();
    original.insert("a".into(), JsValue::from("1"));
    let mut copy = original.clone();
    copy.insert("b".into(), JsValue::from("2"));
    copy.insert("a".into(), JsValue::from("changed"));
    assert_eq!(original.len(), 1, "assert: an insert in the copy reached the original");
    assert_eq!(original.get(&"a".into()), Some(&JsValue::from("1")), "assert: an overwrite in the copy reached the original");
    assert_eq!(copy.get(&"a".into()), Some(&JsValue::from("changed")));

    let base = JsStr::from("abc");
    let mut grown = base.clone();
    grown.push_str(&JsStr::from("def"));
    assert_eq!(base.to_utf8_lossy(), "abc", "assert: push_str on a copy reached the original string");
    assert_eq!(grown.to_utf8_lossy(), "abcdef");
}

#[test]
fn own_key_order_and_lookups_hold_past_the_index_threshold() {
    let mut o = JsObject::new();
    let keys = ["z", "10", "b", "2", "a", "0", "y", "x", "w", "v", "1", "u"];
    for (i, k) in keys.iter().enumerate() {
        o.insert((*k).into(), JsValue::Number(i as f64));
    }
    o.insert("b".into(), JsValue::from("again"));
    let order: Vec<String> = o.iter().map(|(k, _)| k.to_utf8_lossy()).collect();
    assert_eq!(order, ["0", "1", "2", "10", "z", "b", "a", "y", "x", "w", "v", "u"], "assert: JS own-key order");
    for (i, k) in keys.iter().enumerate().filter(|(_, k)| **k != "b") {
        assert_eq!(o.get(&(*k).into()), Some(&JsValue::Number(i as f64)), "assert: lookup of {k} past the threshold");
    }
    assert_eq!(o.get(&"b".into()), Some(&JsValue::from("again")), "assert: an overwrite keeps one entry");
    assert_eq!(o.len(), keys.len());
    assert_eq!(o.get(&"missing".into()), None);
    let text = stringify(&JsValue::Object(o), ctxroute_jsvalue::Indent::None).expect("serialisable");
    assert!(text.starts_with(r#"{"0":5,"1":10,"2":3,"10":1,"z":0,"b":"again""#), "assert: serialised order {text}");
}

/// `remove` is JS `delete`: the other keys keep their own-key order, every lookup still finds its
/// key past the index threshold, a removed array index leaves the numeric order, and a copy is
/// never touched.
#[test]
fn remove_keeps_order_lookups_and_copies() {
    let keys = ["k0", "7", "k1", "k2", "3", "k3", "k4", "k5", "k6", "k7", "k8"];
    let mut wide = JsObject::new();
    keys.iter().enumerate().for_each(|(i, k)| wide.insert((*k).into(), JsValue::Number(i as f64)));
    let copy = wide.clone();
    assert_eq!(wide.remove(&"k1".into()), Some(JsValue::Number(2.0)));
    assert_eq!(wide.remove(&"7".into()), Some(JsValue::Number(1.0)));
    assert_eq!(wide.remove(&"absent".into()), None);
    assert_eq!(stringify(&JsValue::Object(wide.clone()), ctxroute_jsvalue::Indent::None).as_deref(), Some(r#"{"3":4,"k0":0,"k2":3,"k3":5,"k4":6,"k5":7,"k6":8,"k7":9,"k8":10}"#));
    for (i, k) in keys.iter().enumerate().filter(|(_, k)| !["k1", "7"].contains(k)) {
        assert_eq!(wide.get(&(*k).into()), Some(&JsValue::Number(i as f64)), "lookup of {k} after a remove");
    }
    wide.insert("k1".into(), JsValue::Bool(true));
    assert_eq!(wide.get(&"k1".into()), Some(&JsValue::Bool(true)), "a key re-inserted after a remove is found");
    assert_eq!(copy.len(), keys.len(), "assert: a remove through one copy reached the other");
}

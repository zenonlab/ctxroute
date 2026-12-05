//! The badge's name equals Node's `badge-label-pure.js` on a generated grid: one doc whole or in
//! pieces, with or without a `[source:]` tag, with or without a registered label (folders, `.md`,
//! a non-string label), several docs (deduplicated by base id, cut at three names then `+N`).

use ctxroute_gate::{badge_label, short_name};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue};
use ctxroute_oracle::{Oracle, same};
use ctxroute_jsvalue::{quote};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn ids(list: &[&str]) -> Vec<JsStr> {
    list.iter().map(|x| JsStr::from(*x)).collect()
}

/// Registered labels: none, plain names, folders of both slashes, `.md`, a number, an empty one.
fn label_maps() -> Vec<JsValue> {
    let map = |pairs: &[(&str, JsValue)]| {
        let mut o = JsObject::new();
        pairs.iter().for_each(|(k, x)| o.insert((*k).into(), x.clone()));
        JsValue::Object(o)
    };
    vec![
        map(&[]),
        map(&[("a", s("docs/a.md")), ("b", s("C:\\x\\b.md")), ("c", s("c")), ("d", s("d.mdx")), ("e", s("e.md.md"))]),
        map(&[("a", s("")), ("b", JsValue::Number(42.0)), ("c", s("dir/")), ("d", s("x/y/d.md")), ("e", JsValue::Null)]),
    ]
}

fn texts() -> Vec<JsValue> {
    vec![s(""), s("body only"), s("# Whole title\nbody"), s("body\n[source: docs/tagged.md]"), s("# T\nbody [source: x\\y\\z.md]")]
}

fn injected_sets() -> Vec<Vec<JsStr>> {
    vec![
        ids(&[]),
        ids(&["a"]),
        ids(&["a#1/2"]),
        ids(&["a#1/2", "a#2/2"]),
        ids(&["a", "b"]),
        ids(&["a", "b", "c"]),
        ids(&["a", "b", "c", "d"]),
        ids(&["a", "b", "c", "d", "e"]),
        ids(&["a#1/3", "b", "a#2/3", "zz"]),
        ids(&["zz", "yy"]),
    ]
}

fn emitted_lists() -> Vec<JsValue> {
    vec![JsValue::Undefined, JsValue::texts(&ids(&[])), JsValue::texts(&ids(&["a#1/2", "a#2/2"])), JsValue::texts(&ids(&["a", "b"])), s("not a list")]
}

#[test]
fn badge_label_equals_node_on_the_grid() {
    let mut o = Oracle::spawn().expect("oracle");
    let (mut cases, mut named) = (0, 0);
    for labels in label_maps() {
        for injected in injected_sets() {
            for emitted in emitted_lists() {
                for doc in texts() {
                    let rust = JsValue::String(badge_label(&injected, &labels, &emitted, &doc));
                    let node = o.call("badge.label", &[JsValue::texts(&injected), labels.clone(), emitted.clone(), doc.clone()]).expect("call");
                    assert!(
                        same(&rust, &node),
                        "badgeLabel injected={} labels={} emitted={} doc={}: rust={} node={}",
                        quote(&JsValue::texts(&injected)), quote(&labels), quote(&emitted), quote(&doc), quote(&rust), quote(&node)
                    );
                    cases += 1;
                    named += usize::from(rust != s(""));
                }
            }
        }
    }
    // ANTI-VACUITY: the grid must name something, and not always.
    assert!(cases >= 600 && named > cases / 3 && named < cases, "suspicious badge grid: {named} named of {cases}");
}

#[test]
fn short_name_equals_node() {
    let mut o = Oracle::spawn().expect("oracle");
    for labels in label_maps() {
        for id in ["a", "b", "c", "d", "e", "missing"] {
            let rust = JsValue::String(short_name(&JsStr::from(id), &labels));
            let node = o.call("badge.shortName", &[s(id), labels.clone()]).expect("call");
            assert!(same(&rust, &node), "shortName({id}) labels={}: rust={} node={}", quote(&labels), quote(&rust), quote(&node));
        }
    }
}

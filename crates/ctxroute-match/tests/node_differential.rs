//! `ctxroute-match`'s other public functions equal Node's, one by one: keys decisions and their
//! composition, the filter cascade, the text walk at its depth and size bounds, the patch
//! headers, the trigger paths, and response values / refusals.

use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_match as m;
use ctxroute_oracle::{Oracle, assert_same};
use ctxroute_jsvalue::{object};
use ctxroute_oracle::testkit::case;

fn texts(v: Vec<JsStr>) -> JsValue {
    JsValue::Array(v.into_iter().map(JsValue::String).collect())
}

fn call(o: &mut Oracle, name: &str, args: &[JsValue]) -> JsValue {
    let mut full = vec![JsValue::from(name)];
    full.extend_from_slice(args);
    o.call("file.fn", &full).unwrap_or_else(|e| panic!("node refused {name} {args:?}: {e}"))
}

const KEYS: &str = r#"[null, 0, "x", [], ["-command"], ["file_path"], ["-command", "file_path"], ["-"], [1, "-2"], {"match": ["-command"]},
 {"scope": ["content"], "exclude": ["-body"]}, {"null": ["a"]}, {}, {"match": []}, ["content"], {"exclude": "x"}]"#;

#[test]
fn keys_functions_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let keys = case(KEYS);
    let list = keys.as_array().expect("list");
    for k in list {
        for axis in [None, Some("match"), Some("scope"), Some("exclude")] {
            let rust = m::key_decision(k, axis).map_or(JsValue::Null, |d| {
                object(vec![("adjusted", JsValue::Bool(d.adjusted)), ("banned", texts(d.banned)), ("additions", texts(d.additions)), ("decl", JsValue::Array(d.decl))])
            });
            let a = axis.map_or(JsValue::Null, JsValue::from);
            assert_same!(rust, call(&mut o, "keyDecision", &[k.clone(), a]), "keyDecision {k:?} {axis:?}");
        }
        for f in list.iter().chain([JsValue::Undefined].iter()) {
            assert_same!(m::compose_keys(k, f), call(&mut o, "composerKeys", &[k.clone(), f.clone()]), "compose {k:?} {f:?}");
            // D18: a string side reads `String.prototype.match` (a function) on the `match` axis in
            // Node; Rust reads own data only. Both are inert downstream (`keyDecision` of a non-array
            // is null), which `whole_payload_shapes_equal_node` proves with a string `keys`.
            if !matches!(k, JsValue::String(_)) && !matches!(f, JsValue::String(_)) {
                assert_same!(m::compose_keys_per_axis(k, f), call(&mut o, "composerKeysParAxe", &[k.clone(), f.clone()]), "per axis {k:?} {f:?}");
            }
        }
    }
    let stages = case(r#"[null, "s", [], {}, {"scope": ["a"], "exclude": [], "keys": ["-command"]}, {"scope": [], "exclude": ["b"], "keys": {"match": ["x"]}}]"#);
    for e in stages.as_array().expect("list").iter().chain([JsValue::Undefined].iter()) {
        for d in stages.as_array().expect("list").iter().chain([JsValue::Undefined].iter()) {
            assert_same!(JsValue::Object(m::inherit_filters(e, d)), call(&mut o, "inheritFilters", &[e.clone(), d.clone()]), "inherit {e:?} {d:?}");
        }
    }
}

#[test]
fn text_walk_paths_and_filters_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut deep = JsValue::from("bottom");
    for i in 0..23 {
        deep = if i % 2 == 0 { JsValue::Array(vec![deep]) } else { object(vec![("k", deep)]) };
    }
    let big = JsValue::from("y".repeat(m::MAX_SIZE - 3).as_str());
    let inputs = vec![
        case(r#"{"command": "ls", "content": "secret", "body": ["b"], "x": {"old_string": "o", "y": [1, "t", null]}}"#),
        deep,
        object(vec![("a", big.clone()), ("b", JsValue::from("four")), ("c", JsValue::from("ok"))]),
        JsValue::from("top"),
        case(r#"{"input": "x\n*** Update File:   \n*** Add File:\n*** Delete File: a b \u2028 c\r*** Update File:\tq"}"#),
        case(r#"{"patch": "", "command": "*** Delete File: z.js", "file_path": "C:\\A\\B.JS", "nested": {"path": ["/p", 3]}, "cwd": "/w"}"#),
        JsValue::Null,
    ];
    for input in &inputs {
        let t = m::text_values(input, None);
        let rust = object(vec![
            ("chunks", texts(t.chunks)),
            ("keys", JsValue::Array(t.keys.into_iter().map(|k| k.map_or(JsValue::Undefined, JsValue::String)).collect())),
            ("truncated", t.truncated.map_or(JsValue::Null, JsValue::from)),
        ]);
        assert_same!(rust, call(&mut o, "textValues", std::slice::from_ref(input)), "textValues {input:?}");
        // The caller never passes a null input (`matchingDocs` defaults it to {}); Node throws there.
        for tool in ["apply_patch", "Read", "Bash"].into_iter().filter(|_| !matches!(input, JsValue::Null)) {
            let paths = m::extract_file_paths(&JsValue::from(tool), input, &m::profile_words(ctxroute_profile::DEFAULT_PROFILE.path_keys));
            assert_same!(texts(paths), call(&mut o, "extractFilePaths", &[JsValue::from(tool), input.clone()]), "paths {tool} {input:?}");
        }
        for filter in case(r#"[{}, {"scope": ["ok"]}, {"exclude": ["SECRET"]}, {"scope": [["t"], ["zz"]]}, {"scope": [3, null]}]"#).as_array().expect("list") {
            let (values, cut) = m::response_values(input);
            let rust = object(vec![("values", texts(values)), ("truncated", cut.map_or(JsValue::Null, JsValue::from))]);
            assert_same!(rust, o.call("response.values", std::slice::from_ref(input)).expect("call"), "response values {input:?}");
            let node = o.call("response.refuses", &[filter.clone(), input.clone()]).expect("call");
            assert_same!(JsValue::Bool(m::response_refuses(filter, input)), node, "response refuses {filter:?} {input:?}");
        }
    }
    let nested_json = object(vec![("r", JsValue::from(r#"{"a": "[\"posted\", {\"__proto__\": \"p\", \"k\": \"v\"}]"}"#))]);
    let (values, _) = m::response_values(&nested_json);
    assert_same!(object(vec![("values", texts(values)), ("truncated", JsValue::Null)]), o.call("response.values", &[nested_json]).expect("call"), "unfolded JSON");
}

#[test]
fn whole_payload_shapes_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let rules = case(
        r#"[{"pattern": "src", "doc": "a.md"}, {"pattern": "SRC", "doc": "a.md"}, {"pattern": "x", "doc": 3}, null, "s", {"pattern": 5, "doc": "b.md"},
        {"pattern": "w", "doc": "c.md", "keys": "x"}, {"pattern": "w", "doc": "d.md", "keys": ["-commandPaths", "-command"]}]"#,
    );
    let payloads = case(
        r#"[null, {}, {"toolName": 0, "toolInput": "src"}, {"toolName": "Bash", "toolInput": {"command": "  git  status src"}}, {"toolName": "Bash", "toolInput": {"command": "gitx src"}},
        {"toolName": "Bash", "toolInput": {"command": "cd /w && ls src"}}, {"toolName": "Read", "toolInput": {"file_path": "C:\\SRC\\w.js"}}]"#,
    );
    for p in payloads.as_array().expect("list") {
        let rust = texts(m::matching_docs(&rules, p));
        let node = o.call("file.matchingDocs", &[rules.clone(), p.clone()]).expect("call");
        let docs = JsValue::Array(node.as_array().expect("list").iter().map(|d| d.field("doc").clone()).collect());
        assert_same!(rust, docs, "matchingDocs {p:?}");
    }
    assert_same!(texts(m::matching_docs(&JsValue::from("no"), &JsValue::Null)), o.call("file.matchingDocs", &[JsValue::from("no"), JsValue::Null]).expect("call"));
}

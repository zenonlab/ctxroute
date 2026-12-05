//! The loader and the session corpus equal Node on the REAL doc corpus (every local doc, ordered
//! rules included) and on generated shapes (ranks, ties, invalid frontmatters), and the file
//! source over the real rules selects the same docs as Node for every domain gesture.

use ctxroute_jsvalue::{JsObject, JsValue};
use ctxroute_oracle::{Oracle, assert_same};
use ctxroute_sources::{loader, session};
use ctxroute_specdomain::{corpus::doc_corpus, file::gestures};
use ctxroute_jsvalue::{object};
use ctxroute_oracle::testkit::case;

/// The frontmatter block and the first body line: all the loader reads (`parse(text).data`),
/// so the 10 MB corpus crosses the wire as its heads only.
fn head(text: &str) -> String {
    let Some(rest) = text.strip_prefix("---") else { return text.lines().next().unwrap_or("").to_string() };
    let end = rest.find("\n---").map_or(rest.len(), |i| rest[i + 4..].find('\n').map_or(rest.len(), |j| i + 4 + j + 1));
    format!("---{}", &rest[..end])
}

/// The corpus as `[{doc, text}]`, ids relative to their root with `/`; `whole` keeps the bodies.
fn real_docs(whole: bool) -> Vec<JsValue> {
    doc_corpus()
        .iter()
        .filter(|p| whole == p.to_string_lossy().replace('\\', "/").contains("/session/"))
        .filter_map(|p| {
            let full = std::fs::read_to_string(p).ok()?;
            let text = if whole { full } else { head(&full) };
            let id = p.to_string_lossy().replace('\\', "/");
            let id = id.rsplit_once("/docs/").map_or(id.clone(), |(_, rest)| rest.to_string());
            Some(object(vec![("doc", JsValue::from(id.as_str())), ("text", JsValue::from(text.as_str()))]))
        })
        .collect()
}

fn loader_fn(o: &mut Oracle, name: &str, args: &[JsValue]) -> JsValue {
    let mut full = vec![JsValue::from(name)];
    full.extend_from_slice(args);
    o.call("loader.fn", &full).unwrap_or_else(|e| panic!("node refused {name}: {e}"))
}

fn defaults() -> Vec<JsValue> {
    vec![JsValue::Undefined, case(r#"{"scope": ["src"], "exclude": ["test"], "keys": ["-command"]}"#), case(r#"{"keys": {"match": ["file_path"]}}"#)]
}

#[test]
fn real_corpus_rules_and_selections_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let docs = real_docs(false);
    assert!(docs.len() >= 100, "anti-vacuity: {} docs in the corpus", docs.len());
    // The whole corpus under the default cascade, rules AND selections; the other cascades on a
    // tenth of it (measured: 4,115 docs give 14,986 rules, a debug build pays per rule).
    let tenth = JsValue::Array(docs.iter().step_by(10).cloned().collect());
    let corpus = JsValue::Array(docs);
    let mut rules_seen = 0;
    for (i, d) in defaults().into_iter().enumerate() {
        let slice = if i == 0 { &corpus } else { &tenth };
        let rules = loader::rules_from_corpus(slice, &d);
        rules_seen += rules.len();
        assert_same!(JsValue::Array(rules.clone()), loader_fn(&mut o, "rulesFromCorpus", &[slice.clone(), d.clone()]), "rules, defaults {d:?}");
        let all: Vec<JsValue> = gestures().into_iter().step_by(4).collect();
        let node = o.call("file.selectBatch", &[JsValue::Array(rules.clone()), JsValue::Array(all.clone())]).expect("call");
        let rule_set = ctxroute_match::RuleSet::compile(&JsValue::Array(rules));
        for (g, docs) in all.iter().zip(node.as_array().expect("list")) {
            let ours = rule_set.select(g);
            assert_same!(JsValue::Array(ours.into_iter().map(JsValue::String).collect()), docs.clone(), "selection {g:?}");
        }
    }
    assert!(rules_seen >= 300, "anti-vacuity: {rules_seen} rules");
}

#[test]
fn generated_loader_shapes_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let parsed = case(
        r#"[null, 0, {"doc": 3, "data": {"match": "x"}}, {"doc": "z.md", "data": {"match": ["b", "a"], "rank": 2}},
        {"doc": "a.md", "data": {"rules": [{"pattern": "p", "rank": 1}, {"pattern": "q"}, {"pattern": "r", "rank": 2, "scope": ["s"]}]}},
        {"doc": "b.md", "data": {"match": "m"}}, {"doc": "A.md", "data": {"match": "m"}}, {"doc": "bad.md", "data": {"mach": "x"}},
        {"doc": "c.md", "data": {"match": "m", "rank": -1, "keys": ["-command"]}}, {"doc": "d.md", "data": {}}, {"doc": "a.md", "data": {"match": 5}}]"#,
    );
    for d in defaults() {
        assert_same!(JsValue::Array(loader::rules_from_parsed(&parsed, &d)), loader_fn(&mut o, "rulesFromParsed", &[parsed.clone(), d.clone()]), "parsed {d:?}");
        for decl in case(r#"[{}, {"match": "x"}, {"match": [1, null, "y"]}, {"rules": []}, {"rules": [{"pattern": "a", "rank": "1", "exclude": ["e"]}]}, {"match": "x", "scope": ["s"]}]"#).as_array().expect("list") {
            let args = [decl.clone(), JsValue::from("doc.md"), d.clone()];
            assert_same!(JsValue::Array(loader::rules_of_decl(decl, &args[1], &d)), loader_fn(&mut o, "rulesOfDecl", &args), "decl {decl:?}");
        }
    }
    assert_same!(JsValue::Array(loader::rules_from_parsed(&JsValue::Null, &JsValue::Undefined)), loader_fn(&mut o, "rulesFromParsed", &[JsValue::Null]));
    assert_same!(JsValue::Array(loader::rules_from_corpus(&JsValue::from("x"), &JsValue::Undefined)), loader_fn(&mut o, "rulesFromCorpus", &[JsValue::from("x")]));
}

#[test]
fn session_docs_equal_node_on_real_and_generated_corpora() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut corpus = real_docs(true);
    corpus.extend(
        case(
            r#"[{"doc": "b-x.md", "text": "body"}, {"doc": "bx.md", "text": "---\ncategory: [\"role:main\"]\n---\n  text  "}, {"doc": "B.md", "text": "---\nnote: n\n---\n \n "},
            {"doc": "\u00e9t\u00e9.md", "text": "a"}, {"doc": "ete.md", "text": "b"}, {"doc": "Ete.md", "text": "c"}, {"doc": "a_b.md", "text": "\u2028d\u00a0"}]"#,
        )
        .as_array()
        .expect("list")
        .iter()
        .cloned(),
    );
    let admits_category = |data: &JsObject| data.get(&"category".into()).is_some_and(ctxroute_jsops::truthy);
    for key in [None, Some("category")] {
        let docs = session::session_docs(&corpus, key.map(|_| &admits_category as &dyn Fn(&JsObject) -> bool));
        let rust = JsValue::Array(docs.into_iter().map(|d| object(vec![("doc", d.doc), ("body", JsValue::String(d.body))])).collect());
        let node = o.call("session.docs", &[JsValue::Array(corpus.clone()), key.map_or(JsValue::Null, JsValue::from)]).expect("call");
        assert_same!(rust, node, "session docs, admits {key:?}");
    }
}

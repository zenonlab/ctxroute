//! `ctxroute-frontmatter` equals `src/frontmatter.js`: parse and the three validators on every
//! real doc of the corpus and on generated frontmatters (BOM, CRLF, blocks, lists, inline JSON,
//! grouped forms, duplicates, hostile keys), plus the registry, the forms and the constants.

mod common;

use common::{doc_corpus, texts};
use ctxroute_frontmatter as fm;
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_oracle::{Oracle, assert_same};
use ctxroute_jsvalue::object;
use ctxroute_oracle::testkit::case;

fn parsed_value(p: &fm::Parsed) -> JsValue {
    object(vec![("data", JsValue::Object(p.data.clone())), ("body", JsValue::String(p.body.clone())), ("hasFrontmatter", JsValue::Bool(p.has_frontmatter))])
}

/// Parse, then the three validators on the parsed data, all compared with Node.
fn check(o: &mut Oracle, text: &JsValue, label: &str) -> bool {
    let p = fm::parse(text);
    assert_same!(parsed_value(&p), o.call("fm.parse", std::slice::from_ref(text)).expect("call"), "parse {label}");
    let data = JsValue::Object(p.data.clone());
    let a = std::slice::from_ref(&data);
    assert_same!(texts(fm::validate(&p.data)), o.call("fm.validate", a).expect("call"), "validate {label}");
    assert_same!(texts(fm::validate_mcp(&p.data)), o.call("fm.validateMcp", a).expect("call"), "validateMcp {label}");
    assert_same!(texts(fm::validate_session(&p.data)), o.call("fm.validateSession", a).expect("call"), "validateSession {label}");
    assert_same!(JsValue::Array(fm::tool_list(&data)), o.call("fm.toolList", a).expect("call"), "toolList {label}");
    assert_same!(JsValue::Object(fm::pose_settings(&data)), o.call("fm.pose", a).expect("call"), "pose {label}");
    p.has_frontmatter
}

#[test]
fn every_real_doc_parses_and_validates_like_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let docs = doc_corpus();
    assert!(docs.len() >= 50, "anti-vacuity: only {} docs", docs.len());
    let mut with = 0;
    for path in &docs {
        let bytes = std::fs::read(path).expect("read doc");
        let text = JsValue::from(String::from_utf8_lossy(&bytes).as_ref());
        with += usize::from(check(&mut o, &text, &path.display().to_string()));
    }
    assert!(with * 2 > docs.len(), "anti-vacuity: {with} of {} docs carry a frontmatter", docs.len());
}

const VALUES: [&str; 33] = [
    "src/a.js", "[a, b]", "[ a , \"b\" , 'c', , 12, true ]", "[]", "[[\"x\"],[\"y\",\"z\"]]", "[[ \"x\" ]", "[[1]]", "[[\"a\"], []]", "\"quoted\"", "'single'",
    "\"", "12", "-0", "007", "1.5", "1.", "true", "false", "never", "smart", "dumb", "0", "3", "{\"gesture\": 40000}", "{\"scope\": [\"posted\"]}",
    "{\"session\": -1}", "[{\"pattern\":\"x\",\"scope\":[[\"a\"]],\"rank\":1,\"bad\":2}]", "[{\"pattern\":\"\"}, 3, []]", "{broken", "\u{a0}x\u{3000}",
    "{\"chars\": 20000, \"share\": \"5%\"}", "[{\"share\": \"60%\", \"enforce\": \"lock\"}]", "[{\"share\": \"20%\", \"mode\": \"bad\"}]",
];
const KEYS: [&str; 23] = [
    "match", "rules", "tool", "scope", "exclude", "keys", "rank", "mode", "threshold", "driftUnit", "enforce", "category", "response", "cost", "note",
    "gap", "tiers", "inject", "mcp", "mach", "__proto__", "constructor", "12",
];

#[test]
fn generated_frontmatters_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let mut cases = 0;
    for (i, key) in KEYS.iter().enumerate() {
        for (j, value) in VALUES.iter().enumerate() {
            let partner = KEYS[(i + j + 1) % KEYS.len()];
            let other = VALUES[(i * 7 + j) % VALUES.len()];
            let nl = if (i + j) % 3 == 0 { "\r\n" } else { "\n" };
            let bom = if j % 5 == 0 { "\u{feff}" } else { "" };
            let text = format!("{bom}--- {nl}{key}: {value}{nl}{partner} :{other}{nl}# comment{nl}{key}:  {other}{nl}---\t{nl}body {i}");
            check(&mut o, &JsValue::from(text.as_str()), &format!("{text:?}"));
            cases += 1;
        }
    }
    let blocks = [
        "---\nnote: |\n  line one\n\n    indented\n  last\n\nmatch: x\n---\nbody",
        "---\nnote: >-\n   folded\n   text  \nmatch: \"|\"\n---\n",
        "---\nnote: |\nmatch: x\n---",
        "---\nnote: |\n\t tab\n---",
        "---\n---\nbody",
        "---\r\nmatch: x\r\n---\r",
        "---\nmatch: x\n--- trailing\n---\nend",
        "nothing\n---\nmatch: x\n---",
        "\u{feff}---\nmatch: [a,b]\n---",
        "---\nmatch: x",
        "---\nmatch: x\n---   ",
        "---\nnote: |+\n  kept\n\nmatch: x\n---",
        "---\nnote: >+\n  a\n  b\n---",
        "---\nnote: |x\n  y\n---",
        "---\nnote: | \n  y\n---",
        "---\nnote: >-+\n  y\n---",
    ];
    for b in blocks {
        check(&mut o, &JsValue::from(b), &format!("{b:?}"));
        cases += 1;
    }
    check(&mut o, &JsValue::Number(3.0), "non-string");
    assert!(cases > 600, "anti-vacuity: {cases}");
}

/// Every check of `tiers_form_error`, in the oracle's order, through the real parse + validate.
#[test]
fn tier_and_gap_forms_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let tiers = [
        r#"[]"#, r#"{}"#, r#"3"#, r#"[3]"#, r#"[[]]"#, r#"[{}]"#, r#"[{"share": "0%"}]"#, r#"[{"share": "20%"}, {"share": "20.0%"}]"#,
        r#"[{"share": "20%", "tiers": []}]"#, r#"[{"share": "20%", "inject": "never"}]"#, r#"[{"share": "20%", "match": ["x"]}]"#,
        r#"[{"share": "20%", "mcp": ["x"]}]"#, r#"[{"share": "20%", "cost": {"gesture": 5}}]"#, r#"[{"share": "20%", "mode": "bad"}]"#,
        r#"[{"share": "20%", "threshold": 0}]"#, r#"[{"share": "20%", "gap": {}}]"#, r#"[{"share": "20%", "enforce": "lock"}]"#,
        r#"[{"share": "20%", "enforce": "LOCK"}]"#, r#"[{"share": "20%", "enforce": true, "driftUnit": "turn"}]"#,
        r#"[{"mode": "once", "share": "20%", "zz": 1, "tool": ["x"]}]"#, r#"[{"share": "60%", "gap": {"share": "10%"}}, {"share": "20%"}]"#,
        r#"[{"2": 1, "share": "20%", "mode": "once"}]"#,
    ];
    let gaps = [r#"{}"#, r#"{"chars": 0}"#, r#"{"share": "10%"}"#, r#"{"chars": 5, "x": 1}"#, r#"[1]"#];
    let tails = ["", "\nresponse: {\"scope\": [\"x\"]}", "\nenforce: \"lock\""];
    let mut cases = 0;
    for t in tiers {
        for tail in tails {
            check(&mut o, &JsValue::from(format!("---\nmatch: x\ntiers: {t}{tail}\n---\nbody").as_str()), t);
            cases += 1;
        }
    }
    for g in gaps {
        for tail in tails {
            check(&mut o, &JsValue::from(format!("---\nmatch: x\ngap: {g}{tail}\n---\nbody").as_str()), g);
            cases += 1;
        }
    }
    assert!(cases > 60, "anti-vacuity: {cases}");
}

#[test]
fn registry_forms_and_constants_equal_node() {
    let mut o = Oracle::spawn().expect("oracle");
    let sources = ["file", "mcp", "skill", "tool", "session"];
    let rust_registry = object(fm::REGISTRY
        .iter()
        .map(|s| {
            let global = s.global.map_or(JsValue::Null, |g| object(sources.iter().map(|src| (*src, g(src).map_or(JsValue::Null, JsValue::from))).collect()));
            let framework = object(s.framework.iter().map(|(k, v)| (*k, v.value())).collect());
            let at_start = s.at_start.map_or(JsValue::Bool(true), JsValue::from);
            (s.name, object(vec![("global", global), ("framework", framework), ("inlineJson", JsValue::Bool(s.inline_json)), ("atStart", at_start)]))
        })
        .collect());
    assert_same!(rust_registry, o.call("fm.registry", &[]).expect("call"), "settingRegistry");
    let words = |l: &[&str]| JsValue::Array(l.iter().map(|w| JsValue::from(*w)).collect());
    let constants = object(vec![
        ("MODES", words(&fm::MODES)), ("DRIFT_UNITS", words(&fm::DRIFT_UNITS)), ("TRIGGERS", words(&fm::TRIGGERS)), ("INJECT", words(&fm::INJECT)),
        ("RULE_KEYS", words(&fm::RULE_KEYS)), ("WILDCARD", fm::WILDCARD.into()), ("KEY_REMOVE", fm::KEY_REMOVE.into()), ("KEY_AXES", words(&fm::KEY_AXES)),
        ("operators", words(&fm::OPERATORS)),
    ]);
    assert_same!(constants, o.call("fm.constants", &[]).expect("call"), "constants");
    assert_same!(words(&fm::known_keys()), o.call("fm.knownKeys", &[]).expect("call"), "knownKeys");
    let domain = case(
        r#"[null, true, false, 0, 1, 2.5, -3, "", " ", "x", "dumb", "turn", "-", "- ", "-x", [], [""], ["a"], ["a", "-b"], ["-"], [1], [["a"]], [["a"], []],
        [["a"], "b"], {}, {"match": ["x"]}, {"match": []}, {"bad": ["x"]}, {"scope": ["a"], "exclude": ["-"]}, {"scope": ["s"]}, {"exclude": []},
        {"scope": [["a"],["b"]], "exclude": ["c"]}, {"scope": ["a"], "x": 1}, {"gesture": 40000}, {"session": 0}, {"gesture": "1"}, ["role:main"], "role:boss"]"#,
    );
    for v in domain.as_array().expect("list") {
        for name in fm::OPERATORS {
            let rust = fm::operator_form_error(name, v, "w").map_or(JsValue::Null, |e| JsValue::from(e.as_str()));
            assert_same!(rust, o.call("fm.form", &[JsValue::from(name), v.clone(), JsValue::from("w")]).expect("call"), "form {name} {v:?}");
        }
        for s in &fm::REGISTRY {
            assert_same!(fm::take_setting(s.name, v), o.call("fm.take", &[JsValue::from(s.name), v.clone()]).expect("call"), "take {} {v:?}", s.name);
        }
        assert_same!(texts(fm::is_rules_decl(v)), o.call("fm.isRulesDecl", std::slice::from_ref(v)).expect("call"), "rules {v:?}");
        assert_same!(JsValue::Bool(fm::is_match_decl(v)), o.call("fm.isMatchDecl", std::slice::from_ref(v)).expect("call"), "match {v:?}");
        assert_same!(JsValue::Object(fm::pose_settings(v)), o.call("fm.pose", std::slice::from_ref(v)).expect("call"), "pose {v:?}");
    }
    let _ = JsStr::new();
}

//! G16 seen red: a planted copy of every owned shape, renamed, outside its owner; a typed
//! exception that lets one through; a dead exception; the owners themselves stay green.

use ctxroute_gates::owners::{self, Exception, Kind, SHAPES};
use ctxroute_gates::workspace::{CrateSrc, SrcFile};

fn krate(files: &[(&str, &str)]) -> CrateSrc {
    CrateSrc {
        name: "planted".into(),
        manifest: "[package]\nname = \"planted\"\n".into(),
        files: files.iter().map(|(rel, text)| SrcFile { rel: rel.to_string(), text: text.to_string() }).collect(),
    }
}

/// One renamed copy per shape, as the ports wrote them before the owners existed.
const PLANTED: &str = "fn make(fields: Vec<(&str, JsValue)>) -> JsValue {\n    let mut o = JsObject::new();\n    fields.into_iter().for_each(|(k, v)| o.insert(k.into(), v));\n    JsValue::Object(o)\n}\nfn show(v: &JsValue) -> String {\n    stringify(v, Indent::None).unwrap_or_else(|| \"undefined\".into())\n}\nfn at<'a>(v: &'a JsValue, key: &str) -> &'a JsValue {\n    v.get(key).unwrap_or(&JsValue::Undefined)\n}\nfn at_owned(v: &JsValue, key: &str) -> JsValue {\n    v.get(key).cloned().unwrap_or(JsValue::Undefined)\n}\nfn dom(text: &str) -> JsValue {\n    if text == \"~\" { JsValue::Undefined } else { parse(&JsStr::from(text)).unwrap() }\n}\nfn floor(count: usize, min: usize) {\n    assert!(count >= min, \"suspicious domain: {count} distinct answers, floor {min}\");\n}\nfn list(v: &JsValue) -> &[JsValue] {\n    v.as_array().unwrap_or(&[])\n}\nfn words(names: &[JsStr]) -> JsValue {\n    JsValue::Array(names.iter().cloned().map(JsValue::String).collect())\n}\nfn maybe(n: Option<f64>) -> JsValue {\n    n.map_or(JsValue::Null, JsValue::Number)\n}\nfn copy(v: &JsValue) -> JsObject {\n    v.as_object().cloned().unwrap_or_default()\n}\n";

#[test]
fn every_renamed_copy_is_red() {
    let r = owners::check_with(&[krate(&[("crates/x/tests/t.rs", PLANTED)])], &[]);
    assert!(!r.passed());
    // Derived from SHAPES: a shape added tomorrow without a planted copy here is red.
    for shape in SHAPES.iter().map(|s| s.name) {
        assert!(r.violations.iter().any(|v| v.contains(&format!("`{shape}`"))), "{shape} not caught: {:?}", r.violations);
    }
    assert_eq!(r.violations.len(), SHAPES.len(), "{:?}", r.violations);
}

#[test]
fn a_comment_or_a_doc_line_is_not_a_copy() {
    let text = "//! The Judge keeps distinct answers per function.\n/// `stringify(v)` or \"undefined\".\nfn ok() {}\n";
    assert!(owners::check_with(&[krate(&[("crates/x/src/a.rs", text)])], &[]).passed());
}

#[test]
fn the_owners_are_green() {
    // Each owner may hold its own shapes; a shape owned elsewhere is still a copy there.
    for s in SHAPES {
        let r = owners::check_with(&[krate(&[(s.owner, PLANTED)])], &[]);
        let own: Vec<_> = r.violations.iter().filter(|v| v.contains(&format!("`{}`", s.name))).collect();
        assert!(own.is_empty(), "{} flagged in its own owner: {own:?}", s.name);
        assert!(!r.passed(), "{}: the other owner's shapes must stay red", s.owner);
    }
}

#[test]
fn a_typed_exception_passes_and_a_dead_one_is_red() {
    let spread = "fn spread(base: &JsObject, fields: Vec<(&str, JsValue)>) -> JsValue {\n    let mut o = base.clone();\n    fields.into_iter().for_each(|(k, v)| o.insert(k.into(), v));\n    JsValue::Object(o)\n}\n";
    let live = [Exception { file: "crates/x/src/js.rs", shape: "object", kind: Kind::Spread, reason: "spread" }];
    assert!(owners::check_with(&[krate(&[("crates/x/src/js.rs", spread)])], &live).passed());
    let dead = [Exception { file: "crates/x/src/gone.rs", shape: "object", kind: Kind::Spread, reason: "spread" }];
    let r = owners::check_with(&[krate(&[("crates/x/src/js.rs", "fn ok() {}\n")])], &dead);
    assert!(r.violations.iter().any(|v| v.contains("dead Spread exception")), "{:?}", r.violations);
}

#[test]
fn the_declared_exceptions_are_all_live_in_this_workspace() {
    // A shipped exception whose file no longer exists would pass `check` silently forever.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for e in owners::EXCEPTIONS {
        assert!(root.join(e.file).is_file(), "exception names a missing file: {}", e.file);
    }
}

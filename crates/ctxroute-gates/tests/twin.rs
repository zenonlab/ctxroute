//! G18 seen red: a model that copies its judge, a model that reads an engine crate, a model that
//! judges nothing, no model at all; green on a rewrite, on shared imports, comments and literals.
//! G19 seen red: a library without `doctest = false`; a binary-only crate is not examined.

use ctxroute_gates::deps;
use ctxroute_gates::twin::{self, MIN_RUN};
use ctxroute_gates::workspace::{CrateSrc, SrcFile};

fn krate(name: &str, manifest: &str, files: &[(&str, &str)]) -> CrateSrc {
    CrateSrc {
        name: name.into(),
        manifest: format!("[package]\nname = \"{name}\"\n{manifest}"),
        files: files.iter().map(|(rel, text)| SrcFile { rel: rel.to_string(), text: text.to_string() }).collect(),
    }
}

const ENGINE: &str = "pub fn decide(handed: &[u8], refusing: &[u8]) -> &'static str {\n    if handed.is_empty() { return \"none\"; }\n    if refusing.is_empty() { \"allow\" } else { \"deny\" }\n}\n";

/// The same decision in the model's own words: shorter runs than MIN_RUN only.
const REWRITE: &str = "pub fn judge(given: usize, refused: usize) -> String {\n    match (given, refused) { (0, _) => \"none\", (_, 0) => \"allow\", _ => \"deny\" }.to_string()\n}\n";

fn pair(model_src: &str, model_deps: &str) -> Vec<CrateSrc> {
    vec![
        krate("x-spec", model_deps, &[("crates/x-spec/src/lib.rs", model_src)]),
        krate("x-engine", "[dev-dependencies]\nx-spec = { path = \"../x-spec\" }\n", &[("crates/x-engine/src/lib.rs", ENGINE)]),
    ]
}

#[test]
fn a_copied_engine_is_red_and_a_rewrite_is_green() {
    let r = twin::check(&pair(ENGINE, ""));
    assert!(r.violations.iter().any(|v| v.contains(&format!("shares {MIN_RUN} tokens"))), "{:?}", r.violations);
    let ok = twin::check(&pair(REWRITE, "[dependencies]\nctxroute-jsvalue = { path = \"../ctxroute-jsvalue\" }\n"));
    assert!(ok.passed(), "{:?}", ok.violations);
    assert_eq!(ok.examined, 1, "anti-vacuity: one pair examined");
}

#[test]
fn imports_comments_and_literals_are_not_shared_code() {
    let noise = "use ctxroute_jsvalue::{JsValue, JsObject, JsStr, stringify, parse, Indent};\n// let mut next = JsObject::new(); let mut copy = base.clone(); next.insert(key, value);\nconst S: &str = \"let mut next = JsObject::new(); let mut copy = base.clone(); next.insert(key, value);\";\n";
    let mut crates = pair(&format!("{noise}{REWRITE}"), "");
    crates[1].files[0].text = format!("{noise}{ENGINE}");
    let r = twin::check(&crates);
    assert!(r.passed(), "{:?}", r.violations);
}

#[test]
fn a_model_reading_an_engine_crate_is_red() {
    let r = twin::check(&pair(REWRITE, "[dependencies]\nx-engine = { path = \"../x-engine\" }\n"));
    assert!(r.violations.iter().any(|v| v.contains("depends on x-engine")), "{:?}", r.violations);
}

#[test]
fn a_model_judging_nothing_and_no_model_at_all_are_red() {
    let alone = twin::check(&[krate("x-spec", "", &[("crates/x-spec/src/lib.rs", REWRITE)])]);
    assert!(alone.violations.iter().any(|v| v.contains("judges no crate")), "{:?}", alone.violations);
    let none = twin::check(&[krate("x-engine", "", &[("crates/x-engine/src/lib.rs", ENGINE)])]);
    assert!(none.violations.iter().any(|v| v.contains("derivation is broken")), "{:?}", none.violations);
}

#[test]
fn the_longest_run_is_found_by_bisection_like_brute_force() {
    let (a, b) = (twin::tokens(ENGINE), twin::tokens(REWRITE));
    let brute = (1..=a.len()).rev().find(|&n| twin::shared_run(&a, &b, n).is_some()).unwrap_or(0);
    assert_eq!(twin::longest_shared(&a, &b), brute);
    assert_eq!(twin::longest_shared(&a, &a), a.len(), "a text shares all of itself");
}

#[test]
fn g19_a_library_without_doctest_false_is_red() {
    let lib = [("crates/a/src/lib.rs", "pub fn f() {}\n")];
    let red = deps::check_doctest(&[krate("a", "", &lib)]);
    assert!(red.violations.iter().any(|v| v.contains("crate a")), "{:?}", red.violations);
    let green = deps::check_doctest(&[krate("a", "[lib]\ndoctest = false # no doc test\n", &lib)]);
    assert!(green.passed() && green.examined == 1, "{:?}", green.violations);
    let bin = deps::check_doctest(&[krate("b", "", &[("crates/b/src/main.rs", "fn main() {}\n")])]);
    assert!(bin.violations.is_empty() && bin.examined == 0, "a binary has no doc-test pass");
}

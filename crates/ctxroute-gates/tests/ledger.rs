//! G9 seen RED on a malformed, duplicated, unproven or incomplete ledger; green on a sound one.

use ctxroute_gates::ledger::check;
use ctxroute_gates::workspace::SrcFile;

fn rust(text: &str) -> Vec<SrcFile> {
    vec![SrcFile { rel: "crates/x/tests/diff.rs".into(), text: text.into() }]
}

fn none() -> Vec<String> {
    Vec::new()
}

const OK: &str = "# header\nsrc/a.js\ttodo\tctxroute-match (the file source)\nsrc/b.js\tported\tb_matches_node\nsrc/c.js\tnot-ported\tjudges the JS tree only; replaced by gate G8\n";

#[test]
fn g9_green_on_a_sound_ledger_and_complete_node_set() {
    let tests = rust("#[test]\nfn b_matches_node() {}\n");
    let node = vec!["src/a.js".to_string(), "src/b.js".to_string(), "src/c.js".to_string()];
    let r = check(Some(OK), &tests, &none(), Some(&node));
    assert!(r.passed(), "{}", r.render());
    assert!(check(Some(OK), &tests, &none(), None).render().contains("unknown"));
}

#[test]
fn g9_red_on_every_broken_promise() {
    let tests = rust("#[test]\nfn b_matches_node() {}\n");
    assert!(!check(Some(OK), &rust("fn b_matches_node() {}\n"), &none(), None).passed(), "ported without a test");
    let kept = "service/u.service\tkeep\tExecStart re-pointed to the binary\n";
    assert!(!check(Some(kept), &tests, &none(), None).passed(), "a kept file the Rust tree does not hold");
    assert!(check(Some(kept), &tests, &["service/u.service".to_string()], None).passed(), "the same file, held");
    assert!(!check(Some(&format!("{OK}src/a.js\tkeep\tstays as it is, data only\n")), &tests, &none(), None).passed(), "duplicate");
    assert!(!check(Some("src/a.js\tmaybe\tsomething long enough here\n"), &tests, &none(), None).passed(), "unknown status");
    assert!(!check(Some("src/a.js\tnot-ported\tlater\n"), &tests, &none(), None).passed(), "reason too short");
    assert!(!check(Some("src/a.js only one column\n"), &tests, &none(), None).passed(), "malformed");
    assert!(!check(Some("src/a.js\ttodo\tsomewhere later, no crate named\n"), &tests, &none(), None).passed(), "todo without crate");
    assert!(!check(Some("src/a.js\tkeep\t \n"), &tests, &none(), None).passed(), "keep saying nothing");
    let node = vec!["src/a.js".to_string(), "src/b.js".to_string(), "src/c.js".to_string(), "src/d.js".to_string()];
    assert!(!check(Some(OK), &tests, &none(), Some(&node)).passed(), "a Node file without a line");
    assert!(!check(Some(OK), &tests, &none(), Some(&node[..2])).passed(), "a line for a file Node no longer has");
    assert!(!check(None, &tests, &none(), None).passed());
}

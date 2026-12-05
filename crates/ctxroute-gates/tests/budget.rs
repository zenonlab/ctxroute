//! G8 seen RED on undeclared, stale, dead and malformed entries; green when counts match.

use ctxroute_gates::budget::{check, measure};
use ctxroute_gates::lexer::scan;
use ctxroute_gates::workspace::{CrateSrc, SrcFile};

fn krate(text: &str) -> Vec<CrateSrc> {
    vec![CrateSrc {
        name: "a".into(),
        manifest: String::new(),
        files: vec![SrcFile { rel: "a.rs".into(), text: text.into() }],
    }]
}

#[test]
fn g8_counts_time_space_and_nested_loops_only() {
    let src = "use std::time::Instant;\nfn f(v: &[u8]) {\n  std::fs::write(\"x\", v).ok();\n  for a in v { for b in v.iter().map(|x| { x }) { let _ = (a, b); } }\n  while true { loop { break } }\n  for a in v { let _ = a; }\n}\nimpl Clone for S { fn clone(&self) -> S { S } }\n// sleep(Duration) in a comment\n";
    assert_eq!(measure(&scan(src).code), [1, 1, 2]);
}

#[test]
fn g8_red_on_undeclared_stale_dead_or_malformed() {
    let src = "fn f() { std::thread::sleep(std::time::Duration::ZERO); }\n";
    let ok = "time\ta.rs\t1\tbounded backoff of a remote peer\n";
    assert!(check(&krate(src), Some(ok)).passed());
    assert!(!check(&krate(src), Some("# nothing\n")).passed(), "undeclared");
    assert!(!check(&krate(src), Some("time\ta.rs\t2\tbounded backoff of a remote peer\n")).passed(), "stale");
    let dead = format!("{ok}space\tgone.rs\t1\twrites a cache file somewhere\n");
    assert!(!check(&krate(src), Some(&dead)).passed(), "dead");
    assert!(!check(&krate(src), Some("time\ta.rs\t1\tshort\n")).passed(), "reason too short");
    let nested = "fn f(v: &[u8]) { for a in v { for b in v { let _ = (a, b); } } }\n";
    assert!(!check(&krate(nested), Some("loop\ta.rs\t1\tpairs of a small fixed list\n")).passed(), "class missing");
    assert!(check(&krate(nested), Some("loop\ta.rs\t1\tO(N): v has at most two items\n")).passed());
    assert!(!check(&krate(src), None).passed());
}

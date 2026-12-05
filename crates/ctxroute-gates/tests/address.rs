//! G10 seen RED on an address written twice and on an owner the detector cannot see, green on
//! a clean tree; and the literal extractor aligned with the scanner.

use ctxroute_gates::address::{Owner, check, literals, owners};
use ctxroute_gates::workspace::{CrateSrc, SrcFile};

fn krate(files: &[(&str, &str)]) -> CrateSrc {
    CrateSrc {
        name: "k".into(),
        manifest: "[package]\nname = \"k\"\n".into(),
        files: files.iter().map(|(rel, text)| SrcFile { rel: (*rel).into(), text: (*text).into() }).collect(),
    }
}

const OWNER: &str = "pub const R: &str = \"/zz-route\";\n";

fn owner() -> Vec<Owner> {
    vec![Owner { file: "o.rs", addresses: vec!["/zz-route"] }]
}

#[test]
fn literals_follow_the_scanner() {
    let src = "// \"/zz-route\" in a comment\nlet a = \"x\\\"y\";\nlet b = r#\"/p\"q\"#;\nlet c = '\"';\n";
    let got: Vec<(usize, String)> = literals(src);
    assert_eq!(got, vec![(2, "x\\\"y".to_string()), (3, "/p\"q".to_string())]);
}

#[test]
fn g10_red_on_a_second_writing_green_on_a_reader() {
    let clean = krate(&[("o.rs", OWNER), ("user.rs", "let u = format!(\"{}?frame=1\", R);\n// /zz-route in prose is fine\n")]);
    assert!(check(&[clean], &owner()).passed());
    for copy in ["\"/zz-route\"", "\"http://h:1/zz-route?frame=2\"", "\"/zz-route/x\"", "r\"/zz-route\""] {
        let bad = krate(&[("o.rs", OWNER), ("user.rs", &format!("let u = {copy};\n"))]);
        let r = check(&[bad], &owner());
        assert!(!r.passed(), "{copy} must be red");
    }
    let not_an_address = krate(&[("o.rs", OWNER), ("user.rs", "let u = \"/zz-routes\"; let v = \"x/zz-route.md\";\n")]);
    assert!(check(&[not_an_address], &owner()).passed());
}

#[test]
fn g10_red_when_the_owner_is_blind_or_missing() {
    let blind = krate(&[("o.rs", "pub const R: &str = \"/other\";\n")]);
    assert!(!check(&[blind], &owner()).passed());
    assert!(!check(&[krate(&[("x.rs", OWNER)])], &owner()).passed());
}

#[test]
fn the_real_owners_are_derived_and_non_empty() {
    let o = owners();
    assert!(o.iter().map(|x| x.addresses.len()).sum::<usize>() >= 5, "anti-vacuity");
}

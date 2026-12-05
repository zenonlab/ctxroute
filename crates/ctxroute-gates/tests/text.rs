//! G5 and G6 seen RED on sabotaged text and green on clean text. Sabotage values are assembled
//! at run time so this file itself stays clean for the gates.

use ctxroute_gates::text;
use ctxroute_gates::workspace::SrcFile;

fn file(text: &str) -> Vec<SrcFile> {
    vec![SrcFile { rel: "a.md".to_string(), text: text.to_string() }]
}

#[test]
fn g5_red_on_em_dash_and_non_ascii() {
    assert!(text::check_ascii(&file("plain ASCII - fine\n")).passed());
    assert!(!text::check_ascii(&file(&format!("a {} b\n", '\u{2014}'))).passed());
    assert!(!text::check_ascii(&file(&format!("caf{}\n", '\u{e9}'))).passed());
    assert!(!text::check_ascii(&[]).passed(), "examined nothing must be red");
}

#[test]
fn g6_red_on_ip_and_account_path() {
    let clean = "see 127.0.0.1, 192.0.2.7, C:\\Users\\<name>, /home/runner, v1.2.3\n";
    assert!(text::check_personal_with(&file(clean), &[]).passed());
    let ip = ["10", "1", "2", "3"].join(".");
    let win = ["C:", "Users", "alice", "x"].join("\\");
    let unix = ["", "home", "alice", "x"].join("/");
    for bad in [ip, win, unix] {
        assert!(!text::check_personal_with(&file(&bad), &[]).passed(), "{bad} must be red");
    }
    // E-mails and private words are the shared gates' (`assay gates`), never judged twice.
    let email = ["alice", "corp.io"].join("@");
    assert!(text::check_personal_with(&file(&email), &[]).passed(), "an e-mail is judged by assay gates");
    assert!(!text::check_personal(&[]).passed(), "examined nothing must be red");
}

#[test]
fn g6_typed_ip_exception_passes_only_its_addresses_and_dies_red() {
    use text::{IpException, IpKind};
    let probe = ["10", "0", "0", "1"].join(".");
    let other = ["10", "0", "0", "2"].join(".");
    let declared = [IpException { file: "a.md", kind: IpKind::RangeBoundary, addresses: &[[10, 0, 0, 1]], reason: "boundary" }];
    assert!(text::check_personal_with(&file(&probe), &declared).passed());
    let r = text::check_personal_with(&file(&format!("{probe} {other}")), &declared);
    assert!(r.violations.iter().any(|v| v.contains(&other)), "an undeclared address in the same file stays red: {:?}", r.violations);
    let r = text::check_personal_with(&file("no address here"), &declared);
    assert!(r.violations.iter().any(|v| v.contains("dead RangeBoundary")), "{:?}", r.violations);
    let elsewhere = [IpException { file: "b.md", kind: IpKind::RangeBoundary, addresses: &[[10, 0, 0, 1]], reason: "boundary" }];
    assert!(!text::check_personal_with(&file(&probe), &elsewhere).passed(), "an exception covers its own file only");
}

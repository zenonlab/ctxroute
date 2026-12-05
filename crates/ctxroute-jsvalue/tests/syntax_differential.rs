//! `syntax_message` against V8's `JSON.parse` (decision D41), message for message: the measured
//! cases (every refusal template, the token kinds, the context cuts at their boundaries, line
//! counting with `\r\n`, lone `\r` and `\n`, special sources, non-ASCII and surrogates), plus
//! every truncation and every single-unit deletion and insertion of a set of valid documents.
//! Also proves the parser and V8 agree on WHICH texts are refused.
//! Needs `node` on the PATH; without it the test fails (a differential that cannot run is not green).

use std::io::Write;
use std::process::{Command, Stdio};

use ctxroute_jsvalue::{JsStr, JsValue, parse, quote, syntax_message};

const NODE: &str = "let s='';process.stdin.setEncoding('utf8');process.stdin.on('data',c=>s+=c);process.stdin.on('end',()=>{\
    const out=JSON.parse(s).map(t=>{try{JSON.parse(t);return null}catch(e){return e.message}});process.stdout.write(JSON.stringify(out))})";

fn units(s: &str) -> JsStr {
    JsStr::from(s)
}

fn cases() -> Vec<JsStr> {
    let b = "\\";
    let mut fixed: Vec<String> = vec![
        "", " ", "not json", "x", "{", "{\"a\"", "{\"a\":", "{\"a\":1", "{\"a\":1,", "{a:1}", "{'a':1}", "{\"a\" 1}", "{\"a\":1 \"b\":2}", "[", "[1", "[1,", "[1 2]",
        "\"abc", "\"a\u{1}b\"", "-", "-a", "1e", "1e+", "1.", "1.e3", "01", "1 2", "{} x", "tru", "truex", "nul", "undefined", "NaN", "Infinity",
        "[object Object]", "{\"a\":tru}", "]", "}", ",", ":", "\"a", "\u{feff}{}", "\n\n {\n\"a\":\n}", "[1,]", "{\"a\":1,}", "1e5x", "+1", ".5",
        "\u{e9}", "{\"a\":\"\u{e9}\" \u{e9}}", "\u{1f600}", "tr1", "t\"", "tx", "[\"a\" \"b\"]", "{\"a\":}", "{\r\n\"a\"\r\n}", "{\r\"a\"\r}",
        "{\n\n\r\n\"a\" x}", "\t\t{ x", "-0", "-01", "0.5e", "0.5e-", "1E+5", "{\"a\":1}\"x\"", " \u{a0} ", "{\"a\u{1}\":1}", "{\"a\":1}}", "[]]",
        "[1}", "{\"a\":1]", "[,1]", "{,}", "{\"a\",}", "nulx", "nul1", "fals\"", "falsee", "[tru]", "{\"a\":nul,}", "- 1", "--1", "0x10",
        "1.5.5", "\u{0}", "{\"\u{0}\":1}", "0-", "[1,2", "\r\n\r\n x", "\r", "{\"a\":\r\n\r1 2}",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    for esc in ["x", "u12", "u12zz", "u", "u00G0\"", "", "\u{e9}\"", "\u{1f600}\"", "u00e9"] {
        fixed.push(format!("\"{b}{esc}"));
        fixed.push(format!("\"{b}{esc}\""));
    }
    for n in [19usize, 20, 21, 22, 40] {
        for at in [0, 5, 9, 10, 11, n / 2, n.saturating_sub(11), n.saturating_sub(10), n.saturating_sub(9), n - 1] {
            let s: String = (0..n).map(|i| if i == at { 'x' } else if i == 0 { '[' } else if i % 2 == 1 { '1' } else { ',' }).collect();
            fixed.push(s);
        }
    }
    let mut out: Vec<JsStr> = fixed.iter().map(|s| units(s)).collect();
    out.push(JsStr::from_units(vec![0x22, 0x61, 0xD800, 0x22]));
    out.push(JsStr::from_units(vec![0xD800]));
    out.push(JsStr::from_units([vec![0x78; 9], vec![0xD83D, 0xDE00], vec![0x79; 20]].concat()));
    let docs = [
        "{\"a\":[1,-2.5e+3,true,false,null,\"s\\n\\u00e9\"],\"b\":{\"c\":{}},\"d\":[]}",
        "[{\"k\":\"v\"},0,-0.5,1E9,\"\\\"q\\\"\"]",
        "\r\n{\r\n  \"x\" : [ 1 , 2 ],\n  \"y\": \"\u{e9}\u{1f600}\"\r}\n",
    ];
    let inserts: [u16; 16] = [0x20, 0x0A, 0x22, 0x2C, 0x3A, 0x7B, 0x7D, 0x5B, 0x5D, 0x2D, 0x30, 0x31, 0x2E, 0x65, 0x5C, 0x78];
    for d in docs {
        let u = units(d).units().to_vec();
        for k in 0..=u.len() {
            out.push(JsStr::from_units(u[..k].to_vec()));
            if k < u.len() {
                out.push(JsStr::from_units([&u[..k], &u[k + 1..]].concat()));
            }
            for c in inserts {
                out.push(JsStr::from_units([&u[..k], &[c][..], &u[k..]].concat()));
            }
        }
    }
    out
}

#[test]
fn syntax_messages_equal_v8() {
    let cases = cases();
    let input = quote(&JsValue::texts(&cases));
    let mut child = Command::new("node").args(["-e", NODE]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("node must be on the PATH");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "node failed");
    let JsValue::Array(node) = parse(&JsStr::from(String::from_utf8(out.stdout).unwrap().as_str())).unwrap() else { panic!("an array") };
    assert_eq!(node.len(), cases.len(), "one answer per case");
    let (mut refused, mut diffs) = (0, Vec::new());
    for (text, want) in cases.iter().zip(&node) {
        let want = want.as_str().map(JsStr::to_utf8_lossy);
        let ours = syntax_message(text);
        assert_eq!(parse(text).is_err(), want.is_some(), "the parser and V8 disagree on accepting {text:?}");
        refused += usize::from(want.is_some());
        if ours != want {
            diffs.push(format!("{text:?}: node {want:?}, rust {ours:?}"));
        }
    }
    assert!(diffs.is_empty(), "{} of {} differ, first: {:#?}", diffs.len(), cases.len(), &diffs[..diffs.len().min(12)]);
    assert!(refused > 1900, "anti-vacuity: {refused} refusals compared (1,994 measured on 2026-11-26)");
}

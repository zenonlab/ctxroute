//! Differentials against Node over WHOLE domains (never samples):
//! - `toLowerCase` and `toUpperCase` of every code point and every lone surrogate;
//! - `trim` of every code unit (the whitespace set);
//! - Final_Sigma contexts;
//! - `encodeURIComponent` of every code point and every lone surrogate.
//! Needs `node` on the PATH; without it the test fails (a differential that cannot run is not green).

use ctxroute_jstext::{JsStr, is_js_whitespace};
use std::process::Command;

fn node(script: &str) -> String {
    let out = Command::new("node").args(["-e", script]).output().expect("node must be on the PATH");
    assert!(out.status.success(), "node failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("utf8")
}

fn hex(s: &JsStr) -> String {
    s.units().iter().map(|u| format!("{u:x}")).collect::<Vec<_>>().join(".")
}

/// Every code point (surrogate range included as lone units), in order.
fn every_point() -> impl Iterator<Item = u32> {
    0..=0x10FFFFu32
}

fn jsstr_of(cp: u32) -> JsStr {
    match char::from_u32(cp) {
        Some(c) => JsStr::from(c.to_string().as_str()),
        None => JsStr::from_units(vec![cp as u16]),
    }
}

#[test]
fn case_mapping_equals_node_on_every_code_point() {
    let script = "const h=s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i).toString(16)).join('.');\
        const o=[];for(let c=0;c<=0x10FFFF;c++){const s=String.fromCodePoint(c);o.push(h(s.toLowerCase())+' '+h(s.toUpperCase()))}\
        process.stdout.write(o.join('\\n'))";
    let text = node(script);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 0x110000, "anti-vacuity: one Node line per code point");
    let mut diffs = Vec::new();
    for (cp, line) in every_point().zip(&lines) {
        let s = jsstr_of(cp);
        let ours = format!("{} {}", hex(&s.to_lower_case()), hex(&s.to_upper_case()));
        if ours != *line {
            diffs.push(format!("U+{cp:04X}: node {line}, rust {ours}"));
        }
    }
    assert!(diffs.is_empty(), "{} code point(s) differ, first: {:?}", diffs.len(), &diffs[..diffs.len().min(15)]);
}

#[test]
fn whitespace_set_equals_node_on_every_code_unit() {
    let text = node("const o=[];for(let u=0;u<=0xFFFF;u++)if(String.fromCharCode(u).trim()==='')o.push(u);process.stdout.write(o.join(','))");
    let node_set: Vec<u16> = text.split(',').map(|n| n.parse().expect("number")).collect();
    let ours: Vec<u16> = (0..=0xFFFFu16).filter(|u| is_js_whitespace(*u)).collect();
    assert!(node_set.len() >= 20, "anti-vacuity");
    assert_eq!(ours, node_set);
}

#[test]
fn trims_and_blank_equal_node() {
    let cases = ["", " ", "\u{feff}\t\n", "a", " a", "a ", " a b ", "\u{3000}x\u{2028}", "x\u{85}", "  \u{a0}", "ab"];
    let list = cases.iter().map(|c| format!("{c:?}")).collect::<Vec<_>>().join(",");
    let script = format!("const h=s=>Array.from({{length:s.length}},(_,i)=>s.charCodeAt(i).toString(16)).join('.');process.stdout.write([{list}].map(s=>[h(s.trim()),h(s.trimStart()),h(s.trimEnd()),s.trim()===''].join('|')).join('\\n'))");
    let text = node(&script);
    let lines: Vec<&str> = text.split('\n').collect();
    assert_eq!(lines.len(), cases.len(), "anti-vacuity: one line per case");
    let h = |s: &JsStr| s.units().iter().map(|u| format!("{u:x}")).collect::<Vec<_>>().join(".");
    for (c, want) in cases.iter().zip(lines) {
        let s = JsStr::from(*c);
        let got = format!("{}|{}|{}|{}", h(&s.trim()), h(&s.trim_start()), h(&s.trim_end()), s.is_blank());
        assert_eq!(got, want, "case {c:?}");
    }
}

#[test]
fn final_sigma_equals_node() {
    let cases = ["\u{03A3}", "A\u{03A3}", "A\u{03A3} B", "A\u{03A3}B", "A.\u{03A3}", "A\u{03A3}.", "A\u{03A3}'B", "\u{03A3}A", "1\u{03A3}", "A\u{0301}\u{03A3}", "\u{039F}\u{0394}\u{03A5}\u{03A3}\u{03A3}\u{0395}\u{03A5}\u{03A3}"];
    let list = cases.iter().map(|c| format!("{c:?}")).collect::<Vec<_>>().join(",");
    let script = format!("const h=s=>Array.from({{length:s.length}},(_,i)=>s.charCodeAt(i).toString(16)).join('.');process.stdout.write([{list}].map(s=>h(s.toLowerCase())).join('\\n'))");
    let text = node(&script);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), cases.len());
    for (c, want) in cases.iter().zip(lines) {
        assert_eq!(hex(&JsStr::from(*c).to_lower_case()), want, "case {c:?}");
    }
}

#[test]
fn encode_uri_component_equals_node_on_every_code_point() {
    let script = "const o=[];for(let c=0;c<=0x10FFFF;c++){let r;try{r=encodeURIComponent(String.fromCodePoint(c))}catch(e){r='!'+e.name}o.push(r)}\
        process.stdout.write(o.join('\\n'))";
    let text = node(script);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 0x110000, "anti-vacuity: one Node line per code point");
    let mut diffs = Vec::new();
    for (cp, line) in every_point().zip(&lines) {
        let ours = ctxroute_jstext::encode_uri_component(&jsstr_of(cp)).map_or_else(|_| "!URIError".to_string(), |s| s.to_utf8_lossy());
        if ours != *line {
            diffs.push(format!("U+{cp:04X}: node {line}, rust {ours}"));
        }
    }
    assert!(diffs.is_empty(), "{} code point(s) differ, first: {:?}", diffs.len(), &diffs[..diffs.len().min(15)]);
}

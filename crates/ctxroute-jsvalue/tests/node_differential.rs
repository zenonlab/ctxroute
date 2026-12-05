//! Differentials against Node:
//! - `String(x)` for 200,000 pseudo-random doubles (raw bit patterns) plus the edge values;
//! - `JSON.stringify(JSON.parse(t))` and `JSON.stringify(JSON.parse(t), null, 2)` for every JSON
//!   file of the Node repository (CTXROUTE_NODE_ORACLE) and for the generated edge texts,
//!   refusals included (a text Node refuses must be refused here too).
//! Needs `node` on the PATH; without it the tests fail (a differential that cannot run is not green).

use ctxroute_jsvalue::{Indent, JsStr, number_to_string, parse, stringify};
use std::io::Write;
use std::process::{Command, Stdio};

fn node(script: &str, input: &str) -> String {
    let mut child = Command::new("node")
        .args(["-e", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("node must be on the PATH");
    child.stdin.take().expect("stdin").write_all(input.as_bytes()).expect("write");
    let out = child.wait_with_output().expect("node output");
    assert!(out.status.success(), "node failed");
    String::from_utf8(out.stdout).expect("utf8")
}

const READ_ALL: &str = "let b='';process.stdin.setEncoding('utf8');process.stdin.on('data',d=>b+=d);process.stdin.on('end',()=>main(b));";

fn bits() -> Vec<u64> {
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    let mut v: Vec<u64> = (0..200_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        })
        .filter(|b| f64::from_bits(*b).is_finite())
        .collect();
    let edges = [0.0, -0.0, 1.0, -1.0, 0.1, 1e21, 1e20, 123_456_789_012_345_680_000.0, 1e-6, 1e-7, 1.5e-7, 5e-324, f64::MAX, f64::MIN_POSITIVE, 2f64.powi(53), 100.0, 1.25, f64::NAN, f64::INFINITY, -f64::INFINITY];
    v.extend(edges.iter().map(|f| f.to_bits()));
    v
}

#[test]
fn number_to_string_equals_node_on_200000_doubles() {
    let input: Vec<String> = bits().iter().map(|b| format!("{b:016x}")).collect();
    let script = format!("{READ_ALL}function main(t){{const v=new DataView(new ArrayBuffer(8));process.stdout.write(t.split('\\n').map(h=>{{v.setBigUint64(0,BigInt('0x'+h));return String(v.getFloat64(0))}}).join('\\n'))}}");
    let out = node(&script, &input.join("\n"));
    let lines: Vec<&str> = out.split('\n').collect();
    assert_eq!(lines.len(), input.len(), "anti-vacuity");
    let diffs: Vec<String> = bits()
        .iter()
        .zip(&lines)
        .filter(|(b, want)| number_to_string(f64::from_bits(**b)) != **want)
        .map(|(b, want)| format!("{b:016x}: node {want} rust {}", number_to_string(f64::from_bits(*b))))
        .collect();
    assert!(diffs.is_empty(), "{} differ, first: {:?}", diffs.len(), &diffs[..diffs.len().min(10)]);
}

fn edge_texts() -> Vec<String> {
    let mut t: Vec<String> = [
        r#"{"b":1,"2":2,"a":3,"1":4,"01":5,"4294967295":6,"4294967294":7,"-1":8}"#,
        "[-0, 1e21, 1e-7, 123456789012345678901, 0.1, 5e-324, 1.7976931348623157e308, 1E400, -1e-400]",
        r#""\ud800x\udc00 \u0000\u001f\u007f\u2028 \/ \b\f\n\r\t""#,
        r#"{"a":1,"a":2,"b":3,"a":{"x":[]}}"#,
        " \t\n\r [ { } , [ ] , { \"k\" : null } ] ",
        "true", "null", "\"\"", "0", "-0.0e+0", "[1,]", r#"{"a" 1}"#, "01", "1.", "\"\\x\"", "tru", "", "[", "{\"a\":1,}", "\u{feff}{}", "[1] x", "\"\u{3}\"", "[1,2",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    t.push(format!("{}1{}", "[".repeat(1000), "]".repeat(1000)));
    t.push(format!("{}{}", "{\"k\":".repeat(500), format!("0{}", "}".repeat(500))));
    t
}

/// Local real data, never committed (personal): CTXROUTE_JSON_CORPUS lists files separated by
/// the OS path separator; a `.jsonl` file (harness transcripts) gives one text per line, capped.
const JSONL_LINES_MAX: usize = 4000;

fn local_corpus() -> Vec<String> {
    let Some(list) = std::env::var_os("CTXROUTE_JSON_CORPUS") else { return Vec::new() };
    let mut texts = Vec::new();
    for path in std::env::split_paths(&list) {
        let text = std::fs::read_to_string(&path).expect("CTXROUTE_JSON_CORPUS names an unreadable file");
        if path.extension().is_some_and(|e| e == "jsonl") {
            texts.extend(text.lines().filter(|l| !l.is_empty()).take(JSONL_LINES_MAX).map(String::from));
        } else {
            texts.push(text);
        }
    }
    texts
}

fn corpus() -> Vec<String> {
    let repo = std::env::var("CTXROUTE_NODE_ORACLE").expect("CTXROUTE_NODE_ORACLE must name the Node repository (absolute path)");
    let out = Command::new("git").args(["-C", &repo, "ls-files", "*.json"]).output().expect("git");
    let mut texts: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|f| std::fs::read_to_string(std::path::Path::new(&repo).join(f)).ok())
        .collect();
    texts.extend(local_corpus());
    texts
}

#[test]
fn json_round_trip_equals_node_on_the_node_corpus_and_edge_texts() {
    let mut texts = edge_texts();
    let corpus = corpus();
    assert!(corpus.len() >= 20, "anti-vacuity: the Node repository has JSON files");
    texts.extend(corpus);
    let script = format!("{READ_ALL}function main(t){{process.stdout.write(t.split('\\u0001').map(s=>{{try{{const v=JSON.parse(s);return JSON.stringify(v)+'\\u0002'+JSON.stringify(v,null,2)}}catch(e){{return 'E'}}}}).join('\\u0001'))}}");
    let out = node(&script, &texts.join("\u{1}"));
    let answers: Vec<&str> = out.split('\u{1}').collect();
    assert_eq!(answers.len(), texts.len(), "anti-vacuity");
    let mut diffs = Vec::new();
    for (text, want) in texts.iter().zip(answers) {
        let ours = match parse(&JsStr::from(text.as_str())) {
            Err(_) => "E".to_string(),
            Ok(v) => format!("{}\u{2}{}", stringify(&v, Indent::None).unwrap_or_default(), stringify(&v, Indent::Spaces(2)).unwrap_or_default()),
        };
        if ours != want {
            diffs.push(format!("text {:?}: node {:?} rust {:?}", &text[..text.len().min(60)], &want[..want.len().min(80)], &ours[..ours.len().min(80)]));
        }
    }
    assert!(diffs.is_empty(), "{} differ, first: {:?}", diffs.len(), &diffs[..diffs.len().min(8)]);
}

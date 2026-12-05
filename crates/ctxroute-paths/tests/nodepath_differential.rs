//! Node's path module equals ours on both rules: every ordered pair of a domain of path atoms
//! (drive letters, drive-relative paths, UNC and device roots, reserved device names, dot
//! segments, repeated and mixed separators, non-ASCII) through `join`, `normalize` and
//! `resolve` (with Node's own working directory and per-drive variables).

use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_oracle::testkit::{Judge, case};
use ctxroute_paths::nodepath;

const ATOMS: [&str; 33] = [
    "", ".", "..", "a", "b/c", "a\\b", "/", "\\", "//", "\\\\", "C:", "c:\\", "C:/x", "D:rel", "\\\\srv\\share", "\\\\srv\\share\\x\\..\\y", "//srv/share/",
    "\\\\.\\PHYSICALDRIVE0", "\\\\?\\C:\\x", "\\\\?\\COM1:", "CON:", "con:x", "COM\u{b9}:", "a:b", "a:", "x/./y/../../..", "../../z", "a//b///c/", "\u{e9}t\u{e9}",
    "./C:x", "LPT9:x", "///x", "CONX",
];

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

fn pairs() -> Vec<(&'static str, &'static str)> {
    ATOMS.iter().flat_map(|a| ATOMS.iter().map(move |b| (*a, *b))).collect()
}

#[test]
fn join_equals_node() {
    let mut j = Judge::spawn();
    for (a, b) in pairs() {
        let (x, y) = (JsStr::from(a), JsStr::from(b));
        j.check("path.fn", "win32.join", vec![s("win32"), s("join"), s(a), s(b)], Ok(JsValue::String(nodepath::win32_join(&[&x, &y]))));
        j.check("path.fn", "posix.join", vec![s("posix"), s("join"), s(a), s(b)], Ok(JsValue::String(nodepath::posix_join(&[&x, &y]))));
    }
    for args in [vec![], vec!["", ""], vec!["//srv", "share"], vec!["\\\\", "srv", "share", "x"], vec!["a", "..", "..", "b"]] {
        let strs: Vec<JsStr> = args.iter().map(|t| JsStr::from(*t)).collect();
        let refs: Vec<&JsStr> = strs.iter().collect();
        let mut call = vec![s("win32"), s("join")];
        call.extend(args.iter().map(|t| s(t)));
        j.check("path.fn", "win32.join", call, Ok(JsValue::String(nodepath::win32_join(&refs))));
    }
    j.floor("win32.join", 500);
    j.floor("posix.join", 400);
}

#[test]
fn normalize_equals_node() {
    let mut j = Judge::spawn();
    let mut inputs: Vec<String> = ATOMS.iter().map(|a| a.to_string()).collect();
    for (a, b) in pairs() {
        inputs.push(format!("{a}/{b}"));
        inputs.push(format!("{a}\\{b}"));
    }
    for p in &inputs {
        let x = JsStr::from(p.as_str());
        j.check("path.fn", "win32.normalize", vec![s("win32"), s("normalize"), s(p)], Ok(JsValue::String(nodepath::win32_normalize(&x))));
        j.check("path.fn", "posix.normalize", vec![s("posix"), s("normalize"), s(p)], Ok(JsValue::String(nodepath::posix_normalize(&x))));
    }
    // Under win32 `a/b` and `a\b` are one path, so the two joined forms of a pair collapse.
    j.floor("win32.normalize", 600);
    j.floor("posix.normalize", 900);
}

#[test]
fn resolve_equals_node() {
    let mut j = Judge::spawn();
    let env = j.oracle.call("path.env", &[case("[\"=C:\",\"=D:\",\"=E:\"]")]).expect("env");
    let cwd = env.field("cwd").as_str().expect("cwd").clone();
    let vars = env.field("vars").clone();
    let drive = |d: &JsStr| {
        let mut name = String::from("=");
        name.push_str(&d.to_utf8_lossy().to_uppercase());
        vars.field(&name).as_str().filter(|t| !t.is_empty()).cloned()
    };
    // Node's posix rule on Windows reads the cwd with slashes, from its first slash.
    let posix_cwd = {
        let slashed: String = cwd.to_utf8_lossy().replace('\\', "/");
        let at = slashed.find('/').unwrap_or(0);
        JsStr::from(&slashed[at..])
    };
    for (a, b) in pairs() {
        let (x, y) = (JsStr::from(a), JsStr::from(b));
        j.check("path.fn", "win32.resolve", vec![s("win32"), s("resolve"), s(a), s(b)], Ok(JsValue::String(nodepath::win32_resolve(&[&x, &y], &cwd, &drive))));
        let posix_mine = nodepath::posix_resolve(&[&x, &y], if cfg!(windows) { &posix_cwd } else { &cwd });
        j.check("path.fn", "posix.resolve", vec![s("posix"), s("resolve"), s(a), s(b)], Ok(JsValue::String(posix_mine)));
    }
    for args in [vec![], vec![""], vec!["."], vec!["D:"], vec!["d:x", "D:y"], vec!["C:\\a", "D:b", "c:z"]] {
        let strs: Vec<JsStr> = args.iter().map(|t| JsStr::from(*t)).collect();
        let refs: Vec<&JsStr> = strs.iter().collect();
        let mut call = vec![s("win32"), s("resolve")];
        call.extend(args.iter().map(|t| s(t)));
        j.check("path.fn", "win32.resolve", call, Ok(JsValue::String(nodepath::win32_resolve(&refs, &cwd, &drive))));
    }
    j.floor("win32.resolve", 300);
    j.floor("posix.resolve", 300);
}

//! The exhaustive domain of the `file` source: a COPY of the generators of the Node repository's
//! `test/spec-differential.test.js` (`gestes()` and `rules()`), same values, same order, so the
//! verdict strings line up case by case. WARNING: the copy is pinned by the SHA-256 of that file
//! (`SPEC_TEST_SHA256`): when the Node generators change, the differential turns RED until this
//! copy is re-ported and the hash re-recorded; drift is never silent.

use crate::{A, list, s, subsets};
use ctxroute_jsvalue::JsValue;
use ctxroute_jsvalue::{object};

fn gesture(tool: &str, input: JsValue) -> JsValue {
    object(vec![("toolName", s(tool)), ("toolInput", input)])
}

/// `gestes()`: 19 forms for each pair of atoms (171 gestures).
pub fn gestures() -> Vec<JsValue> {
    let mut out = Vec::new();
    for a in A {
        for b in A {
            let nested = |v: JsValue| object(vec![("args", object(vec![("nested", object(vec![("deep", v)]))]))]);
            let deep = object(vec![("a", object(vec![("b", object(vec![("c", object(vec![("d", object(vec![("e", s(a))]))]))]))]))]);
            out.push(gesture("Read", object(vec![("file_path", s(&format!("/x/{a}/f.js")))])));
            out.push(gesture("Read", object(vec![("file_path", s(&format!("/x/{a}/f.js"))), ("other", s(b))])));
            out.push(gesture("Read", nested(s(&format!("{a}/{b}")))));
            out.push(gesture("mcp__srv__outil", object(vec![("args", deep), ("top", s(b))])));
            out.push(gesture("Read", object(vec![("file_path", s(&format!("C:\\X\\{}\\{b}.JS", a.to_uppercase())))])));
            out.push(gesture("Bash", object(vec![("command", s(&format!("{a} {b}")))])));
            out.push(gesture("Bash", object(vec![("command", s(&format!("cd ~/w/{a} && {b}")))])));
            out.push(gesture("Bash", object(vec![("command", s(&format!("cd ~/w/{a} && node {b}")))])));
            out.push(gesture("Bash", object(vec![("command", s(&format!("{a} --exclude {b}"))), ("cwd", s(&format!("/w/{b}")))])));
            out.push(gesture("apply_patch", object(vec![("input", s(&format!("*** Update File: {a}/{b}.js")))])));
            out.push(gesture("apply_patch", object(vec![("patch", s(&format!("*** Delete File: {a}/{b}.js")))])));
            out.push(gesture("apply_patch", object(vec![("command", s(&format!("*** Add File: {a}/{b}.js")))])));
            out.push(gesture("apply_patch", object(vec![("input", s(&format!("*** Update File: /u/{b}.js\n*** Delete File: /d/{a}.js")))])));
            out.push(gesture("Read", object(vec![("remotePath", s(&format!("/srv/{a}"))), ("path", s(&format!("/opt/{b}")))])));
            out.push(gesture("mcp__srv__outil", object(vec![("args", object(vec![("filePath", s(&format!("/x/{a}"))), ("mode", s(b))]))])));
            out.push(gesture("X", object(vec![("file_path", s(&format!("/x/{a}"))), ("u", s(&format!("x {a}"))), ("v", s(&format!("{b} y")))])));
            out.push(gesture("X", object(vec![("file_path", s(&format!("/x/{a}"))), ("u", s(&format!("x {a} {b} y")))])));
            out.push(gesture("Write", object(vec![("file_path", s(&format!("/x/{a}"))), ("content", s(b))])));
            out.push(gesture("Write", object(vec![("content", s(&format!("{a}/{b}")))])));
        }
    }
    out
}

fn variant_keys() -> Vec<JsValue> {
    vec![
        list(&["-command"]),
        list(&["-file_path"]),
        list(&["file_path"]),
        list(&["command"]),
        list(&["content"]),
        object(vec![("match", list(&["-command"]))]),
        object(vec![("scope", list(&["-command"]))]),
        object(vec![("exclude", list(&["-command"]))]),
        object(vec![("match", list(&["file_path"])), ("scope", list(&["content"]))]),
        object(vec![("scope", list(&["content"])), ("exclude", list(&["content"]))]),
    ]
}

/// `rules()`: 5,166 rules over the three atoms (scope flat and grouped, exclude, keys).
pub fn rules() -> Vec<JsValue> {
    let mut out = Vec::new();
    let groups: Vec<Vec<&str>> = subsets(&A).into_iter().filter(|g| !g.is_empty()).collect();
    for p in A {
        out.push(object(vec![("pattern", s(p)), ("doc", s("d.md")), ("scope", list(&["aaa bbb"]))]));
        out.push(object(vec![("pattern", s(p)), ("doc", s("d.md")), ("exclude", list(&["aaa bbb"]))]));
    }
    for p in A {
        for exclude in subsets(&A) {
            for scope in subsets(&A) {
                let mut fields = vec![("pattern", s(p)), ("doc", s("d.md"))];
                if !scope.is_empty() {
                    fields.push(("scope", list(&scope)));
                }
                if !exclude.is_empty() {
                    fields.push(("exclude", list(&exclude)));
                }
                out.push(object(fields.clone()));
                out.extend(variant_keys().into_iter().map(|k| {
                    let mut with = fields.clone();
                    with.push(("keys", k));
                    object(with)
                }));
            }
            for combi in subsets(&groups).into_iter().filter(|c| !c.is_empty()) {
                let scope = JsValue::Array(combi.iter().map(|g| list(g)).collect());
                let mut fields = vec![("pattern", s(p)), ("doc", s("d.md")), ("scope", scope)];
                if !exclude.is_empty() {
                    fields.push(("exclude", list(&exclude)));
                }
                out.push(object(fields));
            }
        }
    }
    out
}

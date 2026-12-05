//! The parallel file reads of `walk` against the sequential walk they replaced (itself proven equal
//! to Node by `corpus_io_differential.rs`, whose small corpus never reaches the parallel path):
//! 300 docs over nested directories, plus files that are not docs. Equal: every `{doc, text}`
//! in order, and the directories watched.

use std::path::{Path, PathBuf};

use ctxroute_jsvalue::{JsValue, object};

/// The sequential walk as it stood before the reads went parallel (the reference).
fn sequential(dir: &Path, prefix: &str, dirs: &mut Vec<PathBuf>) -> Vec<JsValue> {
    let mut out = Vec::new();
    dirs.push(dir.to_path_buf());
    for e in ctxroute_sys::dir::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let name = e.file_name().to_string_lossy().into_owned();
        let rel = format!("{prefix}{name}");
        if e.file_type().unwrap().is_dir() {
            out.extend(sequential(&e.path(), &format!("{rel}/"), dirs));
        } else if name.ends_with(".md") {
            let text = String::from_utf8_lossy(&std::fs::read(e.path()).unwrap()).into_owned();
            out.push(object(vec![("doc", JsValue::from(rel.as_str())), ("text", JsValue::from(text.as_str()))]));
        }
    }
    out
}

#[test]
fn parallel_reads_equal_the_sequential_walk() {
    let base = std::env::temp_dir().join(format!("ctxroute-parallel-walk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    for i in 0..300 {
        let dir = base.join(format!("d{}", i % 7)).join(format!("s{}", i % 3));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("doc-{i:03}.md")), format!("---\nmatch: p{i}/\n---\nbody {i} \u{e9}")).unwrap();
        if i % 50 == 0 {
            std::fs::write(dir.join(format!("note-{i}.txt")), "not a doc").unwrap();
        }
    }
    let root = base.to_string_lossy().into_owned();
    let (mut want_dirs, mut got_dirs) = (Vec::new(), Vec::new());
    let want = sequential(&base, "docs/", &mut want_dirs);
    let got = ctxroute_corpus::walk(&root, "docs/", &mut got_dirs).unwrap();
    let _ = std::fs::remove_dir_all(&base);
    assert_eq!(want.len(), 300, "anti-vacuity: the reference walk did not see the 300 docs");
    assert_eq!(got, want, "the parallel walk differs from the sequential one");
    assert_eq!(got_dirs.len(), want_dirs.len(), "the watched directories differ");
}

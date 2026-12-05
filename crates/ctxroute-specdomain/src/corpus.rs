//! The REAL doc corpus the differentials read: every `.md` under the Node repository's `docs/`
//! plus the directories of `CTXROUTE_DOC_CORPUS` (`;`-separated, local real docs, never
//! committed). Sorted, so a failure names the same file on every run.

use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = ctxroute_sys::dir::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !path.ends_with("node_modules") && !path.ends_with(".git") {
                walk(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

/// Every `.md` file of the corpus roots.
pub fn doc_corpus() -> Vec<PathBuf> {
    let mut roots = vec![PathBuf::from(std::env::var("CTXROUTE_NODE_ORACLE").expect("oracle repo")).join("docs")];
    if let Ok(extra) = std::env::var("CTXROUTE_DOC_CORPUS") {
        roots.extend(extra.split(';').filter(|s| !s.is_empty()).map(PathBuf::from));
    }
    let mut out = Vec::new();
    roots.iter().for_each(|r| walk(r, &mut out));
    out.sort();
    out
}

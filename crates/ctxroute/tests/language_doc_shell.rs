//! `language-doc` as a PROCESS against Node's tool. Node's tool reads the two references beside
//! its own file, so it runs from a throwaway mirror (`tools/language-doc.js` copied byte for
//! byte, `src` linked to the oracle's), and the Rust tool reads the same copies through
//! `CTXROUTE_REPO_DIR`. Cases: both files in step, one drifted (exit 1, the discrepancy named),
//! `--write` regenerating it (the rewritten bytes compared), `--write` with nothing to do, and
//! a missing reference (exit 1). The only normalisation: each side's own mirror folder.

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Tree};

const DOC: [&str; 3] = ["docs", "framework", "language.md"];

fn copy_refs(repo: &Path, side: &Path) {
    std::fs::create_dir_all(side.join("docs").join("framework")).unwrap();
    std::fs::copy(repo.join(DOC[0]).join(DOC[1]).join(DOC[2]), side.join(DOC[0]).join(DOC[1]).join(DOC[2])).unwrap();
    std::fs::copy(repo.join("LANGUAGE.md"), side.join("LANGUAGE.md")).unwrap();
}

fn link_dir(link: &Path, target: &Path) {
    // The oracle path may mix separators (`D:\a\_temp/node-oracle` on a CI runner) and `mklink /J`
    // refuses a target with a forward slash: rebuilt from its components, it is native.
    let target: PathBuf = target.components().collect();
    let target = target.as_path();
    #[cfg(windows)]
    let ok = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(target).output().unwrap().status.success();
    #[cfg(unix)]
    let ok = std::os::unix::fs::symlink(target, link).is_ok();
    assert!(ok, "could not link {} to {}", link.display(), target.display());
}

fn run(mut cmd: Command, base: &Path) -> (i32, String, String) {
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
        cmd.env_remove(k);
    }
    let out = cmd.current_dir(base).output().expect("spawn");
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

struct World {
    base: PathBuf,
    node: PathBuf,
    rust: PathBuf,
    _tree: Tree,
}

impl World {
    fn new() -> World {
        let repo = PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"));
        let base = std::env::temp_dir().join(format!("ctxroute-langdoc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        // Node names its own file by its REAL path, and macOS's temp folder sits behind a link
        // (`/var` -> `/private/var`, measured on a runner 2026-11-27): both sides get the real one.
        // Never on Windows, where canonicalize returns a `\\?\` path that Node never prints.
        #[cfg(unix)]
        let base = std::fs::canonicalize(&base).unwrap();
        let (node, rust) = (base.join("node"), base.join("rust"));
        std::fs::create_dir_all(node.join("tools")).unwrap();
        std::fs::copy(repo.join("tools").join("language-doc.js"), node.join("tools").join("language-doc.js")).unwrap();
        link_dir(&node.join("src"), &repo.join("src"));
        copy_refs(&repo, &node);
        copy_refs(&repo, &rust);
        World { _tree: Tree(base.clone()), base, node, rust }
    }

    /// Both sides; `check_stderr` is false where Node dies on an uncaught throw (a stack trace).
    fn both(&self, args: &[&str], check_stderr: bool) -> (i32, String) {
        let mut node = Command::new("node");
        node.arg(self.node.join("tools").join("language-doc.js")).args(args);
        let mut rust = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("corpus-tools"); c };
        rust.arg("language-doc").args(args).env("CTXROUTE_REPO_DIR", &self.rust);
        let n = run(node, &self.base);
        let r = run(rust, &self.base);
        let side = |s: &str| s.replace(&*self.rust.to_string_lossy(), &self.node.to_string_lossy());
        assert_eq!((r.0, side(&r.1)), (n.0, n.1.clone()), "language-doc {args:?}");
        if check_stderr {
            assert_eq!(side(&r.2), n.2, "stderr of language-doc {args:?}");
        }
        for rel in [DOC.join("/"), "LANGUAGE.md".to_string()] {
            assert_eq!(std::fs::read(self.rust.join(&rel)).ok(), std::fs::read(self.node.join(&rel)).ok(), "{rel} after {args:?}");
        }
        (n.0, n.1)
    }

    fn drift(&self, side: &Path) {
        let p = side.join("LANGUAGE.md");
        let text = std::fs::read_to_string(&p).unwrap();
        let drifted = text.replacen("Unknown key", "Unknown keys", 1);
        assert_ne!(drifted, text, "anti-vacuity: the reference carries the vocabulary block");
        std::fs::write(p, drifted).unwrap();
    }
}

#[test]
fn language_doc_equals_node() {
    let w = World::new();
    let ok = w.both(&[], true);
    assert_eq!(ok.0, 0, "anti-vacuity: the shipped references are in step");
    assert!(ok.1.contains("3 fact(s) match the code"), "anti-vacuity: three facts verified");
    for side in [&w.node, &w.rust] {
        w.drift(side);
    }
    assert_eq!(w.both(&[], true).0, 1, "a drifted block is refused");
    let written = w.both(&["--write"], true);
    assert!(written.1.contains("regenerated"), "anti-vacuity: the drift is rewritten");
    w.both(&["--write"], true);
    w.both(&[], true);
    for side in [&w.node, &w.rust] {
        std::fs::remove_file(side.join("LANGUAGE.md")).unwrap();
    }
    assert_eq!(w.both(&[], false).0, 1, "a missing reference dies loudly");
}

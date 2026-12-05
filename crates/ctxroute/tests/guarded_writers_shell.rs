//! `render-units` and `declare-http-address` as PROCESSES against Node's own files. Each side
//! works on its OWN copy of the same tree (so a write by one never feeds the other), and after
//! every run the target files are compared byte for byte. The only normalisations: each side's
//! own folder, and the instant stamped into a backup name (two processes never share it).
//! Cases: the shipped systemd socket and both shipped plists rendered for one and for three
//! sockets, already correct, relative / missing / directory targets, usage errors, units with
//! nothing to render, a never-closed plist value; an address declared, already declared,
//! declared into a config holding other keys, arrays, strings, null, invalid JSON, a missing
//! config, an empty address.

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Tree};

fn oracle() -> PathBuf {
    PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"))
}

/// Cut the instant out of every backup name: `<marker><stamp>` becomes `<marker><STAMP>`.
fn unstamp(text: &str) -> String {
    let mut out = text.to_string();
    for marker in [".ctxroute-backup-", ".before-address-"] {
        let mut from = 0;
        while let Some(i) = out[from..].find(marker) {
            let start = from + i + marker.len();
            let len = out[start..].chars().take_while(|c| c.is_ascii_digit() || matches!(c, 'T' | 'Z' | '-')).count();
            out.replace_range(start..start + len, "STAMP");
            from = start;
        }
    }
    out
}

struct World {
    node: PathBuf,
    rust: PathBuf,
    _tree: Tree,
}

impl World {
    fn new(tag: &str) -> World {
        let base = std::env::temp_dir().join(format!("ctxroute-gw-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (node, rust) = (base.join("node"), base.join("rust"));
        for side in [&node, &rust] {
            std::fs::create_dir_all(side).unwrap();
        }
        World { node, rust, _tree: Tree(base) }
    }

    fn put(&self, rel: &str, bytes: &[u8]) {
        for side in [&self.node, &self.rust] {
            let p = side.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        }
    }

    fn run(&self, side: &Path, node: bool, tool: &str, args: &[String]) -> (i32, String, String) {
        let mut cmd = if node {
            let mut c = Command::new("node");
            c.arg(oracle().join("service").join(format!("{tool}.js")));
            c
        } else {
            let mut c = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("wiring"); c };
            c.arg(tool);
            c
        };
        for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
            cmd.env_remove(k);
        }
        let out = cmd.args(args).current_dir(side).env("CTXROUTE_CONFIG_PATH", side.join("config.json")).output().expect("spawn");
        let norm = |b: &[u8]| unstamp(&String::from_utf8_lossy(b).replace(&*side.to_string_lossy(), "<SIDE>"));
        (out.status.code().unwrap_or(-1), norm(&out.stdout), norm(&out.stderr))
    }

    /// Both sides; `args` may name `<SIDE>`, replaced by each side's own folder.
    fn both(&self, tool: &str, args: &[&str], files: &[&str]) -> (i32, String, String) {
        let at = |side: &Path| args.iter().map(|a| a.replace("<SIDE>", &side.to_string_lossy())).collect::<Vec<_>>();
        let n = self.run(&self.node, true, tool, &at(&self.node));
        let r = self.run(&self.rust, false, tool, &at(&self.rust));
        assert_eq!(r, n, "{tool} {args:?}");
        for f in files {
            assert_eq!(std::fs::read(self.rust.join(f)).ok(), std::fs::read(self.node.join(f)).ok(), "{f} after {tool} {args:?}");
        }
        n
    }
}

fn shipped(name: &str) -> Vec<u8> {
    std::fs::read(oracle().join("service").join(name)).unwrap()
}

#[test]
fn render_units_equals_node() {
    let w = World::new("units");
    let units = [("--socket", "ctxroute-http.socket"), ("--plist", "com.ctxroute.http.plist")];
    for (listeners, config) in [(1, r#"{"http":{"host":"127.0.0.2","port":9000,"listeners":1}}"#), (3, r#"{"http":{"host":"127.0.0.3","port":8787,"listeners":3}}"#)] {
        w.put("config.json", config.as_bytes());
        for (flag, name) in units {
            w.put(name, &shipped(name));
            let path = format!("<SIDE>/{name}");
            let first = w.both("render-units", &[flag, &path], &[name]);
            assert_eq!(first.0, 0, "anti-vacuity: {name} renders; stderr: {}", first.2);
            assert!(first.1.contains(&format!("now declares {listeners} listening socket(s)")), "anti-vacuity: {name} rewritten:\n{}", first.1);
            let again = w.both("render-units", &[flag, &path], &[name]);
            assert!(again.1.contains("nothing to change"), "anti-vacuity: idempotent");
        }
    }
    w.put("eager.plist", &shipped("com.ctxroute.http.eager.plist"));
    assert_eq!(w.both("render-units", &["--plist", "<SIDE>/eager.plist"], &["eager.plist"]).0, 2, "no Listeners is refused");
    w.put("twice.plist", b"<key>Listeners</key><dict></dict>\n<key>Listeners</key><dict></dict>\n");
    w.put("open.plist", b"\t<key>Listeners</key>\n\t<dict>\n\t\t<dict>\n\t</dict>\n");
    w.put("bare.plist", b"<key>Listeners</key> nothing\n");
    w.put("none.socket", b"[Socket]\nAccept=no\n");
    w.put("blank.socket", b" \n\t\n");
    w.put("split.socket", b"[Socket]\n  ListenStream = 1\nListenStream=2\n# keep\nListenStream=3\n");
    for (flag, f) in [("--plist", "twice.plist"), ("--plist", "open.plist"), ("--plist", "bare.plist"), ("--socket", "none.socket"), ("--socket", "blank.socket"), ("--socket", "split.socket")] {
        w.both("render-units", &[flag, &format!("<SIDE>/{f}")], &[f]);
    }
    for args in [&[][..], &["--socket"], &["--other", "<SIDE>/x"], &["--socket", ""], &["--socket", "relative.socket"], &["--socket", "<SIDE>/missing.socket"], &["--socket", "<SIDE>"]] {
        assert_eq!(w.both("render-units", args, &[]).0, 2, "refused: {args:?}");
    }
}

#[test]
fn declare_http_address_equals_node() {
    let w = World::new("addr");
    let cases: [(&str, &[&str]); 9] = [
        (r#"{"enabled":true,"frames":32}"#, &["  127.0.0.2  "]),
        (r#"{"http":{"port":9000,"listeners":2},"z":1,"2":"two"}"#, &["198.51.100.3"]),
        (r#"{"http":{"host":"127.0.0.9"}}"#, &["198.51.100.3"]),
        (r#"{"http":{"host":""}}"#, &["198.51.100.3"]),
        (r#"{"http":"ab"}"#, &["198.51.100.3"]),
        (r#"[1,{"x":2}]"#, &["198.51.100.3"]),
        ("null", &["198.51.100.3"]),
        ("not json", &["198.51.100.3"]),
        (r#"{}"#, &["   "]),
    ];
    let mut written = 0;
    for (config, args) in cases {
        w.put("config.json", config.as_bytes());
        let out = w.both("declare-http-address", args, &["config.json"]);
        written += usize::from(out.1.contains("declared: http.host"));
    }
    assert!(written >= 4, "anti-vacuity: addresses were written ({written})");
    w.put("config.json", b"{}");
    w.both("declare-http-address", &[], &["config.json"]);
    for side in [&w.node, &w.rust] {
        std::fs::remove_file(side.join("config.json")).unwrap();
    }
    assert_eq!(w.both("declare-http-address", &["198.51.100.3"], &[]).0, 2, "a missing config is refused");
}

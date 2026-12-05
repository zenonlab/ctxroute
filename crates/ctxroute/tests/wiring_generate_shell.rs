//! `wiring-generate` as a PROCESS against Node's `tools/wiring-generate.js`, on the oracle's
//! own manifest and hooks (the Rust side reads them through `CTXROUTE_REPO_DIR`, decision
//! D53). Each side works in its own folder with RELATIVE output paths, so every printed path
//! and every written byte compares strictly; the normalisations are the instant in a backup
//! name and the command field (decision D3, D100): the binary spawns ITSELF (`<binary> hook
//! <x>`, `<binary> doctor`, `<binary> corpus-tools lint-corpus`) where Node spawns
//! `node <root>/<module>`, so every Node command is rewritten through the ONE table
//! (`ctxroute_wiring::programs::MODULE_WORDS`) before the comparison, never a second copy of it.
//! `--write` only ever targets a throwaway settings file inside the temp folder.

use std::path::{Path, PathBuf};
use std::process::Command;

use ctxroute_wiring::programs::MODULE_WORDS;

mod common;
use common::{Tree};

fn oracle() -> PathBuf {
    PathBuf::from(std::env::var(ctxroute_oracle::NODE_REPO_ENV).expect("REFUSED: CTXROUTE_NODE_ORACLE is not set"))
}

fn slashes(p: &str) -> String {
    p.replace('\\', "/")
}

/// The binary under test as the wiring writes it (forward slashes).
fn binary() -> String {
    slashes(env!("CARGO_BIN_EXE_ctxroute"))
}

/// The roots a case wires: the oracle (default) and the `--root` the cases pass.
const ROOTS: [&str; 1] = ["/opt/ctxroute"];

/// Node's `node <root>/<module>` rewritten as `<binary> <words>`, through the one table.
fn as_binary(text: &str) -> String {
    let mut out = text.to_string();
    let oracle_root = slashes(&oracle().to_string_lossy());
    for root in ROOTS.iter().map(|r| r.to_string()).chain([oracle_root]) {
        for (module, words) in MODULE_WORDS {
            out = out.replace(&format!("node {root}/{module}"), &format!("{} {words}", binary()));
        }
    }
    out
}

fn unstamp(text: &str) -> String {
    let marker = ".ctxroute-backup-";
    match text.find(marker) {
        Some(i) => {
            let start = i + marker.len();
            let len = text[start..].chars().take_while(|c| c.is_ascii_alphanumeric()).count();
            format!("{}STAMP{}", &text[..start], unstamp(&text[start + len..]))
        }
        None => text.to_string(),
    }
}

struct World {
    node: PathBuf,
    rust: PathBuf,
    _tree: Tree,
}

impl World {
    fn new(tag: &str) -> World {
        let base = std::env::temp_dir().join(format!("ctxroute-wg-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (node, rust) = (base.join("node"), base.join("rust"));
        for side in [&node, &rust] {
            std::fs::create_dir_all(side).unwrap();
        }
        World { node, rust, _tree: Tree(base) }
    }

    fn put(&self, rel: &str, text: &str) {
        for side in [&self.node, &self.rust] {
            std::fs::write(side.join(rel), text).unwrap();
        }
    }

    fn run(side: &Path, node: bool, args: &[&str]) -> (i32, String, String) {
        let mut cmd = if node {
            let mut c = Command::new("node");
            c.arg(oracle().join("tools").join("wiring-generate.js"));
            c
        } else {
            let mut c = { let mut c = Command::new(env!("CARGO_BIN_EXE_ctxroute")); c.arg("wiring"); c };
            c.arg("wiring-generate").env("CTXROUTE_REPO_DIR", oracle());
            c
        };
        for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CTXROUTE_")) {
            cmd.env_remove(k);
        }
        if !node {
            cmd.env("CTXROUTE_REPO_DIR", oracle());
        }
        let out = cmd.args(args).current_dir(side).env("CTXROUTE_CONFIG_PATH", side.join("config.json")).output().expect("spawn");
        let norm = |b: &[u8]| unstamp(&String::from_utf8_lossy(b).replace(&*side.to_string_lossy(), "<SIDE>"));
        (out.status.code().unwrap_or(-1), norm(&out.stdout), norm(&out.stderr))
    }

    fn both(&self, args: &[&str], files: &[&str]) -> (i32, String, String) {
        let (code, out, err) = Self::run(&self.node, true, args);
        let n = (code, as_binary(&out), as_binary(&err));
        let r = Self::run(&self.rust, false, args);
        assert_eq!(r, n, "wiring-generate {args:?}");
        for f in files {
            let read = |side: &Path| std::fs::read(side.join(f)).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
            assert_eq!(read(&self.rust), read(&self.node).map(|t| as_binary(&t)), "{f} after {args:?}");
        }
        n
    }
}

const CONFIG: &str = r#"{"frames":3,"http":{"host":"127.0.0.2","port":9100,"listeners":2}}"#;

#[test]
fn wiring_generate_emits_like_node() {
    let w = World::new("emit");
    w.put("config.json", CONFIG);
    let out = w.both(&["--out", "frag.json", "--settings", "S/settings.json"], &["frag.json"]);
    assert_eq!(out.0, 0, "anti-vacuity: the fragment is emitted:\n{}", out.2);
    assert!(std::fs::read_to_string(w.node.join("frag.json")).unwrap().contains("frame=3&frames=3"), "anti-vacuity: the frames reach the URLs");
    let emitted = std::fs::read_to_string(w.rust.join("frag.json")).unwrap();
    for words in ["hook session-inject --client --harness claudeCode", "doctor --quiet --settings S/settings.json", "corpus-tools lint-corpus --quiet", "hook daemon-ensure"] {
        assert!(emitted.contains(&format!("\"{} {words}", binary())), "the command lane spawns the binary ({words}):\n{emitted}");
    }
    assert!(!emitted.contains("\"node "), "no declaration spawns node:\n{emitted}");
    w.both(&["--out", "frag.json", "--settings", "S/settings.json", "--quiet", "--root", "/opt/ctxroute//"], &["frag.json"]);
    let doc = w.both(&["--document", "doc.json", "--settings", "S/settings.json"], &["doc.json"]);
    assert_eq!(doc.0, 0, "anti-vacuity: the document is emitted:\n{}", doc.2);
    w.put("config.json", r#"{"frames":2,"afterFrames":1,"wrapUp":{"enabled":true},"http":{"host":"127.0.0.3","port":9200,"listeners":1}}"#);
    w.both(&["--document", "doc.json", "--settings", "S/settings.json"], &["doc.json"]);
    w.both(&["--out", "frag.json", "--settings", "S/settings.json"], &["frag.json"]);
}

#[test]
fn wiring_generate_refuses_like_node() {
    let w = World::new("refuse");
    w.put("config.json", CONFIG);
    w.put("bad.json", "not json");
    let refusals: [&[&str]; 9] = [
        &[],
        &["--out", "a.json", "--document", "b.json"],
        &["--out", "sub/Settings.JSON", "--settings", "x"],
        &["--out", "a.json"],
        &["--out", "a.json", "--settings", "x", "--manifest", "missing.json"],
        &["--out", "a.json", "--settings", "x", "--manifest", "bad.json"],
        &["--out", "-x"],
        &["--write", "missing-settings.json", "--root", "/opt/ctxroute"],
        &["--write", "bad.json", "--root", "/opt/ctxroute"],
    ];
    for args in refusals {
        assert_eq!(w.both(args, &["bad.json"]).0, 2, "refused: {args:?}");
    }
    for config in ["null", "not json", r#"{"frames":0}"#, r#"{"frames":2.5}"#] {
        w.put("config.json", config);
        assert_eq!(w.both(&["--out", "a.json", "--settings", "x"], &[]).0, 2, "config {config}");
    }
    w.put("config.json", CONFIG);
    let manifest = std::fs::read_to_string(oracle().join("wiring.json")).unwrap();
    let fragment_only = manifest.replacen("\"mode\": \"splice\"", "\"mode\": \"fragment\", \"reason\": \"pasted by hand\"", 1);
    assert_ne!(fragment_only, manifest, "anti-vacuity: the manifest declares its write mode");
    w.put("frag-manifest.json", &fragment_only);
    w.put("settings.json", "{}");
    let refused = w.both(&["--write", "settings.json", "--manifest", "frag-manifest.json", "--root", "/opt/ctxroute"], &["settings.json"]);
    assert!(refused.2.contains("--write is REFUSED"), "anti-vacuity: the write mode is read:\n{}", refused.2);
}

/// Expand/contract: a settings.json Node wired is migrated WHOLE by one write of the binary
/// (every Node declaration replaced in place, none left beside its replacement), and a second
/// write changes nothing.
#[test]
fn wiring_generate_migrates_a_node_written_settings_in_one_write() {
    let w = World::new("migrate");
    w.put("config.json", CONFIG);
    w.put("settings.json", "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"echo other\"}]}]}}\n");
    let args = ["--write", "settings.json", "--root", "/opt/ctxroute"];
    assert_eq!(World::run(&w.node, true, &args).0, 0, "Node wires the machine first");
    let node_written = std::fs::read_to_string(w.node.join("settings.json")).unwrap();
    assert!(node_written.contains("\"node /opt/ctxroute/src/hooks/session-inject.js"), "anti-vacuity: Node wrote its own form:\n{node_written}");
    std::fs::write(w.rust.join("settings.json"), &node_written).unwrap();
    let (code, out, err) = World::run(&w.rust, false, &args);
    assert_eq!(code, 0, "{err}");
    let migrated = std::fs::read_to_string(w.rust.join("settings.json")).unwrap();
    assert!(!migrated.contains("\"node "), "a Node declaration survived the write:\n{migrated}");
    assert_eq!(migrated, as_binary(&node_written), "each binary declaration stands where its Node one stood");
    let counts: Vec<&str> = out.lines().find(|l| l.contains("replaced by")).unwrap_or_default().split_whitespace().collect();
    assert_eq!(counts.first(), counts.get(4), "removed == written:\n{out}");
    assert!(counts.first().is_some_and(|n| *n != "0"), "anti-vacuity: declarations were removed:\n{out}");
    assert_eq!(World::run(&w.rust, false, &args).0, 0);
    assert_eq!(std::fs::read_to_string(w.rust.join("settings.json")).unwrap(), migrated, "a second write changes nothing");
}

#[test]
fn wiring_generate_splices_a_throwaway_settings_like_node() {
    let w = World::new("write");
    w.put("config.json", CONFIG);
    w.put("settings.json", "{\"env\":{\"A\":\"1\"},\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"echo other\"}]}]}}\n");
    let args = ["--write", "settings.json", "--root", "/opt/ctxroute"];
    let first = w.both(&args, &["settings.json"]);
    assert_eq!(first.0, 0, "anti-vacuity: the splice is written:\n{}", first.2);
    assert!(first.1.contains("backup: settings.json.ctxroute-backup-STAMP") && first.1.contains("declaration(s) replaced by"), "{}", first.1);
    let again = w.both(&args, &["settings.json"]);
    assert!(again.1.contains("replaced by"), "anti-vacuity: the second splice replaces the first");
    // Each side receives the stray entry in ITS OWN wiring (Node form on one, binary form on the
    // other), so the refusal leaves each file as that side wrote it.
    for side in [&w.node, &w.rust] {
        let text = std::fs::read_to_string(side.join("settings.json")).unwrap();
        let stray = text.replacen("\"hooks\": {", "\"hooks\": {\n    \"Notification\": [{\"hooks\": [{\"type\": \"command\", \"command\": \"bash /opt/ctxroute/tools/stray.sh\"}]}],", 1);
        assert_ne!(stray, text);
        std::fs::write(side.join("settings.json"), &stray).unwrap();
    }
    let suspect = w.both(&args, &["settings.json"]);
    assert!(suspect.0 == 2 && suspect.2.contains("mention this framework"), "anti-vacuity: a foreign declaration is refused:\n{}", suspect.2);
}

//! G9: the parity ledger. PORT-LEDGER.tsv has one line per Node runtime file and says what became
//! of it: `todo` (names its target crate), `ported` (names the Rust test that proves it),
//! `not-ported` (a written reason), `keep` / `adapt` (what stays or changes). A capacity of the
//! Node version absent from the Rust one is a regression, so nothing leaves silently:
//! - every line is well formed, a file appears once, a status is from the closed list;
//! - a `ported` line names a test function that exists in the Rust tree;
//! - a `keep` or `adapt` line names a file the Rust tree TRACKS at the same path (29 such files
//!   were absent while the gate counted them covered, 2026-11-26);
//! - with the Node repository at hand (CTXROUTE_NODE_ORACLE, absolute path), the ledger and that
//!   repository's runtime files are the SAME set; without it, completeness is said `unknown`.

use crate::report::Report;
use crate::workspace::SrcFile;
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

pub const LEDGER_FILE: &str = "PORT-LEDGER.tsv";
pub const NODE_REPO_ENV: &str = "CTXROUTE_NODE_ORACLE";
const STATUSES: [&str; 5] = ["todo", "ported", "not-ported", "keep", "adapt"];
const MIN_REASON: usize = 25;
/// The Node runtime tree, minus vendored harness type declarations and Python caches.
const NODE_ROOTS: [&str; 4] = ["src", "tools", "service", "mods"];
const NODE_EXCLUDED: [&str; 2] = ["/types/", "__pycache__"];

/// The runtime files of the Node repository, or None when it is not at hand.
pub fn node_files() -> Result<Option<Vec<String>>, String> {
    let Some(repo) = std::env::var_os(NODE_REPO_ENV) else { return Ok(None) };
    if !Path::new(&repo).is_absolute() {
        return Err(format!("REFUSED: {NODE_REPO_ENV} must be an absolute path"));
    }
    let out = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .arg("ls-files")
        .args(NODE_ROOTS)
        .output()
        .map_err(|e| format!("REFUSED: cannot run git in {NODE_REPO_ENV} ({e})"))?;
    if !out.status.success() {
        return Err(format!("REFUSED: {NODE_REPO_ENV} is not a git repository"));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(Some(text.lines().filter(|l| !NODE_EXCLUDED.iter().any(|x| l.contains(x))).map(String::from).collect()))
}

pub fn check(ledger: Option<&str>, rust_files: &[SrcFile], tracked: &[String], node: Option<&[String]>) -> Report {
    let tracked: HashSet<&str> = tracked.iter().map(String::as_str).collect();
    let mut r = Report::new("G9 parity ledger", "Node file(s)");
    let Some(ledger) = ledger else {
        r.violations.push(format!("{LEDGER_FILE} is missing"));
        return r;
    };
    let tests: HashSet<&str> = rust_files.iter().flat_map(|f| test_names(&f.text)).collect();
    let mut seen = HashSet::new();
    let mut counts = [0usize; 5];
    for (n, line) in ledger.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
        let at = format!("{LEDGER_FILE}:{}", n + 1);
        let f: Vec<&str> = line.split('\t').collect();
        let (Some(file), Some(status), Some(detail), 3) = (f.first(), f.get(1), f.get(2), f.len()) else {
            r.violations.push(format!("{at}: expected node-file, status, detail"));
            continue;
        };
        r.examined += 1;
        if !seen.insert(*file) {
            r.violations.push(format!("{at}: {file} appears twice"));
        }
        match STATUSES.iter().position(|s| s == status) {
            Some(i) => counts[i] += 1,
            None => r.violations.push(format!("{at}: unknown status {status:?}")),
        }
        if *status == "ported" && !tests.contains(detail.trim()) {
            r.violations.push(format!("{at}: {file} is ported but its test {detail:?} does not exist"));
        }
        let detail = detail.trim();
        let bad = match *status {
            "not-ported" => (detail.len() < MIN_REASON).then(|| format!("reason shorter than {MIN_REASON} characters")),
            "todo" => (!detail.starts_with("ctxroute")).then(|| "todo must name its target crate first".to_string()),
            "keep" | "adapt" if detail.is_empty() => Some("says nothing about what stays or changes".to_string()),
            "keep" | "adapt" if !tracked.contains(file) => Some("is kept or adapted but absent from the Rust tree: the port ships without it".to_string()),
            _ => None,
        };
        if let Some(why) = bad {
            r.violations.push(format!("{at}: {file}: {why}"));
        }
    }
    let completeness = match node {
        None => format!("completeness unknown ({NODE_REPO_ENV} not set)"),
        Some(files) => {
            let node_set: HashSet<&str> = files.iter().map(String::as_str).collect();
            for f in files.iter().filter(|f| !seen.contains(f.as_str())) {
                r.violations.push(format!("Node file {f} has no line in {LEDGER_FILE}"));
            }
            for f in seen.iter().filter(|f| !node_set.contains(*f)) {
                r.violations.push(format!("{LEDGER_FILE} names {f}, absent from the Node repository"));
            }
            format!("complete against {} Node file(s)", files.len())
        }
    };
    let tally: Vec<String> = STATUSES.iter().zip(counts).map(|(s, c)| format!("{c} {s}")).collect();
    r.note = Some(format!("{}; {completeness}", tally.join(", ")));
    r
}

/// Names of the functions marked `#[test]` in one Rust file.
fn test_names(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut marked = false;
    for line in text.lines().map(str::trim) {
        if line == "#[test]" {
            marked = true;
        } else if marked && let Some(rest) = line.strip_prefix("fn ") {
            names.push(rest.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or(""));
            marked = false;
        }
    }
    names
}

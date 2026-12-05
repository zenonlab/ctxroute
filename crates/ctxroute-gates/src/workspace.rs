//! Loads what the gates judge: the crates and their Rust files, the lock file, the file map and
//! the list of files git would track. Every gate is a pure function of this value.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One Rust file of a crate, its path relative to the workspace root with `/` separators.
#[derive(Clone)]
pub struct SrcFile {
    pub rel: String,
    pub text: String,
}

/// One workspace member.
pub struct CrateSrc {
    pub name: String,
    pub manifest: String,
    pub files: Vec<SrcFile>,
}

/// Everything the gates read.
pub struct Workspace {
    pub crates: Vec<CrateSrc>,
    pub lock: Option<String>,
    pub file_map: Option<String>,
    pub budgets: Option<String>,
    pub ledger: Option<String>,
    pub tracked: Vec<String>,
    /// Every tracked file that reads as UTF-8 text (a binary file is judged by no text gate).
    pub texts: Vec<SrcFile>,
}

/// Loads the workspace rooted at `root`, or a named refusal.
pub fn load(root: &Path) -> Result<Workspace, String> {
    let manifest = read(&root.join("Cargo.toml"))
        .ok_or_else(|| format!("REFUSED: no Cargo.toml in {}; pass --root <workspace>", root.display()))?;
    if !manifest.lines().any(|l| l.trim() == "[workspace]") {
        return Err(format!("REFUSED: {} is not a workspace root; pass --root <workspace>", root.display()));
    }
    let mut crates = Vec::new();
    let mut dirs = list_dirs(&root.join("crates"));
    dirs.sort();
    for dir in dirs {
        let Some(manifest) = read(&dir.join("Cargo.toml")) else { continue };
        let name = manifest_name(&manifest)
            .ok_or_else(|| format!("REFUSED: no package name in {}", dir.join("Cargo.toml").display()))?;
        let mut paths = Vec::new();
        collect_rs(&dir, &mut paths);
        paths.sort();
        let files = paths
            .into_iter()
            .filter_map(|p| Some(SrcFile { rel: rel_path(root, &p), text: read(&p)? }))
            .collect();
        crates.push(CrateSrc { name, manifest, files });
    }
    let tracked = git_files(root)?;
    let texts = tracked
        .iter()
        .filter_map(|rel| Some(SrcFile { rel: rel.clone(), text: read(&root.join(rel))? }))
        .collect();
    Ok(Workspace {
        crates,
        lock: read(&root.join("Cargo.lock")),
        file_map: read(&root.join("FILE-MAP.md")),
        budgets: read(&root.join(crate::budget::BUDGET_FILE)),
        ledger: read(&root.join(crate::ledger::LEDGER_FILE)),
        tracked,
        texts,
    })
}

/// The `name` of the `[package]` table of a manifest.
pub fn manifest_name(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package && let Some(rest) = line.strip_prefix("name") {
            let value = rest.trim_start().strip_prefix('=')?.trim();
            return Some(value.trim_matches('"').to_string());
        }
    }
    None
}

fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

fn list_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_dir()).collect()
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for path in entries.filter_map(Result::ok).map(|e| e.path()) {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                collect_rs(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn rel_path(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// Files git tracks or would track (untracked but not ignored), so a new file is judged before
/// its first commit.
fn git_files(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--cached", "--others", "--exclude-standard", "-z"])
        .output()
        .map_err(|e| format!("REFUSED: cannot run git ({e}); the file-map gate needs it"))?;
    if !out.status.success() {
        return Err(format!("REFUSED: git ls-files failed in {}", root.display()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut files: Vec<String> = text.split('\0').filter(|s| !s.is_empty()).map(String::from).collect();
    files.sort();
    files.dedup();
    Ok(files)
}

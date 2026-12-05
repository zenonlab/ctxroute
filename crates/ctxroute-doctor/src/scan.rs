//! Port of `src/deployed-scan.js`: the I/O half of the deployed-drift comparison, SHARED by
//! `doctor --deployed` (read-only) and `deploy` (its copy plan) so the two never hold two truths.
//! Scope = `git ls-files src`, THE AUTHORITY, never a hand-rolled glob. Every tracked file is
//! hashed on BOTH sides with its line endings NORMALISED (`\r\n` -> `\n`): a real deployed copy
//! differs from the repo by CRLF/LF style on some files while carrying identical content.
//! WARNING: decides NOTHING; the verdict on these entries is `deployed_drift_verdict`.

use ctxroute_jsvalue::{JsValue, object};

/// `normalizeForHash(buf)`: the UTF-8 text, `\r\n` folded to `\n`.
pub fn normalize_for_hash(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// `git <args>` in `dir`, every `GIT_*` variable of the caller removed (a hook or a worktree
/// would otherwise point git at ANOTHER repository).
pub fn git(dir: &str, args: &[&str]) -> Result<String, String> {
    let mut c = crate::quiet_command("git");
    c.args(args).current_dir(dir);
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("GIT_") {
            c.env_remove(k);
        }
    }
    match c.output() {
        Ok(o) if o.status.code() == Some(0) => Ok(String::from_utf8_lossy(&o.stdout).into_owned()),
        Ok(o) => {
            let e = String::from_utf8_lossy(&o.stderr).trim().to_string();
            Err(if e.is_empty() { "unknown error".into() } else { e })
        }
        Err(e) => Err(format!("spawnSync git {}", crate::errno_text(&e))),
    }
}

/// `lsFilesSrc(repoDir)`: the tracked paths under `src/`.
pub fn ls_files_src(repo: &str) -> Result<Vec<String>, String> {
    Ok(git(repo, &["ls-files", "src"])?.split('\n').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
}

/// `buildEntries`: `{ relPath, repoHash, deployedHash }`, a file unreadable on the repo side
/// skipped, one absent on the deployed side carried with `deployedHash: null`.
pub fn build_entries(repo: &str, deployed: &str, rel_paths: &[String]) -> Vec<JsValue> {
    let hash = |p: std::path::PathBuf| std::fs::read(p).ok().map(|b| ctxroute_sha256::hex(normalize_for_hash(&b).as_bytes()));
    rel_paths
        .iter()
        .filter_map(|rel| {
            let repo_hash = hash(std::path::Path::new(repo).join(rel))?;
            let deployed_hash = hash(std::path::Path::new(deployed).join(rel)).map_or(JsValue::Null, |h| JsValue::from(h.as_str()));
            Some(object(vec![("relPath", JsValue::from(rel.as_str())), ("repoHash", JsValue::from(repo_hash.as_str())), ("deployedHash", deployed_hash)]))
        })
        .collect()
}

/// `scan(repoDir, deployedDir)`: `(relPaths, entries)` or the named `git ls-files` failure.
pub fn scan(repo: &str, deployed: &str) -> Result<(Vec<String>, Vec<JsValue>), String> {
    let rel = ls_files_src(repo)?;
    let entries = build_entries(repo, deployed, &rel);
    Ok((rel, entries))
}

//! G5, language half: runs `tools/english-check.mjs` (the Node repository's own detector) on this
//! workspace. Without the Node repository at hand the half is said `unknown`, never green; a
//! detector that cannot measure is a refusal.

use crate::ledger::NODE_REPO_ENV;
use crate::report::Report;
use std::path::Path;
use std::process::Command;

pub const SCRIPT: &str = "tools/english-check.mjs";

pub fn check(root: &Path) -> Result<Report, String> {
    let mut r = Report::new("G5 English text (language)", "detector run(s)");
    if std::env::var_os(NODE_REPO_ENV).is_none() {
        r.examined = 1;
        r.note = Some(format!("unknown: {NODE_REPO_ENV} not set, the detector lives in the Node repository"));
        return Ok(r);
    }
    let out = Command::new("node")
        .arg(root.join(SCRIPT))
        .arg(root)
        .output()
        .map_err(|e| format!("REFUSED: cannot run node for {SCRIPT} ({e})"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    match out.status.code() {
        Some(0 | 1) => {}
        _ => return Err(format!("REFUSED: {SCRIPT} could not measure: {}", String::from_utf8_lossy(&out.stderr).trim())),
    }
    r.examined = 1;
    r.note = stdout.lines().next().map(String::from);
    r.violations = stdout.lines().filter_map(|l| l.trim_start().strip_prefix("- ")).map(String::from).collect();
    if out.status.code() == Some(1) && r.violations.is_empty() {
        r.violations.push(format!("{SCRIPT} reported offenders without naming them"));
    }
    Ok(r)
}

//! The steering journals live in the git COMMON directory, so every worktree reads ONE physical
//! copy. No common directory is a NAMED REFUSAL, never a per-tree fallback: that fallback IS the
//! divergence measured on 2026-08-22.

use ctxroute_jsvalue::JsStr;

use super::Host;

pub const STEERING_PLAN: &str = "REFACTOR-PLAN.md";
pub const STEERING_ARCHIVE: &str = "REFACTOR-ARCHIVE.md";

fn refuse(where_: &JsStr, why: &str) -> String {
    format!(
        "ctxroute REFUSED: cannot resolve the git common directory from \"{}\" ({why}). The steering journals ({STEERING_PLAN} / {STEERING_ARCHIVE}) live there so that every worktree reads ONE physical copy. Falling back to a per-tree path would silently recreate the divergence measured on 2026-08-22 \u{2014} so nothing is resolved at all.",
        where_.to_utf8_lossy()
    )
}

/// JS `\s`.
fn space(c: u16) -> bool {
    matches!(c, 0x09..=0x0d | 0x20 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff)
}

fn terminator(c: u16) -> bool {
    matches!(c, 0x0a | 0x0d | 0x2028 | 0x2029)
}

/// `$` under the `m` flag: end of input or before a line terminator.
fn line_end(t: &[u16], k: usize) -> bool {
    k == t.len() || terminator(t[k])
}

/// `\s*$` from `k`, with backtracking: some run of whitespace ends where `$` holds.
fn spaces_then_end(t: &[u16], mut k: usize) -> bool {
    loop {
        if line_end(t, k) {
            return true;
        }
        if k < t.len() && space(t[k]) {
            k += 1;
        } else {
            return false;
        }
    }
}

/// `/^\s*gitdir:\s*(.+?)\s*$/m.exec(text)[1]`, emulated with the engine's backtracking order.
pub fn gitdir_pointer(text: &JsStr) -> Option<JsStr> {
    let t = text.units();
    let key: Vec<u16> = "gitdir:".encode_utf16().collect();
    let starts = (0..=t.len()).filter(|p| *p == 0 || terminator(t[p - 1]));
    for p in starts {
        let mut i = p;
        while i < t.len() && space(t[i]) {
            i += 1;
        }
        if !t[i..].starts_with(&key) {
            continue;
        }
        let after = i + key.len();
        let mut max = after;
        while max < t.len() && space(t[max]) {
            max += 1;
        }
        for start in (after..=max).rev() {
            let mut end = start + 1;
            while end <= t.len() && !terminator(t[end - 1]) {
                if spaces_then_end(t, end) {
                    return Some(JsStr::from_units(t[start..end].to_vec()));
                }
                end += 1;
            }
        }
    }
    None
}

pub fn git_common_dir(h: &Host, start_dir: Option<&JsStr>) -> Result<JsStr, String> {
    let root = start_dir.filter(|d| !d.is_empty()).unwrap_or(&h.root).clone();
    let dot_git = h.join(&[&root, &".git".into()]);
    let Some(is_dir) = (h.is_dir)(&dot_git) else { return Err(refuse(&root, "no .git entry there \u{2014} this is not a git repository")) };
    if is_dir {
        return Ok(dot_git);
    }
    let text = (h.read)(&dot_git).map(|t| JsStr::from(t.as_str())).ok_or_else(|| refuse(&root, "no .git entry there \u{2014} this is not a git repository"))?;
    let pointer = gitdir_pointer(&text).ok_or_else(|| refuse(&root, ".git is a file but carries no \"gitdir:\" line"))?;
    let git_dir = h.resolve(&[&root, &pointer]);
    let common_file = h.join(&[&git_dir, &"commondir".into()]);
    let Some(rel) = (h.read)(&common_file) else { return Err(refuse(&root, &format!("the git dir \"{}\" holds no commondir file", git_dir.to_utf8_lossy()))) };
    let rel = JsStr::from(rel.as_str()).trim();
    if rel.is_empty() {
        return Err(refuse(&root, &format!("the commondir file of \"{}\" is empty", git_dir.to_utf8_lossy())));
    }
    Ok(h.resolve(&[&git_dir, &rel]))
}

pub fn plan_path(h: &Host, start_dir: Option<&JsStr>) -> Result<JsStr, String> {
    Ok(h.join(&[&git_common_dir(h, start_dir)?, &STEERING_PLAN.into()]))
}

pub fn archive_path(h: &Host, start_dir: Option<&JsStr>) -> Result<JsStr, String> {
    Ok(h.join(&[&git_common_dir(h, start_dir)?, &STEERING_ARCHIVE.into()]))
}

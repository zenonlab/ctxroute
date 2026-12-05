//! Node's regular expressions of the Codex checks, ported by hand on UTF-16 units (JS strings),
//! each function naming the expression it reproduces, including its JS quirks (lazy classes,
//! `split` on a zero-width lookahead, `^`/`$` under the `m` flag).

use ctxroute_jstext::is_js_whitespace;
use ctxroute_jsvalue::JsStr;

fn u(c: char) -> u16 {
    c as u16
}

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// `[^"'\s]`: may the lazy class cross this unit?
fn crossable(x: u16) -> bool {
    x != u('"') && x != u('\'') && !is_js_whitespace(x)
}

/// The lazy `[^"'\s]*?name` from `k`: where `name` starts, if reached.
fn lazy_to(t: &[u16], mut k: usize, name: &[u16]) -> Option<usize> {
    loop {
        if t[k.min(t.len())..].starts_with(name) {
            return Some(k);
        }
        if k >= t.len() || !crossable(t[k]) {
            return None;
        }
        k += 1;
    }
}

/// Every `m[1] + name`, its `\\` pairs folded to one, of
/// `/([A-Za-z]:[\\/][^"'\s]*?|\/[^"'\s]*?)name/g` (the name's first `.` escaped, as Node writes it).
pub fn path_prefixes(raw: &JsStr, name: &str) -> Vec<JsStr> {
    let t = raw.units();
    let n = units(name);
    let mut out = Vec::new();
    let mut pos = 0;
    'scan: while pos < t.len() {
        for s in pos..t.len() {
            let drive = s + 2 < t.len() && t[s] < 128 && (t[s] as u8).is_ascii_alphabetic() && t[s + 1] == u(':') && (t[s + 2] == u('\\') || t[s + 2] == u('/'));
            let at = if drive { lazy_to(t, s + 3, &n) } else { None }.or_else(|| if t[s] == u('/') { lazy_to(t, s + 1, &n) } else { None });
            if let Some(k) = at {
                let mut file = t[s..k].to_vec();
                file.extend_from_slice(&n);
                out.push(JsStr::from_units(fold_backslashes(&file)));
                pos = k + n.len();
                continue 'scan;
            }
        }
        break;
    }
    out
}

/// `.replace(/\\\\/g, '\\')`: each pair of backslashes, left to right, becomes one.
fn fold_backslashes(t: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        out.push(t[i]);
        i += if t[i] == u('\\') && t.get(i + 1) == Some(&u('\\')) { 2 } else { 1 };
    }
    out
}

/// Does `/"?command"?\s*[=:]/` match AT `i`?
fn command_at(t: &[u16], i: usize) -> bool {
    let mut j = i + usize::from(t.get(i) == Some(&u('"')));
    if !t[j.min(t.len())..].starts_with(&units("command")) {
        return false;
    }
    j += 7;
    j += usize::from(t.get(j) == Some(&u('"')));
    while t.get(j).is_some_and(|x| is_js_whitespace(*x)) {
        j += 1;
    }
    t.get(j).is_some_and(|x| *x == u('=') || *x == u(':'))
}

/// `raw.split(/(?="?command"?\s*[=:])/)`: the spec's SplitMatcher on a zero-width match, which
/// never cuts at the position it last cut (so never at 0).
pub fn blocks(raw: &JsStr) -> Vec<JsStr> {
    let t = raw.units();
    let mut out = Vec::new();
    let (mut p, mut q) = (0, 0);
    while q < t.len() {
        if command_at(t, q) && q != p {
            out.push(JsStr::from_units(t[p..q].to_vec()));
            p = q;
        } else {
            q += 1;
        }
    }
    out.push(JsStr::from_units(t[p..].to_vec()));
    out
}

/// `/additionalContextLimit"?\s*[=:]\s*0(?!\d)/.test(block)`.
pub fn declares_limit_zero(block: &JsStr) -> bool {
    let t = block.units();
    let key = units("additionalContextLimit");
    let ws = |t: &[u16], mut j: usize| {
        while t.get(j).is_some_and(|x| is_js_whitespace(*x)) {
            j += 1;
        }
        j
    };
    (0..t.len()).filter(|i| t[*i..].starts_with(&key)).any(|i| {
        let mut j = i + key.len();
        j += usize::from(t.get(j) == Some(&u('"')));
        j = ws(t, j);
        if !t.get(j).is_some_and(|x| *x == u('=') || *x == u(':')) {
            return false;
        }
        j = ws(t, j + 1);
        t.get(j) == Some(&u('0')) && !t.get(j + 1).is_some_and(|x| (u('0')..=u('9')).contains(x))
    })
}

/// `/command[^\n]*protect-files\.js/.test(raw)`.
pub fn wires_protect_files(raw: &JsStr) -> bool {
    raw.to_utf8_lossy().split('\n').any(|line| line.find("command").is_some_and(|a| line[a + 7..].contains("protect-files.js")))
}

/// Under the `m` flag: some line is `^[ \t]*key[ \t]*=` followed, when `value` is given, by
/// `[ \t]*value[ \t]*$` (`/^[ \t]*hooks[ \t]*=[ \t]*true[ \t]*$/m`, `/^[ \t]*codex_hooks[ \t]*=/m`).
pub fn line_is(raw: &JsStr, key: &str, value: Option<&str>) -> bool {
    let text = raw.to_utf8_lossy();
    let blank = |c: char| c == ' ' || c == '\t';
    text.split(['\n', '\r', '\u{2028}', '\u{2029}']).any(|line| {
        let Some(rest) = line.trim_start_matches(blank).strip_prefix(key) else { return false };
        let Some(rest) = rest.trim_start_matches(blank).strip_prefix('=') else { return false };
        match value {
            None => true,
            Some(v) => rest.trim_start_matches(blank).strip_prefix(v).is_some_and(|tail| tail.chars().all(blank)),
        }
    })
}

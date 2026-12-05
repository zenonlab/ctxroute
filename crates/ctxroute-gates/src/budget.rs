//! G8: time, space and complexity are DECLARED. Every line that waits or measures time, every
//! line that writes to disk and every loop nested in another loop is counted per file, and the
//! count must EQUAL the one declared in GATE-BUDGETS.tsv with its reason. An undeclared file is
//! red, a stale count is red, a dead entry is red: every change shows in the diff of that file.
//! Format, one entry per line, tab-separated: `<kind>\t<file>\t<count>\t<reason>`; kinds are
//! `time`, `space`, `loop`; a `loop` reason starts with its class: `O(N):`, `O(N log N):` or
//! `DEBT:` (a debt states its measured cost). Lines starting with `#` are comments.
//! KNOWN BLIND SPOT, declared: a scan hidden in an iterator call (`.any`, `.find`, `.contains`
//! inside a loop) is not seen; the reviewer's question "and at 10,000?" still applies there.

use crate::lexer::{scan, word_lines};
use crate::report::Report;
use crate::workspace::CrateSrc;
use std::collections::{HashMap, HashSet};

pub const BUDGET_FILE: &str = "GATE-BUDGETS.tsv";
const KINDS: [&str; 3] = ["time", "space", "loop"];
const LOOP_CLASSES: [&str; 3] = ["O(N):", "O(N log N):", "DEBT:"];
const MIN_REASON: usize = 15;

/// Lines of `code` (blanked) that touch time, then disk writes, then nested loops.
pub fn measure(code: &str) -> [usize; 3] {
    let mut time: Vec<usize> = ["sleep", "Duration", "Instant", "SystemTime"]
        .iter()
        .flat_map(|w| word_lines(code, w))
        .chain(code.lines().enumerate().filter(|(_, l)| l.to_lowercase().contains("timeout")).map(|(n, _)| n + 1))
        .collect();
    time.sort_unstable();
    time.dedup();
    let writes = ["fs::write", "File::create", "OpenOptions", "fs::rename", "fs::copy", "create_dir"];
    let space = code.lines().filter(|l| writes.iter().any(|w| l.contains(w))).count();
    [time.len(), space, nested_loops(code)]
}

/// Loops whose body opens inside another loop's body. A `for` counts only with its `in` (never
/// `impl X for Y`); a brace inside parentheses after the keyword is a closure, not the body.
fn nested_loops(code: &str) -> usize {
    let ch: Vec<char> = code.chars().collect();
    let (mut stack, mut parens, mut hits) = (Vec::<bool>::new(), 0usize, 0usize);
    let mut pending: Option<(usize, bool)> = None; // (paren depth at keyword, saw `in` or not a `for`)
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < ch.len() && (ch[i].is_alphanumeric() || ch[i] == '_') {
                i += 1;
            }
            let word: String = ch[start..i].iter().collect();
            let after_dot = start > 0 && ch[start - 1] == '.';
            match word.as_str() {
                "for" if !after_dot => pending = Some((parens, false)),
                "while" | "loop" if !after_dot => pending = Some((parens, true)),
                "in" => pending = pending.map(|(d, _)| (d, true)),
                _ => {}
            }
            continue;
        }
        match c {
            '(' | '[' => parens += 1,
            ')' | ']' => parens = parens.saturating_sub(1),
            '{' => {
                let is_loop = matches!(pending, Some((d, true)) if d == parens);
                if is_loop {
                    hits += usize::from(stack.contains(&true));
                    pending = None;
                } else if matches!(pending, Some((d, false)) if d == parens) {
                    pending = None;
                }
                stack.push(is_loop);
            }
            '}' => {
                stack.pop();
            }
            _ => {}
        }
        i += 1;
    }
    hits
}

pub fn check(crates: &[CrateSrc], declared: Option<&str>) -> Report {
    let mut r = Report::new("G8 time, space, complexity declared", "file(s)");
    let Some(declared) = declared else {
        r.violations.push(format!("{BUDGET_FILE} is missing"));
        return r;
    };
    let mut entries = Vec::new();
    for (n, line) in declared.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let count = f.get(2).and_then(|c| c.parse::<usize>().ok());
        let reason = f.get(3).copied().unwrap_or("");
        let class_ok = f.first() != Some(&"loop") || LOOP_CLASSES.iter().any(|c| reason.starts_with(c));
        match (f.first(), f.get(1), count) {
            (Some(k), Some(file), Some(count)) if KINDS.contains(k) && reason.len() >= MIN_REASON && class_ok && f.len() == 4 => {
                entries.push((k.to_string(), file.to_string(), count));
            }
            _ => r.violations.push(format!("{BUDGET_FILE}:{}: malformed entry (kind, file, count, reason of {MIN_REASON}+ chars; loop reason starts with its class)", n + 1)),
        }
    }
    // Maps and sets, never a list scanned per file: the check stays linear at any tree size.
    let declared: HashMap<(&str, &str), usize> = entries.iter().map(|(k, p, c)| ((k.as_str(), p.as_str()), *c)).collect();
    let present: HashSet<&str> = crates.iter().flat_map(|c| &c.files).map(|f| f.rel.as_str()).collect();
    for f in crates.iter().flat_map(|c| &c.files) {
        r.examined += 1;
        let found = measure(&scan(&f.text).code);
        for (kind, count) in KINDS.iter().zip(found) {
            match declared.get(&(*kind, f.rel.as_str())).copied() {
                None if count > 0 => r.violations.push(format!("{}: {count} {kind} line(s), not declared in {BUDGET_FILE}", f.rel)),
                Some(w) if w != count => r.violations.push(format!("{}: {count} {kind} line(s), {BUDGET_FILE} declares {w}", f.rel)),
                _ => {}
            }
        }
    }
    for (kind, file, _) in &entries {
        if !present.contains(file.as_str()) {
            r.violations.push(format!("{BUDGET_FILE} declares {kind} for {file}, which is not in the tree"));
        }
    }
    r
}

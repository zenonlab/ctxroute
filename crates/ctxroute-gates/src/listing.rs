//! G17: a directory is listed through ONE door, `ctxroute_sys::dir::read_dir`, which returns
//! Node's order (libuv sorts names by bytes on Linux and macOS, keeps the NTFS order on Windows).
//! A bare `std::fs::read_dir` returns the file system's order: on macOS it reordered scope-reach's
//! output against Node (measured on a CI runner 2026-11-27), invisible on any Windows machine.
//! The exceptions are a CLOSED list, each with its reason; one that no longer lists is refused too.

use crate::lexer::scan;
use crate::report::Report;
use crate::workspace::CrateSrc;

/// (file, reason): the only files allowed a bare listing.
pub const EXCEPTIONS: [(&str, &str); 2] = [
    ("crates/ctxroute-sys/src/dir.rs", "the door itself"),
    ("crates/ctxroute-gates/src/workspace.rs", "the gates walk this repository; no Node behaviour to match"),
];

/// True when a code line (comments and literals blanked) lists a directory outside the door.
pub fn bare_listing(line: &str) -> bool {
    line.match_indices("read_dir(").any(|(at, _)| !line[..at].ends_with("dir::"))
}

pub fn check(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G17 one door to list a directory", "file(s)");
    let mut used = [false; EXCEPTIONS.len()];
    for f in crates.iter().flat_map(|c| &c.files) {
        r.examined += 1;
        let hits: Vec<usize> = scan(&f.text).code.lines().enumerate().filter(|(_, l)| bare_listing(l)).map(|(n, _)| n + 1).collect();
        if let Some(i) = EXCEPTIONS.iter().position(|(file, _)| *file == f.rel) {
            used[i] |= !hits.is_empty();
            continue;
        }
        for n in hits {
            r.violations.push(format!("{}:{n}: a directory listed outside ctxroute_sys::dir::read_dir (Node's order differs on Linux and macOS)", f.rel));
        }
    }
    for (i, (file, reason)) in EXCEPTIONS.iter().enumerate() {
        if !used[i] {
            r.violations.push(format!("{file}: declared exception ({reason}) that no longer lists a directory: remove it"));
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::bare_listing;

    #[test]
    fn only_the_door_passes() {
        assert!(bare_listing("for e in std::fs::read_dir(dir)? {"));
        assert!(bare_listing("let Ok(x) = fs::read_dir(d) else { return };"));
        assert!(!bare_listing("for e in ctxroute_sys::dir::read_dir(dir)? {"));
        assert!(!bare_listing("for e in crate::dir::read_dir(dir)? {"));
    }
}

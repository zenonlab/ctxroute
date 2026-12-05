//! G10: every address (a route name today; the port, the task name and the store prefixes when
//! their crates exist) is written in ONE file, its owner, and read from there everywhere else.
//! WARNING: a misspelt route does not 404, the daemon serves the gate route for anything it does
//! not recognise: a second spelling is answered in silence, so a second WRITING is the defect.
//! The list is DERIVED from the owner crate (`ctxroute_profile::ROUTES`), never copied here; the
//! oracle half (owner values equal to Node's) is `ctxroute-profile`'s exported-tables differential.

use crate::lexer::scan;
use crate::report::Report;
use crate::workspace::CrateSrc;

/// One owner file and the addresses it alone may write.
pub struct Owner {
    pub file: &'static str,
    pub addresses: Vec<&'static str>,
}

/// The owners of today's tree, derived from the owner crates themselves.
pub fn owners() -> Vec<Owner> {
    let r = &ctxroute_profile::ROUTES;
    vec![Owner { file: "crates/ctxroute-profile/src/lib.rs", addresses: vec![r.gate, r.r#mod, r.purge, r.turn, r.emit] }]
}

/// The string literal bodies of a source, with their line: the scanner keeps every delimiter
/// and blanks bodies char for char, so the source and the scan align one char to one char.
pub fn literals(src: &str) -> Vec<(usize, String)> {
    let code: Vec<char> = scan(src).code.chars().collect();
    let mut out = Vec::new();
    let mut open: Option<(usize, String)> = None;
    let mut line = 1;
    for (c, k) in src.chars().zip(code) {
        match (&mut open, k) {
            (None, '"') => open = Some((line, String::new())),
            (Some(_), '"') => out.extend(open.take()),
            (Some((_, body)), _) => body.push(c),
            (None, _) => {}
        }
        line += usize::from(c == '\n');
    }
    out
}

/// Does `text` write `address` as a whole path (followed by its end, `?`, `#` or `/`)?
fn writes(text: &str, address: &str) -> bool {
    text.match_indices(address).any(|(at, _)| matches!(text[at + address.len()..].chars().next(), None | Some('?' | '#' | '/')))
}

pub fn check(crates: &[CrateSrc], owners: &[Owner]) -> Report {
    let mut r = Report::new("G10 single addresses", "address(es)");
    for owner in owners {
        let text = crates.iter().flat_map(|c| &c.files).find(|f| f.rel == owner.file).map(|f| f.text.as_str());
        let Some(text) = text else {
            r.violations.push(format!("{}: owner file missing", owner.file));
            continue;
        };
        let written: Vec<String> = literals(text).into_iter().map(|(_, l)| l).collect();
        for address in &owner.addresses {
            r.examined += 1;
            if !written.iter().any(|l| writes(l, address)) {
                r.violations.push(format!("{}: owner does not write `{address}` (anti-vacuity: the detector must see the owner)", owner.file));
            }
        }
    }
    let all: Vec<(&str, &str)> = owners.iter().flat_map(|o| o.addresses.iter().map(move |a| (*a, o.file))).collect();
    for f in crates.iter().flat_map(|c| &c.files).filter(|f| !owners.iter().any(|o| o.file == f.rel)) {
        for (line, lit) in literals(&f.text) {
            for (address, owner) in all.iter().filter(|(a, _)| writes(&lit, a)) {
                r.violations.push(format!("{}:{line}: address `{address}` written outside its owner {owner}: read it from there", f.rel));
            }
        }
    }
    r
}

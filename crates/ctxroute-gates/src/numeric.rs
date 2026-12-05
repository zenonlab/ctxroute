//! G15: no untyped `.sum()` / `.product()`. An empty `f64` sum is `-0.0` in Rust while Node's
//! `reduce((a, b) => a + b, 0)` gives `+0`, and SameValue tells them apart: a returned reading of
//! zero diverged from Node on 400 cadence cases (measured 2026-11-26). A float total is written
//! `fold(0.0, |a, x| a + x)`; a sum or product is allowed only with an INTEGER turbofish
//! (`.sum::<usize>()`), where no signed zero exists.

use crate::lexer::scan;
use crate::report::Report;
use crate::workspace::CrateSrc;

const INTEGERS: [&str; 12] = ["usize", "isize", "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128"];

/// The offending calls of one code line (comments and literals already blanked).
pub fn untyped_folds(line: &str) -> Vec<&'static str> {
    ["sum", "product"]
        .into_iter()
        .filter(|op| {
            let call = format!(".{op}");
            line.match_indices(&call).any(|(at, _)| {
                let rest = &line[at + call.len()..];
                if rest.starts_with('(') {
                    return true;
                }
                let Some(typed) = rest.strip_prefix("::<") else { return false };
                let mut parts = typed.splitn(2, '>');
                let ty = parts.next().unwrap_or("").trim();
                !(INTEGERS.contains(&ty) && parts.next().unwrap_or("").starts_with('('))
            })
        })
        .collect()
}

pub fn check(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G15 no signed-zero fold", "file(s)");
    for f in crates.iter().flat_map(|c| &c.files) {
        r.examined += 1;
        for (n, line) in scan(&f.text).code.lines().enumerate() {
            for op in untyped_folds(line) {
                r.violations.push(format!("{}:{}: `.{op}()` without an integer type (use fold(0.0, ..) for floats)", f.rel, n + 1));
            }
        }
    }
    r
}

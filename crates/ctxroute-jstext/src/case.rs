//! `toLowerCase` / `toUpperCase`: Unicode default case conversion, code point by code point, lone
//! surrogates unchanged, and the one context rule ECMAScript applies (Final_Sigma: a capital sigma
//! at the end of a word lowers to U+03C2). Rust's `char::to_lowercase` carries the same Unicode
//! data; the differential against Node over every code point decides whether the two Unicode
//! versions agree (tests/node_differential.rs).

use crate::JsStr;

impl JsStr {
    pub fn to_lower_case(&self) -> JsStr {
        let points: Vec<Result<char, u16>> = self.code_points().collect();
        let mut out = Vec::with_capacity(self.len());
        for (i, p) in points.iter().enumerate() {
            match p {
                Err(unit) => out.push(*unit),
                Ok('\u{03A3}') => {
                    let c = if final_sigma(&points, i) { '\u{03C2}' } else { '\u{03C3}' };
                    push_char(&mut out, c);
                }
                Ok(c) => c.to_lowercase().for_each(|l| push_char(&mut out, l)),
            }
        }
        JsStr::from_units(out)
    }

    pub fn to_upper_case(&self) -> JsStr {
        let mut out = Vec::with_capacity(self.len());
        for p in self.code_points() {
            match p {
                Err(unit) => out.push(unit),
                Ok(c) => c.to_uppercase().for_each(|u| push_char(&mut out, u)),
            }
        }
        JsStr::from_units(out)
    }
}

fn push_char(out: &mut Vec<u16>, c: char) {
    let mut buf = [0u16; 2];
    out.extend_from_slice(c.encode_utf16(&mut buf));
}

/// Unicode Final_Sigma: preceded by a cased letter (skipping case-ignorable ones) and NOT
/// followed by a cased letter (skipping case-ignorable ones).
fn final_sigma(points: &[Result<char, u16>], i: usize) -> bool {
    let before = points[..i].iter().rev().filter_map(|p| p.ok()).find(|c| !case_ignorable(*c));
    let after = points[i + 1..].iter().filter_map(|p| p.ok()).find(|c| !case_ignorable(*c));
    before.is_some_and(cased) && !after.is_some_and(cased)
}

fn cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase() || c.to_lowercase().ne(c.to_uppercase())
}

/// Approximation of Case_Ignorable for the context rule: apostrophes, period, colon, middle dot,
/// combining marks and format characters. Judged by the Node differential, not trusted.
fn case_ignorable(c: char) -> bool {
    matches!(c, '\'' | '.' | ':' | '^' | '`' | '\u{00AD}' | '\u{00B7}' | '\u{2019}' | '\u{2027}')
        || ('\u{0300}'..='\u{036F}').contains(&c)
        || ('\u{200B}'..='\u{200F}').contains(&c)
}

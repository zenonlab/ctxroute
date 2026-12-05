//! `String.prototype.localeCompare` with no argument, as Node runs it (ICU, CLDR root order,
//! which `fr` shares for these characters): three levels, NON-ignorable punctuation.
//! Level 1 = the base character (case and accent blind), level 2 = the accent, level 3 = the
//! case (lower first). WARNING: modelled for ASCII (C0 controls other than TAB..CR are ignorable)
//! and the Latin-1 accented letters; any other character sorts after `z` by code unit, a
//! DECLARED limit (decision D19), proven against Node only on the modelled set.

use std::cmp::Ordering;

/// ASCII primary order of the CLDR root collation, measured from Node (fr-FR).
const PRIMARY: &str = "\t\n\u{b}\u{c}\r _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz";

/// Secondary weights, in the root order of the combining marks.
const ACUTE: u8 = 1;
const GRAVE: u8 = 2;
const CIRCUMFLEX: u8 = 4;
const RING: u8 = 6;
const DIAERESIS: u8 = 7;
const TILDE: u8 = 9;
const CEDILLA: u8 = 11;

/// The Latin-1 letters that decompose to a base letter plus one mark.
const LATIN1: [(char, char, u8); 30] = [
    ('\u{e0}', 'a', GRAVE), ('\u{e1}', 'a', ACUTE), ('\u{e2}', 'a', CIRCUMFLEX), ('\u{e3}', 'a', TILDE),
    ('\u{e4}', 'a', DIAERESIS), ('\u{e5}', 'a', RING), ('\u{e7}', 'c', CEDILLA), ('\u{e8}', 'e', GRAVE),
    ('\u{e9}', 'e', ACUTE), ('\u{ea}', 'e', CIRCUMFLEX), ('\u{eb}', 'e', DIAERESIS), ('\u{ec}', 'i', GRAVE),
    ('\u{ed}', 'i', ACUTE), ('\u{ee}', 'i', CIRCUMFLEX), ('\u{ef}', 'i', DIAERESIS), ('\u{f1}', 'n', TILDE),
    ('\u{f2}', 'o', GRAVE), ('\u{f3}', 'o', ACUTE), ('\u{f4}', 'o', CIRCUMFLEX), ('\u{f5}', 'o', TILDE),
    ('\u{f6}', 'o', DIAERESIS), ('\u{f9}', 'u', GRAVE), ('\u{fa}', 'u', ACUTE), ('\u{fb}', 'u', CIRCUMFLEX),
    ('\u{fc}', 'u', DIAERESIS), ('\u{fd}', 'y', ACUTE), ('\u{ff}', 'y', DIAERESIS), ('\u{e6}', '\u{e6}', 0),
    ('\u{f8}', '\u{f8}', 0), ('\u{df}', '\u{df}', 0),
];

/// (primary, secondary, tertiary) of one UTF-16 unit; None = ignorable.
fn weights(u: u16) -> Option<(u32, u8, u8)> {
    if u < 0x20 && !(9..=13).contains(&u) {
        return None;
    }
    let upper = (0x41..=0x5a).contains(&u) || ((0xc0..=0xde).contains(&u) && u != 0xd7);
    let lower = if upper { u + 32 } else { u };
    let c = char::from_u32(u32::from(lower))?;
    if let Some(i) = PRIMARY.chars().position(|p| p == c) {
        return Some((i as u32, 0, u8::from(upper)));
    }
    if let Some(&(_, base, mark)) = LATIN1.iter().find(|(l, _, _)| *l == c) {
        let primary = PRIMARY.chars().position(|p| p == base).map_or(0x1_0000 + u32::from(lower), |i| i as u32);
        return Some((primary, mark, u8::from(upper)));
    }
    Some((0x1_0000 + u32::from(u), 0, 0))
}

/// `a.localeCompare(b)` as an ordering.
pub fn locale_compare(a: &[u16], b: &[u16]) -> Ordering {
    let keys = |s: &[u16]| s.iter().filter_map(|&u| weights(u)).collect::<Vec<_>>();
    let (ka, kb) = (keys(a), keys(b));
    let level = |f: fn(&(u32, u8, u8)) -> u32| ka.iter().map(f).cmp(kb.iter().map(f));
    level(|w| w.0).then_with(|| level(|w| u32::from(w.1))).then_with(|| level(|w| u32::from(w.2)))
}

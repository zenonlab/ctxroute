//! `trim`, `trimStart`, `trimEnd` with the ECMAScript WhiteSpace and LineTerminator sets.
//! WARNING: this is NOT `char::is_whitespace` (Rust includes U+0085 and excludes U+FEFF; JS does
//! the opposite). The set below is the spec's, proven against Node on every code unit.

use crate::JsStr;

/// ECMAScript WhiteSpace (TAB, VT, FF, ZWNBSP, every Zs) plus LineTerminator (LF, CR, LS, PS).
pub fn is_js_whitespace(u: u16) -> bool {
    matches!(
        u,
        0x0009..=0x000D | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF
    )
}

impl JsStr {
    pub fn trim(&self) -> JsStr {
        let u = self.units();
        let from = u.iter().position(|c| !is_js_whitespace(*c)).unwrap_or(u.len());
        let to = u.iter().rposition(|c| !is_js_whitespace(*c)).map_or(from, |i| i + 1);
        self.slice_or_share(from, to)
    }

    pub fn trim_start(&self) -> JsStr {
        let u = self.units();
        let from = u.iter().position(|c| !is_js_whitespace(*c)).unwrap_or(u.len());
        self.slice_or_share(from, u.len())
    }

    pub fn trim_end(&self) -> JsStr {
        let u = self.units();
        let to = u.iter().rposition(|c| !is_js_whitespace(*c)).map_or(0, |i| i + 1);
        self.slice_or_share(0, to)
    }

    /// `s.trim() === ''` without building the trimmed copy.
    pub fn is_blank(&self) -> bool {
        self.units().iter().all(|c| is_js_whitespace(*c))
    }

    /// `units[from..to]`, sharing this string when that is all of it (one copy at most).
    fn slice_or_share(&self, from: usize, to: usize) -> JsStr {
        if from == 0 && to == self.units().len() { self.clone() } else { JsStr::from_units(self.units()[from..to].to_vec()) }
    }
}

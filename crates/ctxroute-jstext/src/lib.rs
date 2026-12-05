//! JavaScript string semantics for the port (decision D2). A JS string is a sequence of UTF-16
//! code units, possibly holding lone surrogates; `length`, `slice`, `indexOf` and the default
//! `<` comparison all count and compare CODE UNITS, never characters. Every module of the Node
//! version relies on that, so the Rust engine computes on `JsStr`, never on `str` indices.
//! WARNING: never convert to `String` in the middle of a computation: a lone surrogate would turn
//! into U+FFFD and lengths would shift. Convert only at the edge (output), like Node does.
#![forbid(unsafe_code)]

mod case;
mod ops;
mod space;
mod uri;

pub use space::is_js_whitespace;
pub use uri::encode_uri_component;

/// A JavaScript string: UTF-16 code units, SHARED between copies (a clone is a reference count,
/// like V8 hands a string around) and IMMUTABLE: a new text is a new string (`concat`).
/// WARNING: never make the buffer a plain `Vec` again: the engine clones strings on every read
/// (map keys, payload fields), and a deep copy per clone made the skill source 5x slower than
/// Node (measured 2026-11-26).
/// WARNING: ONE allocation per string, of the exact length (`Arc<[u16]>`), never `Arc<Vec<u16>>`:
/// the box around a vector was a second allocation per string, and a vector grown by doubling
/// kept up to twice its text. Measured 2026-11-27 on the real corpus: parsing it held 479,025
/// live allocations, about half of them those boxes.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct JsStr(std::sync::Arc<[u16]>);

/// The one empty buffer every empty string shares (an empty string allocates nothing).
static EMPTY: std::sync::LazyLock<std::sync::Arc<[u16]>> = std::sync::LazyLock::new(|| std::sync::Arc::from(Vec::new()));

impl Default for JsStr {
    fn default() -> Self {
        Self::new()
    }
}

impl JsStr {
    pub fn new() -> Self {
        Self(EMPTY.clone())
    }

    pub fn from_units(units: Vec<u16>) -> Self {
        if units.is_empty() { Self::new() } else { Self(std::sync::Arc::from(units)) }
    }

    /// `self += s`: a NEW buffer of the exact length (strings are immutable and shared).
    /// WARNING: this copies the whole string; appending in a loop is quadratic. A loop builds a
    /// `Vec<u16>` (or calls `concat`/`join`) and makes ONE string at the end.
    pub fn push_str(&mut self, s: &JsStr) {
        *self = Self::concat(&[self, s]);
    }

    /// The concatenation of `parts`, built in ONE allocation of the exact length.
    pub fn concat(parts: &[&JsStr]) -> Self {
        let mut units = Vec::with_capacity(parts.iter().map(|p| p.len()).sum::<usize>());
        parts.iter().for_each(|p| units.extend_from_slice(p.units()));
        Self::from_units(units)
    }

    pub fn units(&self) -> &[u16] {
        &self.0
    }

    /// `self === s` for an ASCII `s`, without building a string: a literal key compared on every
    /// key of every frontmatter allocated one string per comparison (measured 2026-11-26).
    /// WARNING: `s` MUST be ASCII; one byte is one code unit only there.
    pub fn eq_ascii(&self, s: &str) -> bool {
        debug_assert!(s.is_ascii(), "eq_ascii takes an ASCII key");
        self.0.len() == s.len() && self.0.iter().zip(s.bytes()).all(|(u, b)| *u == u16::from(b))
    }

    /// `s.length`.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The UTF-8 text Node writes for this string: each lone surrogate becomes U+FFFD, exactly
    /// like `Buffer.from(s)` and `process.stdout.write(s)`.
    pub fn to_utf8_lossy(&self) -> String {
        char::decode_utf16(self.0.iter().copied()).map(|r| r.unwrap_or('\u{FFFD}')).collect()
    }

    /// Code points in order; a lone surrogate comes out as itself (`Err(unit)`).
    pub fn code_points(&self) -> impl Iterator<Item = Result<char, u16>> + '_ {
        char::decode_utf16(self.0.iter().copied()).map(|r| r.map_err(|e| e.unpaired_surrogate()))
    }
}

impl From<&str> for JsStr {
    fn from(s: &str) -> Self {
        // A UTF-8 text never has more UTF-16 units than bytes: one reservation, no regrowth.
        let mut units = Vec::with_capacity(s.len());
        units.extend(s.encode_utf16());
        Self::from_units(units)
    }
}

impl From<String> for JsStr {
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}

impl std::fmt::Display for JsStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_utf8_lossy())
    }
}

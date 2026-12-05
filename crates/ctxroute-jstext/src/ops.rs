//! `slice`, `substring`, `indexOf`, `includes`, `startsWith`, `endsWith`, `split` with the exact
//! ECMAScript index rules (negative indexes, clamping, empty needle).

use crate::JsStr;

/// ECMAScript relative index: negative counts from the end, clamped to `0..=len`.
fn relative(i: i64, len: usize) -> usize {
    let len = len as i64;
    (if i < 0 { (len + i).max(0) } else { i.min(len) }) as usize
}

impl JsStr {
    /// `s.slice(start, end)`; `end` None = to the end.
    pub fn slice(&self, start: i64, end: Option<i64>) -> JsStr {
        let len = self.len();
        let from = relative(start, len);
        let to = end.map_or(len, |e| relative(e, len));
        JsStr::from_units(if from < to { self.units()[from..to].to_vec() } else { Vec::new() })
    }

    /// `s.substring(start, end)`: negatives become 0, bounds are swapped when reversed.
    pub fn substring(&self, start: i64, end: Option<i64>) -> JsStr {
        let len = self.len() as i64;
        let a = start.clamp(0, len) as usize;
        let b = end.map_or(len, |e| e.clamp(0, len)) as usize;
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        JsStr::from_units(self.units()[lo..hi].to_vec())
    }

    /// `s.indexOf(needle, from)`: -1 when absent; an empty needle is found at `min(from, len)`.
    pub fn index_of(&self, needle: &JsStr, from: i64) -> i64 {
        let (h, n) = (self.units(), needle.units());
        let start = from.clamp(0, h.len() as i64) as usize;
        if n.is_empty() {
            return start as i64;
        }
        if n.len() > h.len() {
            return -1;
        }
        (start..=h.len() - n.len()).find(|&i| &h[i..i + n.len()] == n).map_or(-1, |i| i as i64)
    }

    /// `s.lastIndexOf(needle)` (no position argument).
    pub fn last_index_of(&self, needle: &JsStr) -> i64 {
        let (h, n) = (self.units(), needle.units());
        if n.len() > h.len() {
            return -1;
        }
        (0..=h.len() - n.len()).rev().find(|&i| &h[i..i + n.len()] == n).map_or(-1, |i| i as i64)
    }

    pub fn includes(&self, needle: &JsStr) -> bool {
        self.index_of(needle, 0) >= 0
    }

    pub fn starts_with(&self, prefix: &JsStr) -> bool {
        self.units().starts_with(prefix.units())
    }

    pub fn ends_with(&self, suffix: &JsStr) -> bool {
        self.units().ends_with(suffix.units())
    }

    /// `s.split(sep)` with a non-empty string separator.
    pub fn split(&self, sep: &JsStr) -> Vec<JsStr> {
        if sep.is_empty() {
            return self.units().iter().map(|u| JsStr::from_units(vec![*u])).collect();
        }
        let mut parts = Vec::new();
        let mut from = 0usize;
        loop {
            let at = self.index_of(sep, from as i64);
            if at < 0 {
                parts.push(self.slice(from as i64, None));
                return parts;
            }
            parts.push(self.slice(from as i64, Some(at)));
            from = at as usize + sep.len();
        }
    }

    /// `parts.join(sep)`.
    pub fn join(parts: &[JsStr], sep: &JsStr) -> JsStr {
        let total = parts.iter().map(JsStr::len).sum::<usize>() + sep.len() * parts.len().saturating_sub(1);
        let mut out = Vec::with_capacity(total);
        for (i, p) in parts.iter().enumerate() {
            if i > 0 {
                out.extend_from_slice(sep.units());
            }
            out.extend_from_slice(p.units());
        }
        JsStr::from_units(out)
    }
}

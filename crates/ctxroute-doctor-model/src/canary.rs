//! Port of `src/canary.js`: the ONLY witness that watches the other end of the pipe. "We emitted
//! N times, did it ARRIVE?": the numerator is OUR mark in the transcript, the denominator OUR
//! emission counter; one trace is enough, received is never compared with expected.
//! WARNING: only a label of EMITTED shape counts (a `.md` suffix or a `skill/` prefix, at most
//! 200 code units): bare `[source:` also lives in text that TALKS about it, and an agent reading
//! such a doc would turn a dead canary green. A mark with no `]` is never counted (the read
//! window's cut would fabricate a label).
//! WARNING: never count anything in the transcript SCHEMA (not a stable interface); searching
//! for the substring we write ourselves is legitimate.

use ctxroute_jsvalue::{JsStr, JsValue};

pub const EMISSIONS_THRESHOLD: i64 = 25;
pub const BYTE_WINDOW: u64 = 2 * 1024 * 1024;
pub const INJECTION_MARK: &str = "[source:";
const LABEL_MAX: usize = 200;

fn count(v: &JsValue) -> f64 {
    match v.as_f64() {
        Some(n) if n.is_finite() && n.fract() == 0.0 => n.max(0.0),
        _ => 0.0,
    }
}

/// `verdict(emissions, injections)`: `alive` | `dead` | `undecidable`.
pub fn verdict(emissions: &JsValue, injections: &JsValue) -> &'static str {
    if count(injections) > 0.0 {
        return "alive";
    }
    if count(emissions) >= EMISSIONS_THRESHOLD as f64 { "dead" } else { "undecidable" }
}

/// `sourceTag(v)`.
pub fn source_tag(v: &str) -> &'static str {
    if v == "dead" { "\u{1f489}\u{26a0}\u{fe0f} INJECTION DEAD" } else { "" }
}

fn is_tag_emitted(raw: &JsStr) -> bool {
    let l = raw.trim();
    l.len() <= LABEL_MAX && (l.ends_with(&".md".into()) || l.starts_with(&"skill/".into()))
}

/// `countInjections(extract)`.
pub fn count_injections(extract: &JsStr) -> usize {
    let mark = JsStr::from(INJECTION_MARK);
    let close = JsStr::from("]");
    let mut n = 0;
    let mut k = extract.index_of(&mark, 0);
    while k != -1 {
        let start = k + mark.len() as i64;
        let end = extract.index_of(&close, start);
        if end != -1 && is_tag_emitted(&extract.slice(start, Some(end))) {
            n += 1;
        }
        k = extract.index_of(&mark, start);
    }
    n
}

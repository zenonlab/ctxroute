//! What one tool call can CARRY (port of `src/budget.js`): segments (`{id, text, label}`) are
//! planned into one sealed block, or split into N frames and chunks, and what does not fit is
//! DEFERRED, never dropped. Every length is a JS `.length` (UTF-16 units), every text a `JsStr`.
//! WARNING: the seal (header + `###END:<marker>###`) is how an agent detects a truncation by the
//! harness: never emit a sealed body without its footer, never change the marker's derivation
//! (`fingerprint`, djb2-xor over UTF-16 units) without the readers that reassemble frames.
#![forbid(unsafe_code)]

mod frames;
mod ids;
mod plan;

pub use frames::{envelope_size, fragment, frame_capacity, plan_frames};
pub use ids::{base_id, chunk_part, chunk_suffix, order_segments};
pub use plan::{Plan, effective_budget, plan};

use ctxroute_jsvalue::{JsStr, JsValue, number_to_string};

pub const DEFAULT_BUDGET: f64 = 8000.0;
pub const MARKER_SIZE: usize = 8;
const SEAL_THRESHOLD_RATIO: f64 = 0.5;
const MAX_CITES: usize = 5;

/// One unit of injected knowledge. `label` is whatever the caller passed (`undefined` included),
/// so deduplication and display follow the engine's `Set` and string concatenation.
/// WARNING: `label_first` keeps the KEY ORDER of the object the engine built (a segment is
/// `{id, text, label}`, a chunk `{id, label, text}`): it reaches the state files byte for byte.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub id: JsStr,
    pub text: JsStr,
    pub label: JsValue,
    pub label_first: bool,
}

impl Segment {
    /// A segment as the engine builds it (`{id, text, label}`).
    pub fn new(id: JsStr, text: JsStr, label: JsValue) -> Self {
        Self { id, text, label, label_first: false }
    }

    /// The object, keys in the engine's order.
    pub fn to_value(&self) -> JsValue {
        let mut o = ctxroute_jsvalue::JsObject::new();
        o.insert("id".into(), JsValue::String(self.id.clone()));
        let (first, second) = if self.label_first { ("label", "text") } else { ("text", "label") };
        for k in [first, second] {
            o.insert(k.into(), if k == "label" { self.label.clone() } else { JsValue::String(self.text.clone()) });
        }
        JsValue::Object(o)
    }

    /// A stored segment back (non-string id or text read as their `String()`), order kept.
    pub fn from_value(v: &JsValue) -> Self {
        let get = |k: &str| ctxroute_jsops::prop(v, &k.into());
        let label_first = v.as_object().is_some_and(|o| {
            let keys: Vec<&JsStr> = o.iter().map(|(k, _)| k).collect();
            let at = |name: &str| keys.iter().position(|k| **k == JsStr::from(name));
            matches!((at("label"), at("text")), (Some(l), Some(t)) if l < t)
        });
        Self { id: ctxroute_jsops::to_js_string(&get("id")), text: ctxroute_jsops::to_js_string(&get("text")), label: get("label"), label_first }
    }
}

pub(crate) fn s(text: &str) -> JsStr {
    JsStr::from(text)
}

/// Concatenation of JS strings.
pub(crate) fn cat(parts: &[&JsStr]) -> JsStr {
    JsStr::concat(parts)
}

pub(crate) fn num(n: f64) -> JsStr {
    s(&number_to_string(n))
}

pub(crate) fn separator() -> JsStr {
    s("\n\n---\n\n")
}

/// `h = ((h * 33) ^ code) >>> 0` from 5381, as 8 lowercase hex digits at least.
pub fn fingerprint(text: &JsStr) -> JsStr {
    let h = text.units().iter().fold(5381u32, |h, &u| h.wrapping_mul(33) ^ u32::from(u));
    s(&format!("{h:0width$x}", width = MARKER_SIZE))
}

pub(crate) fn header(marker: &JsStr) -> JsStr {
    cat(&[
        &s("\u{26a0}\u{fe0f} SEALED INJECTION \u{2014} this block ends with ###END:"),
        marker,
        &s("###\n   Marker missing at the end of the block = content TRUNCATED by the harness:\n   then read the files cited below yourself. Do not guess.\n\n"),
    ])
}

pub(crate) fn footer(marker: &JsStr) -> JsStr {
    cat(&[&s("\n\n###END:"), marker, &s("###")])
}

pub(crate) fn body_of(segments: &[Segment]) -> JsStr {
    JsStr::join(&segments.iter().map(|x| x.text.clone()).collect::<Vec<_>>(), &separator())
}

/// The distinct labels of `deferred` in first-appearance order (SameValueZero, a `Set`).
fn distinct(deferred: &[Segment]) -> Vec<&JsValue> {
    let mut labels: Vec<&JsValue> = Vec::new();
    for d in deferred {
        if !labels.iter().any(|l| ctxroute_jsops::same_value_zero(l, &d.label)) {
            labels.push(&d.label);
        }
    }
    labels
}

/// The DEFERRED notice: each distinct label once (a `Set`), at most five cited.
pub(crate) fn announcement(deferred: &[Segment]) -> JsStr {
    if deferred.is_empty() {
        return JsStr::new();
    }
    notice(&distinct(deferred))
}

fn notice(labels: &[&JsValue]) -> JsStr {
    let mut lines: Vec<JsStr> = labels.iter().take(MAX_CITES).map(|l| cat(&[&s("   - "), &ctxroute_jsops::to_js_string(l)])).collect();
    if labels.len() > MAX_CITES {
        lines.push(cat(&[&s("   - \u{2026} and "), &num((labels.len() - MAX_CITES) as f64), &s(" other(s)")]));
    }
    cat(&[
        &s("\n\n\u{26a0}\u{fe0f} "),
        &num(labels.len() as f64),
        &s(" doc(s) DEFERRED \u{2014} the frame is full, they follow on the next tool call(s).\n   Nothing is lost: they are queued, in order. If your action touches them NOW, read them:\n"),
        &JsStr::join(&lines, &s("\n")),
    ])
}

/// The largest `k >= 1` such that `envelope + body(list[..k]) + notice(list[k..]) <= max`.
/// WARNING: decided on LENGTHS in O(N): prefix sums for the body, and the tail's distinct labels
/// kept as the tail grows by its front (a label seen again moves to the front, which is where its
/// first appearance now is). Building each candidate text was quadratic in the segment count.
pub(crate) fn largest_fit(list: &[Segment], envelope: usize, max: f64) -> Option<usize> {
    let sep = separator().len();
    let mut prefix = vec![0usize; list.len() + 1];
    for (i, x) in list.iter().enumerate() {
        prefix[i + 1] = prefix[i] + x.text.len();
    }
    let mut tail: Vec<&JsValue> = Vec::new();
    for k in (1..=list.len()).rev() {
        if k < list.len() {
            let label = &list[k].label;
            tail.retain(|l| !ctxroute_jsops::same_value_zero(l, label));
            tail.insert(0, label);
        }
        let notice_len = if tail.is_empty() { 0 } else { notice(&tail).len() };
        if ((envelope + prefix[k] + sep * (k - 1) + notice_len) as f64) <= max {
            return Some(k);
        }
    }
    None
}

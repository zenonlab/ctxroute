//! One block: under half the budget the bare body ships unsealed; above, the largest prefix of
//! segments whose SEALED block fits, the rest deferred (a lone segment larger than the budget is
//! deferred whole here: chunking is the frames' job).

use crate::{DEFAULT_BUDGET, SEAL_THRESHOLD_RATIO, Segment, announcement, body_of, cat, fingerprint, footer, header, largest_fit, num};
use ctxroute_jsvalue::{JsStr, JsValue};

/// What one block carries.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub text: JsStr,
    pub emitted: Vec<JsStr>,
    pub deferred: Vec<Segment>,
    pub segments: Vec<Segment>,
    pub marker: JsStr,
}

impl Plan {
    pub(crate) fn empty() -> Self {
        Self { text: JsStr::new(), emitted: Vec::new(), deferred: Vec::new(), segments: Vec::new(), marker: JsStr::new() }
    }

    /// The plan as the engine's object, keys in its order.
    pub fn to_value(&self) -> JsValue {
        let segs = |list: &[crate::Segment]| JsValue::Array(list.iter().map(crate::Segment::to_value).collect());
        let mut o = ctxroute_jsvalue::JsObject::new();
        o.insert("text".into(), JsValue::String(self.text.clone()));
        o.insert("emitted".into(), JsValue::texts(&self.emitted));
        o.insert("deferred".into(), segs(&self.deferred));
        o.insert("segments".into(), segs(&self.segments));
        o.insert("marker".into(), JsValue::String(self.marker.clone()));
        JsValue::Object(o)
    }
}

/// `Infinity` stays; a finite positive number is the budget; anything else is the default.
pub fn effective_budget(budget: f64) -> f64 {
    if budget == f64::INFINITY {
        return budget;
    }
    if budget.is_finite() && budget > 0.0 { budget } else { DEFAULT_BUDGET }
}

fn compose(list: &[Segment], k: usize) -> (JsStr, JsStr) {
    let (kept, deferred) = list.split_at(k);
    let body = body_of(kept);
    let marker = fingerprint(&cat(&[&body, &num(deferred.len() as f64)]));
    (cat(&[&header(&marker), &body, &announcement(deferred), &footer(&marker)]), marker)
}

/// Plan one sealed block within `budget`.
pub fn plan(list: &[Segment], budget: f64) -> Plan {
    let max = effective_budget(budget);
    let bare = body_of(list);
    if (bare.len() as f64) <= max * SEAL_THRESHOLD_RATIO {
        return Plan { text: bare, emitted: list.iter().map(|x| x.id.clone()).collect(), deferred: Vec::new(), segments: list.to_vec(), marker: JsStr::new() };
    }
    // The fit is decided on lengths (a marker is always MARKER_SIZE units: a u32 in 8 hex
    // digits), the text is built once, for the chosen k.
    let envelope = header(&JsStr::from("00000000")).len() + footer(&JsStr::from("00000000")).len();
    if let Some(k) = largest_fit(list, envelope, max) {
        let (text, marker) = compose(list, k);
        return Plan { text, emitted: list[..k].iter().map(|x| x.id.clone()).collect(), deferred: list[k..].to_vec(), segments: list[..k].to_vec(), marker };
    }
    let (text, marker) = compose(list, 0);
    Plan { text, emitted: Vec::new(), deferred: list.to_vec(), segments: Vec::new(), marker }
}

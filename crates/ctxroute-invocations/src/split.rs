//! Split scope (port of `src/split-scope-pure.js`): the frames an action was split into are
//! computed once per identical input (segments, budget, frame count) and reused. The key is a
//! digest of a length-prefixed canonical text, so no two inputs share it by concatenation.
//! Decision D22: the digest is SHA-256 (Node's daemon passes SHA-1); the key never leaves the
//! daemon's memory, and the differential proves the canonical text is Node's, byte for byte.

use crate::guard::{cap, int};
use ctxroute_jsvalue::{JsStr, JsValue, number_to_string};
use ctxroute_lru::Lru;

pub const MAX_ENTRIES: usize = 16;

/// The canonical text hashed for one input; `None` when the input cannot be keyed.
pub fn canonical(segments: &JsValue, budget_max: &JsValue, nb_frames: &JsValue) -> Option<String> {
    let list = segments.as_array()?;
    let (budget, frames) = (int(budget_max)?, int(nb_frames)?);
    // One buffer for the whole text (a string append copies: never in a loop).
    let mut text = JsStr::from(format!("{} {} {}", number_to_string(frames), number_to_string(budget), list.len())).units().to_vec();
    for seg in list {
        if !matches!(seg, JsValue::Object(_) | JsValue::Array(_)) {
            return None;
        }
        let JsValue::String(body) = seg.field("text").clone() else { return None };
        let seg_id = match seg.get("id") {
            Some(JsValue::String(s)) => s.clone(),
            _ => JsStr::new(),
        };
        text.extend_from_slice(JsStr::from(format!("{}:", seg_id.len())).units());
        text.extend_from_slice(seg_id.units());
        text.extend_from_slice(JsStr::from(format!("{}:", body.len())).units());
        text.extend_from_slice(body.units());
    }
    Some(JsStr::from_units(text).to_utf8_lossy())
}

/// The key of one input (`''` when it cannot be keyed).
pub fn signature(segments: &JsValue, budget_max: &JsValue, nb_frames: &JsValue) -> String {
    canonical(segments, budget_max, nb_frames).map_or_else(String::new, |t| ctxroute_sha256::hex(t.as_bytes()))
}

#[derive(Clone, Debug, Default)]
pub struct SplitScope {
    pub frames: Lru<JsStr, JsValue>,
}

impl SplitScope {
    pub fn lookup(&mut self, key: &JsValue) -> Option<JsValue> {
        let JsValue::String(k) = key else { return None };
        if k.is_empty() {
            return None;
        }
        let frames = self.frames.remove(k)?;
        self.frames.set(k.clone(), frames.clone());
        Some(frames)
    }

    pub fn remember(&mut self, key: &JsValue, frames: &JsValue, max: &JsValue) -> bool {
        let JsValue::String(k) = key else { return false };
        if k.is_empty() || !matches!(frames, JsValue::Array(_)) {
            return false;
        }
        self.frames.set(k.clone(), frames.clone());
        let ceiling = cap(max, MAX_ENTRIES);
        while self.frames.len() > ceiling {
            self.frames.pop_oldest();
        }
        true
    }
}

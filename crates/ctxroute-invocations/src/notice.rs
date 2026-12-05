//! Delivery notice (port of `src/delivery-notice-pure.js`): when the last frame of an invocation
//! arrives, the delivery is COMPLETE; when the table evicts an invocation that never finished, its
//! remaining chunks are announced as DEFERRED. Never silent about a loss.

use crate::guard::{cap, id, int};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lru::Lru;

pub const MAX_INVOCATIONS: usize = 4096;

/// What an invocation still owes: its frame count and the frames served so far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pending {
    pub nb_frames: f64,
    pub served: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeliveryNotice {
    Complete { nb_frames: f64 },
    Deferred { remaining: f64 },
}

#[derive(Clone, Debug, Default)]
pub struct Notices {
    pub pending: Lru<JsStr, Pending>,
}

impl Notices {
    pub fn observe(&mut self, invocation: &JsValue, index: &JsValue, nb_frames: &JsValue, max: &JsValue) -> Option<DeliveryNotice> {
        let key = id(invocation)?;
        let nb = int(nb_frames).filter(|n| *n >= 2.0)?;
        let at = int(index).filter(|i| *i >= 1.0)?;
        self.pending.remove(key);
        if at >= nb {
            return Some(DeliveryNotice::Complete { nb_frames: nb });
        }
        self.pending.set(key.clone(), Pending { nb_frames: nb, served: at });
        let ceiling = cap(max, MAX_INVOCATIONS);
        let mut evicted = None;
        while self.pending.len() > ceiling {
            evicted = self.pending.pop_oldest().map(|(_, p)| p);
        }
        evicted.map(|p| DeliveryNotice::Deferred { remaining: p.nb_frames - p.served })
    }
}

/// The line the badge shows for a notice (`''` when there is none).
pub fn message_for(notice: Option<&DeliveryNotice>) -> String {
    let n = |x: f64| ctxroute_jsvalue::number_to_string(x);
    match notice {
        Some(DeliveryNotice::Complete { nb_frames }) => {
            let k = n(*nb_frames);
            format!("ctxroute: all {k} chunk(s) delivered \u{2014} {k} of {k} declared frames reached the daemon")
        }
        Some(DeliveryNotice::Deferred { remaining }) => format!("ctxroute: {} chunk(s) deferred to the next action", n(*remaining)),
        None => String::new(),
    }
}

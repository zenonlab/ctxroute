//! The turn increment (port of `src/turn-core.js`), shared by the daemon and the spawned shell: a
//! rule about the shape of a store read in two places diverges (paid twice, items 36 and 38).
//! WARNING: the caller holds the turn lock; this is a read-modify-write.

use ctxroute_jsops::is_integer;
use ctxroute_jsvalue::{JsValue, object};

use crate::resolve::Resolved;

/// Reads `{ turns }` (anything but an integer counts as 0), writes `turns + 1`, returns it.
pub fn bump(store: &Resolved, prefix: &str, scope_id: &JsValue) -> f64 {
    let s = store.load_state(prefix, scope_id);
    let turns = s.get("turns").filter(|t| is_integer(t)).and_then(JsValue::as_f64).unwrap_or(0.0);
    let next = turns + 1.0;
    store.save_state(prefix, scope_id, &object(vec![("turns", JsValue::Number(next))]));
    next
}

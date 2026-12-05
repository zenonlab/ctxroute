//! THE SEMANTICS OF THE CADENCE, WRITTEN FROM THE INTENTION (port of Node's `cadence-spec.js`).
//!
//! WARNING: THIS CRATE IS NOT THE ENGINE AND MUST NEVER BECOME IT. It is the independent model of
//! the half of the language that says WHETHER a selected doc is DELIVERED and whether the gesture
//! is REFUSED. `ctxroute-gate`'s cadence differential confronts it EXHAUSTIVELY with the gate: any
//! divergence is a bug, in one or in the other, and you must say WHICH.
//!
//! WARNING: IT NEVER DEPENDS ON AN ENGINE CRATE (gate, frontmatter, category, cost, a registry):
//! a judge that reads the engine's data agrees with it by construction. Its only dependencies are
//! the JavaScript value and its operators, the language the intention is written in.
//!
//! Since Node was frozen (2026-12-03), a NEW cadence word is taught HERE, from its intention,
//! before or with the gate; the Node model stays the oracle of what it already says.
//!
//! The semantics, in five rules:
//! 1. CASCADE: a setting takes the value of the FIRST authority declaring a VALID one: entry >
//!    defaults.{source} > global > framework default. An invalid value ignores itself.
//! 2. DELIVERY: `dumb` always; never seen always; `smart` when the drift reaches the threshold;
//!    `once` already seen never.
//! 3. DRIFT: in the doc's own unit (`tool` = ignored gestures, `turn` = turns since delivery).
//! 4. MEMORY: a delivered-or-recalled doc forgets its drift; an ignored doc accumulates it, only
//!    if it could ever spend it.
//! 5. REFUSAL: a refusal is never followed by a refusal.

#![forbid(unsafe_code)]

mod cascade;
mod decide;
mod words;

pub use cascade::{answer_filter_of, answer_satisfies, category_excluded_spec, category_of, resolve, restricts_identity, target_excluded};
pub use decide::{Gauge, decide};
pub use words::{is_mode, part_of_the_window};

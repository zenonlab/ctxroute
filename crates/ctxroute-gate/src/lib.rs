//! THE decision point of the engine (port of `src/gate.js`): every cascaded setting resolves
//! here and only here; the gate decides delivery, refusal and the next per-doc state.
//! WARNING: sources POSE, the gate RESOLVES. A second resolution anywhere (a source applying a
//! default, an adapter reading `defaults`) is two truths that diverge in silence.
#![forbid(unsafe_code)]

mod badge;
mod cascade;
mod decide;
mod label;

pub use badge::{MAX_NAMES, badge_label, short_name};
pub use cascade::{category_excluded, category_excluded_by, defaults_of, excluded_targets_for, filter_of, groups, resolve_setting};
pub use decide::{Decision, Gesture, Meter, Volume, category_defaults, decide, decide_over};
pub use label::doc_label;

//! The wiring generator's decisions with no I/O (ports of `src/wiring-plan.js` and
//! `src/wiring-dialect.js`): ONE manifest per harness, ONE plan engine behind it. What varies
//! between harnesses is DECLARED (format, events, layout, write mode) and rendered by the
//! dialect; what decides (frame coordinates, state lane, bound, ownership) is shared. No harness
//! name may appear in this logic.
#![forbid(unsafe_code)]

pub mod coords;
pub mod dialect;
mod js;
pub mod manifest;
pub mod plan;
pub mod programs;
pub mod render;
pub mod splice;
mod toml;

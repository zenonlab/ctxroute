//! The PreToolUse body every gate shell shares (ports of `src/emission-core.js` and
//! `src/pretool-core.js`): collect, decide, emit, in one place, so a shell keeps only its
//! output dialect.

#![forbid(unsafe_code)]

pub mod emission;
pub mod meter;
pub mod options;
pub mod output;
pub mod run;

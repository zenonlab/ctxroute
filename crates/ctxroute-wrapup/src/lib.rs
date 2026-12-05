//! The `wrapUp` decision (port of `src/wrap-up-pure.js`): is this end of turn DUE, which judges
//! cover the session, and once they ran: refuse, release or settle. Pure; the shells do the I/O.
//! It never blocks a compaction and never traps a session (`maxNudges`).
#![forbid(unsafe_code)]

mod js;
pub mod observe;
pub mod settings;
pub mod touched;
pub mod verdict;
